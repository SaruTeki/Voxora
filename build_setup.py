#!/usr/bin/env python3
"""Rebuild the Voxora offline Windows setup from the current repository.

The script:
  1. reads a runtime payload from an existing offline setup or a runtime-only ZIP;
  2. syncs application files and documents from the repository into the payload;
  3. writes the updated payload and computes its SHA-256;
  4. prepares Installer.cs (PayloadHash, version, URL, assembly versions) and,
     when Launcher.cs or Uninstaller.cs differs from the payload copy, rebuilds
     Voxora.exe or Uninstall.exe;
  5. compiles the setup stub with the Voxora icon and appends payload and footer;
  6. stages the setup, SHA-256 file and release notes copy;
  7. optionally compiles a TEST stub and runs the install test;
  8. publishes sources and outputs only after the build and test succeed.

Requires Windows, Python 3 and the .NET Framework 4.x C# compiler (csc.exe).
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zipfile
from pathlib import Path

FOOTER_MAGIC = b"VOXORAP1"
FOOTER_SIZE = 56
CHUNK_SIZE = 8 * 1024 * 1024
PAYLOAD_PREFIX = "Voxora/"
PAYLOAD_ENTRIES = ("Voxora/Voxora.exe", "Voxora/python/python.exe")

# Repository files copied into the payload. Personal data, logs, Installer.cs
# (which is compiled into the stub) and the build script itself are never synced.
SYNC_TOP_GLOBS = ("*.py", "*.js", "*.css", "*.html", "*.md", "*.txt", "*.cmd", "*.vbs", "*.cs")
SYNC_TOP_FILES = ("LICENSE", "icon.ico")
SYNC_DIRS = ("assets", "docs", "vendor")
SYNC_EXCLUDED = {
    "build_setup.py",
    "installer.cs",
    "settings.json",
    "settings.tmp",
    "profiles.json",
    "application.lock",
    "journal.log",
    "data-location.txt",
    "installation-info.txt",
}

REFERENCES = (
    "System.Windows.Forms.dll",
    "System.Drawing.dll",
    "System.Net.Http.dll",
    "System.IO.Compression.dll",
    "System.IO.Compression.FileSystem.dll",
    "Microsoft.CSharp.dll",
)
UNINSTALLER_REFERENCES = (
    "System.Windows.Forms.dll",
    "System.Drawing.dll",
    "Microsoft.CSharp.dll",
)


class BuildError(Exception):
    """A build step cannot continue."""


def log(message: str) -> None:
    print(f"[build_setup] {message}", flush=True)


def decode_output(data: bytes) -> str:
    for encoding in ("mbcs", "utf-8"):
        try:
            return data.decode(encoding)
        except (LookupError, UnicodeDecodeError):
            pass
    return data.decode("utf-8", errors="replace")


def read_version(installer_text: str) -> str:
    match = re.search(r'const string Version="([^"]+)";', installer_text)
    if not match:
        raise BuildError("cannot find the Version constant in Installer.cs")
    return match.group(1)


PRODUCT_ATTRIBUTES = ("AssemblyProduct", "AssemblyCompany", "AssemblyCopyright")


def read_assembly_attribute(text: str, name: str, source: str) -> str:
    match = re.search(r'\[assembly:\s*' + re.escape(name) + r'\("([^"]*)"\)\]', text)
    if not match or not match.group(1).strip():
        raise BuildError(f"{source}: missing or empty {name} attribute")
    return match.group(1)


def validate_product_parity(launcher_text: str, installer_text: str) -> None:
    for name in PRODUCT_ATTRIBUTES:
        launcher_value = read_assembly_attribute(launcher_text, name, "Launcher.cs")
        installer_value = read_assembly_attribute(installer_text, name, "Installer.cs")
        if launcher_value != installer_value:
            raise BuildError(f"{name} differs between Launcher.cs ({launcher_value!r}) and Installer.cs ({installer_value!r})")


def validate_assembly_versions(text: str, version: str, source: str) -> None:
    expected = version + ".0"
    for name in ("AssemblyVersion", "AssemblyFileVersion"):
        actual = read_assembly_attribute(text, name, source)
        if actual != expected:
            raise BuildError(f"{source}: {name} is {actual!r}, expected {expected!r}")


def validate_version(version: str) -> None:
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise BuildError("version must use the form X.Y.Z, for example 1.5.4")


def is_temporary_entry(relative: str) -> bool:
    return any(part.startswith(".tmp") or part.lower().endswith(".tmp") for part in relative.split("/"))


def collect_repo_files(repo_dir: Path) -> dict[str, Path]:
    files: dict[str, Path] = {}
    for pattern in SYNC_TOP_GLOBS:
        for path in repo_dir.glob(pattern):
            if path.is_file() and path.name.lower() not in SYNC_EXCLUDED and not is_temporary_entry(path.name):
                files[path.relative_to(repo_dir).as_posix()] = path
    for name in SYNC_TOP_FILES:
        path = repo_dir / name
        if path.is_file():
            files[name] = path
    for dirname in SYNC_DIRS:
        base = repo_dir / dirname
        if not base.is_dir():
            continue
        for path in base.rglob("*"):
            if path.is_file() and "__pycache__" not in path.parts:
                files[path.relative_to(repo_dir).as_posix()] = path
    return files


def is_within(child: Path, parent: Path) -> bool:
    try:
        child.relative_to(parent)
        return True
    except ValueError:
        return False


def validate_test_root(value: str, repo_dir: Path, output_dir: Path, source_path: Path) -> Path:
    root = Path(value).resolve()
    if root.parent == root:
        raise BuildError("test root cannot be a drive root")
    home = Path.home().resolve()
    if root == home or is_within(home, root):
        raise BuildError(f"test root {root} cannot be the user profile or one of its parents")
    for protected in (repo_dir.resolve(), output_dir.resolve(), source_path.parent.resolve()):
        if is_within(root, protected) or is_within(protected, root):
            raise BuildError(f"test root {root} must not overlap {protected}; choose a separate folder")
    if root.exists():
        if not root.is_dir():
            raise BuildError(f"test root is not a folder: {root}")
        try:
            if next(root.iterdir(), None) is not None:
                raise BuildError(f"test root must be new or empty: {root}")
        except OSError as error:
            raise BuildError(f"cannot read test root {root}: {error}") from error
    if len(str(root)) > 40:
        log(r"Warning: use a short test root (for example C:\vx-test) to stay below the Windows 260-character path limit.")
    return root


def read_footer(path: Path) -> tuple[int, int, bytes]:
    size = path.stat().st_size
    if size <= FOOTER_SIZE:
        raise BuildError(f"{path} is too small to be an offline setup")
    with path.open("rb") as handle:
        handle.seek(-FOOTER_SIZE, os.SEEK_END)
        footer = handle.read(FOOTER_SIZE)
    if footer[:8] != FOOTER_MAGIC:
        raise BuildError(f"{path} has no VOXORAP1 footer")
    offset, length = struct.unpack("<qq", footer[8:24])
    if offset <= 0 or length <= 0 or offset + length + FOOTER_SIZE != size:
        raise BuildError(f"{path} has an invalid payload footer")
    return offset, length, footer[24:56]


def digest_section(path: Path, offset: int, length: int) -> bytes:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        handle.seek(offset)
        remaining = length
        while remaining > 0:
            chunk = handle.read(min(CHUNK_SIZE, remaining))
            if not chunk:
                raise BuildError(f"unexpected end of file in {path}")
            digest.update(chunk)
            remaining -= len(chunk)
    return digest.digest()


def sha256_file(path: Path) -> bytes:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(CHUNK_SIZE), b""):
            digest.update(chunk)
    return digest.digest()


class RegionFile(io.RawIOBase):
    """Read-only view of a file section, for the ZIP embedded in a setup."""

    def __init__(self, path: Path, offset: int, length: int):
        self._file = path.open("rb")
        self._offset = offset
        self._length = length
        self._position = 0

    def readable(self) -> bool:
        return True

    def seekable(self) -> bool:
        return True

    def tell(self) -> int:
        return self._position

    def seek(self, offset: int, whence: int = os.SEEK_SET) -> int:
        if whence == os.SEEK_SET:
            target = offset
        elif whence == os.SEEK_CUR:
            target = self._position + offset
        elif whence == os.SEEK_END:
            target = self._length + offset
        else:
            raise ValueError("invalid whence")
        if target < 0:
            raise ValueError("negative seek position")
        self._position = target
        return target

    def readinto(self, buffer) -> int:
        remaining = self._length - self._position
        if remaining <= 0:
            return 0
        count = min(len(buffer), remaining)
        self._file.seek(self._offset + self._position)
        data = self._file.read(count)
        buffer[:len(data)] = data
        self._position += len(data)
        return len(data)

    def close(self) -> None:
        if not self.closed:
            self._file.close()
        super().close()


def run_compiler(command: list[str], cwd: Path, label: str) -> None:
    result = subprocess.run(command, cwd=str(cwd), capture_output=True)
    if result.returncode != 0:
        details = decode_output(result.stdout + result.stderr).strip()
        raise BuildError(f"{label} failed:\n{details}")


def compile_stub(csc: str, repo_dir: Path, installer_path: Path, output_path: Path, test: bool = False) -> None:
    output_path.parent.mkdir(parents=True, exist_ok=True)
    command = [csc, "/nologo", "/target:winexe", "/codepage:65001"]
    if test:
        command.append("/define:TEST")
    command += ["/win32icon:icon.ico", f"/out:{output_path}"]
    command += [f"/reference:{reference}" for reference in REFERENCES]
    command.append(str(installer_path))
    run_compiler(command, repo_dir, "compilation of the setup stub")
    if not output_path.is_file():
        raise BuildError(f"compiler did not create {output_path}")


def compile_launcher(csc: str, repo_dir: Path, launcher_path: Path, output_path: Path) -> None:
    output_path.parent.mkdir(parents=True, exist_ok=True)
    command = [csc, "/nologo", "/target:winexe", "/codepage:65001", "/win32icon:icon.ico", f"/out:{output_path}", str(launcher_path)]
    run_compiler(command, repo_dir, "compilation of Voxora.exe")
    if not output_path.is_file():
        raise BuildError(f"compiler did not create {output_path}")


def compile_uninstaller(csc: str, repo_dir: Path, uninstaller_path: Path, output_path: Path) -> None:
    output_path.parent.mkdir(parents=True, exist_ok=True)
    command = [csc, "/nologo", "/target:winexe", "/codepage:65001", "/win32icon:icon.ico", f"/out:{output_path}"]
    command += [f"/reference:{reference}" for reference in UNINSTALLER_REFERENCES]
    command.append(str(uninstaller_path))
    run_compiler(command, repo_dir, "compilation of Uninstall.exe")
    if not output_path.is_file():
        raise BuildError(f"compiler did not create {output_path}")


def output_info(info: zipfile.ZipInfo) -> zipfile.ZipInfo:
    """Return a deflated copy of a source entry so stored inputs still compress."""
    copy = zipfile.ZipInfo(info.filename, date_time=info.date_time)
    copy.compress_type = zipfile.ZIP_DEFLATED
    copy.external_attr = info.external_attr
    copy.internal_attr = info.internal_attr
    copy.create_system = info.create_system
    copy.comment = info.comment
    return copy


def rewrite_payload(
    source_kind: str,
    source_path: Path,
    repo_files: dict[str, Path],
    dest_path: Path,
    csc: str,
    repo_dir: Path,
    launcher_source: Path | None,
    uninstaller_source: Path | None,
    work_dir: Path,
) -> tuple[list[str], list[str]]:
    started = time.time()
    zip_source = None
    handles = []
    try:
        if source_kind == "setup":
            offset, length, expected = read_footer(source_path)
            log(f"Checking source setup payload ({length} bytes) ...")
            if digest_section(source_path, offset, length) != expected:
                raise BuildError(f"{source_path}: embedded payload does not match its footer hash")
            region = RegionFile(source_path, offset, length)
            buffered = io.BufferedReader(region, buffer_size=4 * 1024 * 1024)
            handles.extend([buffered, region])
            zip_source = zipfile.ZipFile(buffered, "r")
        else:
            zip_source = zipfile.ZipFile(source_path, "r")

        infos = zip_source.infolist()
        names = {info.filename for info in infos}
        for required in PAYLOAD_ENTRIES:
            if required not in names:
                raise BuildError(f"payload is missing {required}")

        launcher_bytes = None
        if launcher_source is not None:
            embedded = zip_source.read("Voxora/Launcher.cs") if "Voxora/Launcher.cs" in names else None
            if embedded != launcher_source.read_bytes():
                log("Launcher.cs differs from the payload copy: rebuilding Voxora.exe ...")
                launcher_exe = work_dir / "Voxora.exe"
                compile_launcher(csc, repo_dir, launcher_source, launcher_exe)
                launcher_bytes = launcher_exe.read_bytes()

        uninstaller_bytes = None
        if uninstaller_source is not None:
            embedded = zip_source.read("Voxora/Uninstaller.cs") if "Voxora/Uninstaller.cs" in names else None
            if embedded != uninstaller_source.read_bytes() or "Voxora/Uninstall.exe" not in names:
                log("Uninstaller.cs differs from the payload copy: rebuilding Uninstall.exe ...")
                uninstaller_exe = work_dir / "Uninstall.exe"
                compile_uninstaller(csc, repo_dir, uninstaller_source, uninstaller_exe)
                uninstaller_bytes = uninstaller_exe.read_bytes()

        existing_repo: set[str] = set()
        changed: list[str] = []
        unchanged = 0
        total = len(infos)
        log(f"Rewriting payload ({total} entries) ...")

        with zipfile.ZipFile(dest_path, "w", compression=zipfile.ZIP_DEFLATED, allowZip64=True, compresslevel=6) as target:
            target.comment = zip_source.comment
            for index, info in enumerate(infos, 1):
                if not info.is_dir() and info.filename.startswith(PAYLOAD_PREFIX) and is_temporary_entry(info.filename[len(PAYLOAD_PREFIX):]):
                    continue
                handled = False
                if info.filename == "Voxora/Voxora.exe" and launcher_bytes is not None:
                    if zip_source.read(info) != launcher_bytes:
                        changed.append("Voxora.exe (rebuilt)")
                    else:
                        unchanged += 1
                    target.writestr(output_info(info), launcher_bytes)
                    handled = True
                elif info.filename == "Voxora/Uninstall.exe" and uninstaller_bytes is not None:
                    if zip_source.read(info) != uninstaller_bytes:
                        changed.append("Uninstall.exe (rebuilt)")
                    else:
                        unchanged += 1
                    target.writestr(output_info(info), uninstaller_bytes)
                    handled = True
                elif info.filename.startswith(PAYLOAD_PREFIX):
                    relative = info.filename[len(PAYLOAD_PREFIX):]
                    if relative in repo_files:
                        existing_repo.add(relative)
                        data = repo_files[relative].read_bytes()
                        if zip_source.read(info) != data:
                            changed.append(relative)
                        else:
                            unchanged += 1
                        target.writestr(output_info(info), data)
                        handled = True
                if not handled:
                    if info.is_dir():
                        target.writestr(info, b"")
                    else:
                        with zip_source.open(info, "r") as source, target.open(output_info(info), "w") as output:
                            shutil.copyfileobj(source, output, 1024 * 1024)
                if index % 5000 == 0 or index == total:
                    log(f"  {index}/{total} entries ({time.time() - started:.0f}s)")

            added: list[str] = []
            for relative in sorted(repo_files):
                if relative in existing_repo:
                    continue
                entry_name = PAYLOAD_PREFIX + relative
                if entry_name in names:
                    continue
                info = zipfile.ZipInfo(entry_name, date_time=(1980, 1, 1, 0, 0, 0))
                info.compress_type = zipfile.ZIP_DEFLATED
                info.external_attr = 0o644 << 16
                target.writestr(info, repo_files[relative].read_bytes())
                added.append(relative)
            if uninstaller_bytes is not None and "Voxora/Uninstall.exe" not in names:
                info = zipfile.ZipInfo("Voxora/Uninstall.exe", date_time=(1980, 1, 1, 0, 0, 0))
                info.compress_type = zipfile.ZIP_DEFLATED
                info.external_attr = 0o644 << 16
                target.writestr(info, uninstaller_bytes)
                added.append("Uninstall.exe")

        log(f"Payload sync: {len(changed)} changed, {len(added)} added, {unchanged} unchanged")
        return changed, added
    finally:
        if zip_source is not None:
            zip_source.close()
        for handle in reversed(handles):
            try:
                handle.close()
            except OSError:
                pass


def update_installer(path: Path, version: str, payload_hash: str) -> tuple[bool, bool]:
    with path.open("r", encoding="utf-8", newline="") as handle:
        original = handle.read()
    old_version = read_version(original)
    validate_version(version)
    url = f"https://github.com/SaruTeki/Voxora/releases/download/v{version}/Voxora-{version}-App-Windows.zip"
    assembly_version = version + ".0"
    text = original

    def replace(pattern: str, value: str, label: str) -> None:
        nonlocal text
        text, count = re.subn(pattern, lambda match: match.group(1) + value + match.group(2), text, count=1)
        if count != 1:
            raise BuildError(f"cannot update {label} in Installer.cs")

    replace(r'(const string Version=")[^"]*(";)', version, "Version")
    replace(r'(const string PayloadUrl=")[^"]*(";)', url, "PayloadUrl")
    replace(r'(const string PayloadHash=")[^"]*(";)', payload_hash, "PayloadHash")
    replace(r'(\[assembly: AssemblyVersion\(")[^"]*("\)\])', assembly_version, "AssemblyVersion")
    replace(r'(\[assembly: AssemblyFileVersion\(")[^"]*("\)\])', assembly_version, "AssemblyFileVersion")

    changed = text != original
    if changed:
        with path.open("w", encoding="utf-8", newline="") as handle:
            handle.write(text)
    return changed, old_version != version


def update_launcher(path: Path, version: str) -> bool:
    with path.open("r", encoding="utf-8", newline="") as handle:
        original = handle.read()
    validate_version(version)
    assembly_version = version + ".0"
    text, count = re.subn(
        r'(\[assembly: AssemblyVersion\(")[^"]*("\)\])',
        lambda match: match.group(1) + assembly_version + match.group(2),
        original,
        count=1,
    )
    if count != 1:
        raise BuildError("cannot update AssemblyVersion in Launcher.cs")
    text, count = re.subn(
        r'(\[assembly: AssemblyFileVersion\(")[^"]*("\)\])',
        lambda match: match.group(1) + assembly_version + match.group(2),
        text,
        count=1,
    )
    if count != 1:
        raise BuildError("cannot update AssemblyFileVersion in Launcher.cs")
    changed = text != original
    if changed:
        with path.open("w", encoding="utf-8", newline="") as handle:
            handle.write(text)
    return changed


def update_uninstaller(path: Path, version: str) -> bool:
    with path.open("r", encoding="utf-8", newline="") as handle:
        original = handle.read()
    validate_version(version)
    assembly_version = version + ".0"
    text, count = re.subn(r'(const string Version=")[^"]*(";)', lambda match: match.group(1) + version + match.group(2), original, count=1)
    if count != 1:
        raise BuildError("cannot update Version in Uninstaller.cs")
    for name in ("AssemblyVersion", "AssemblyFileVersion"):
        text, count = re.subn(
            r'(\[assembly: ' + name + r'\(")[^"]*("\)\])',
            lambda match: match.group(1) + assembly_version + match.group(2),
            text,
            count=1,
        )
        if count != 1:
            raise BuildError(f"cannot update {name} in Uninstaller.cs")
    changed = text != original
    if changed:
        with path.open("w", encoding="utf-8", newline="") as handle:
            handle.write(text)
    return changed


def find_csc(explicit: str | None) -> str:
    if explicit:
        path = Path(explicit)
        if not path.is_file():
            raise BuildError(f"csc.exe not found: {path}")
        return str(path)
    windir = os.environ.get("WINDIR", r"C:\Windows")
    for candidate in (
        Path(windir) / "Microsoft.NET" / "Framework64" / "v4.0.30319" / "csc.exe",
        Path(windir) / "Microsoft.NET" / "Framework" / "v4.0.30319" / "csc.exe",
    ):
        if candidate.is_file():
            return str(candidate)
    found = shutil.which("csc")
    if found:
        return found
    raise BuildError("csc.exe not found; install .NET Framework 4.x or pass --csc")


def assemble_setup(stub_path: Path, payload_path: Path, payload_digest: bytes, staged_setup: Path) -> tuple[str, int]:
    stub_size = stub_path.stat().st_size
    payload_size = payload_path.stat().st_size
    footer = FOOTER_MAGIC + struct.pack("<qq", stub_size, payload_size) + payload_digest
    digest = hashlib.sha256()
    try:
        with staged_setup.open("wb") as output:
            for part in (stub_path, payload_path):
                with part.open("rb") as handle:
                    for chunk in iter(lambda: handle.read(CHUNK_SIZE), b""):
                        output.write(chunk)
                        digest.update(chunk)
            output.write(footer)
            digest.update(footer)
            output.flush()
            os.fsync(output.fileno())
    except OSError as error:
        raise BuildError(f"cannot write {staged_setup}: {error}") from error

    offset, length, stored = read_footer(staged_setup)
    if offset != stub_size or length != payload_size or stored != payload_digest:
        raise BuildError("assembled setup failed footer verification")
    if staged_setup.stat().st_size != stub_size + payload_size + FOOTER_SIZE:
        raise BuildError("assembled setup has an unexpected size")
    return digest.hexdigest(), stub_size + payload_size + FOOTER_SIZE


WINDOWS_RESERVED = {"CON", "PRN", "AUX", "NUL", *(f"COM{i}" for i in range(1, 10)), *(f"LPT{i}" for i in range(1, 10))}


def update_path_allowed(relative: str) -> bool:
    if is_temporary_entry(relative):
        return False
    parts = relative.split("/")
    for part in parts:
        if not part or part in (".", "..") or part != part.strip() or part.endswith("."):
            return False
        if any(ord(char) < 32 or char in '<>:"|?*' for char in part):
            return False
        if part.split(".", 1)[0].upper() in WINDOWS_RESERVED:
            return False
    if not parts or parts[0].lower() == "python":
        return False
    return relative.lower() not in ("data-location.txt", "installation-info.txt")


def runtime_fingerprint_zip(archive: zipfile.ZipFile) -> str:
    digest = hashlib.sha256()
    for info in archive.infolist():
        name = info.filename
        if name.startswith("Voxora/python/") and not name.endswith("/"):
            digest.update(name.encode("utf-8"))
            digest.update(b"\0")
            digest.update(str(info.file_size).encode("ascii"))
            digest.update(b":")
            digest.update(str(info.CRC).encode("ascii"))
            digest.update(b"\n")
    return digest.hexdigest()


def runtime_fingerprint(source_kind: str, source_path: Path) -> str:
    if source_kind == "setup":
        offset, length, _ = read_footer(source_path)
        region = RegionFile(source_path, offset, length)
        buffered = io.BufferedReader(region, buffer_size=1024 * 1024)
        try:
            with zipfile.ZipFile(buffered, "r") as archive:
                return runtime_fingerprint_zip(archive)
        finally:
            buffered.close()
            region.close()
    with zipfile.ZipFile(source_path, "r") as archive:
        return runtime_fingerprint_zip(archive)


def stage_update_package(payload_path: Path, version: str, output_dir: Path, staged_tmp_paths: list[Path]) -> tuple[Path, Path, str, int, int]:
    zip_name = f"Voxora-{version}-Update.zip"
    manifest_name = f"Voxora-{version}-Update.json"
    staged_zip = output_dir / ("." + zip_name + ".tmp")
    staged_manifest = output_dir / ("." + manifest_name + ".tmp")
    staged_tmp_paths.extend([staged_zip, staged_manifest])
    required = {"Voxora.exe", "Uninstall.exe", "desktop.py", "journal.py", "dashboard.html", "dashboard.js", "updater.py"}
    seen: set[str] = set()
    count = 0
    try:
        with zipfile.ZipFile(payload_path, "r") as source, zipfile.ZipFile(
            staged_zip, "w", compression=zipfile.ZIP_DEFLATED, allowZip64=True, compresslevel=6
        ) as target:
            for info in source.infolist():
                name = info.filename.replace("\\", "/")
                if info.is_dir() or not name.startswith("Voxora/"):
                    continue
                relative = name[len("Voxora/"):]
                if not update_path_allowed(relative):
                    continue
                entry = zipfile.ZipInfo("Voxora/" + relative, date_time=info.date_time)
                entry.compress_type = zipfile.ZIP_DEFLATED
                entry.external_attr = info.external_attr
                target.writestr(entry, source.read(info))
                seen.add(relative)
                count += 1
        missing = sorted(required - seen)
        if missing:
            raise BuildError("update package is missing " + ", ".join(missing))
        digest = sha256_file(staged_zip).hex()
        manifest = {
            "version": version,
            "asset": zip_name,
            "sha256": digest,
            "requires_full_setup": False,
        }
        staged_manifest.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    except OSError as error:
        raise BuildError(f"cannot create update package: {error}") from error
    return staged_zip, staged_manifest, digest, staged_zip.stat().st_size, count


def write_atomic(path: Path, data: bytes) -> None:
    temporary = path.with_name("." + path.name + ".tmp")
    try:
        with temporary.open("wb") as handle:
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(temporary, path)
    except OSError as error:
        raise BuildError(f"cannot write {path}: {error}") from error
    finally:
        try:
            if temporary.exists():
                temporary.unlink()
        except OSError:
            pass


def publish_outputs(staged: list[tuple[Path, Path]]) -> None:
    """Replace output files as a batch and restore the old files on failure."""
    records: list[tuple[Path, Path | None]] = []
    current_final: Path | None = None
    current_backup: Path | None = None
    try:
        for temporary, final in staged:
            current_final, current_backup = final, None
            if final.exists():
                backup = final.with_name(f".{final.name}.{os.getpid()}.bak")
                if backup.exists():
                    backup.unlink()
                os.replace(final, backup)
                current_backup = backup
            os.replace(temporary, final)
            records.append((final, current_backup))
            current_backup = None
        for _, backup in records:
            if backup is not None:
                try:
                    backup.unlink()
                except OSError:
                    log(f"Warning: could not delete backup {backup}")
    except OSError as error:
        if current_backup is not None and current_backup.exists():
            try:
                if current_final is not None and not current_final.exists():
                    os.replace(current_backup, current_final)
            except OSError:
                pass
        for final, backup in reversed(records):
            try:
                if backup is not None and backup.exists():
                    if final.exists():
                        final.unlink()
                    os.replace(backup, final)
            except OSError:
                pass
        raise BuildError(f"cannot replace output files: {error}. Close any running setup or Voxora and retry.") from error


def run_install_test(
    csc: str,
    repo_dir: Path,
    version: str,
    installer_source: Path,
    staged_setup: Path,
    test_root: Path,
    work_dir: Path,
    expected_files: dict[str, Path],
) -> None:
    test_exe = work_dir / "Setup-test.exe"
    log("Compiling TEST stub ...")
    compile_stub(csc, repo_dir, installer_source, test_exe, test=True)
    log(f"Running install test into {test_root} (this folder is replaced by the test installation) ...")
    result = subprocess.run(
        [str(test_exe), "--install-test", str(staged_setup), str(test_root)],
        cwd=str(repo_dir),
        capture_output=True,
    )
    marker = test_root / "install-test.txt"
    marker_text = marker.read_text(encoding="utf-8", errors="replace").strip() if marker.is_file() else ""
    if result.returncode != 0 or not marker_text.startswith("passed"):
        details = decode_output(result.stdout + result.stderr).strip()
        message = f"install test failed (exit {result.returncode})"
        if marker_text:
            message += f": {marker_text}"
        if details:
            message += f"\n{details}"
        raise BuildError(message)
    install_dir = test_root / version
    for required in (install_dir / "Voxora.exe", install_dir / "python" / "python.exe"):
        if not required.is_file():
            raise BuildError(f"install test incomplete: missing {required}")
    for relative, expected in expected_files.items():
        installed = install_dir / relative
        if not installed.is_file() or installed.read_bytes() != expected.read_bytes():
            raise BuildError(f"install test mismatch for {relative}")
    log(f"Install test passed: {marker_text}")
    log(f"Running in-place update test in {test_root} ...")
    update_result = subprocess.run(
        [str(test_exe), "--update-test", str(staged_setup), str(test_root)],
        cwd=str(repo_dir),
        capture_output=True,
    )
    update_marker = test_root / "update-test.txt"
    update_text = update_marker.read_text(encoding="utf-8", errors="replace").strip() if update_marker.is_file() else ""
    if update_result.returncode != 0 or not update_text.startswith("passed"):
        details = decode_output(update_result.stdout + update_result.stderr).strip()
        message = f"update test failed (exit {update_result.returncode})"
        if update_text:
            message += f": {update_text}"
        if details:
            message += f"\n{details}"
        raise BuildError(message)
    for relative, expected in expected_files.items():
        installed = install_dir / relative
        if not installed.is_file() or installed.read_bytes() != expected.read_bytes():
            raise BuildError(f"update test mismatch for {relative}")
    log(f"Update test passed: {update_text}")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="build_setup.py",
        description=(
            "Rebuild the Voxora offline Windows setup: sync the payload from the repository, compute its SHA-256, "
            "update Installer.cs, compile the stub and append the payload. Sources and outputs are replaced only after the build and optional test succeed."
        ),
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=(
            "Examples:\n"
            "  python build_setup.py --from-setup Voxora-1.5.3-Setup.exe\n"
            "  python build_setup.py --from-setup Voxora-1.5.3-Setup.exe --version 1.6.1\n"
            "  python build_setup.py --payload-zip runtime.zip --version 1.6.1 --output-dir dist\n"
            r"  python build_setup.py --from-setup Voxora-1.5.3-Setup.exe --test-root C:\vx-test" + "\n"
        ),
    )
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--from-setup", metavar="SETUP", help="reuse the payload embedded in an existing offline Voxora setup")
    source.add_argument("--payload-zip", metavar="ZIP", help="use a runtime-only ZIP containing Voxora/Voxora.exe and Voxora/python/python.exe")
    parser.add_argument(
        "--version",
        metavar="X.Y.Z",
        help="release version; defaults to Version in Installer.cs. Also updates Launcher.cs and rebuilds Voxora.exe in the payload when Launcher.cs differs from the payload copy.",
    )
    parser.add_argument("--output-dir", metavar="DIR", help="output folder (default: <repo>/dist)")
    parser.add_argument("--repo-dir", metavar="DIR", help="repository folder (default: folder of this script)")
    parser.add_argument("--csc", metavar="CSC", help="path to csc.exe (default: .NET Framework 4.x)")
    parser.add_argument("--test-root", metavar="DIR", help="compile a TEST stub and run the install and in-place update tests in DIR; DIR must be new or empty and is replaced")
    parser.add_argument("--keep-work", action="store_true", help="keep the temporary stub and payload files")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    repo_dir = Path(args.repo_dir).resolve() if args.repo_dir else Path(__file__).resolve().parent
    output_dir = Path(args.output_dir).resolve() if args.output_dir else repo_dir / "dist"
    installer_source = repo_dir / "Installer.cs"
    launcher_source = repo_dir / "Launcher.cs"
    uninstaller_source = repo_dir / "Uninstaller.cs"
    icon = repo_dir / "icon.ico"
    work_dir: Path | None = None
    staged_tmp_paths: list[Path] = []
    try:
        if not installer_source.is_file():
            raise BuildError(f"Installer.cs not found in {repo_dir}")
        if not uninstaller_source.is_file():
            raise BuildError(f"Uninstaller.cs not found in {repo_dir}")
        if not icon.is_file():
            raise BuildError(f"icon.ico not found in {repo_dir}")
        source_kind = "setup" if args.from_setup else "zip"
        source_path = Path(args.from_setup or args.payload_zip).resolve()
        if not source_path.is_file():
            raise BuildError(f"source not found: {source_path}")

        installer_original = installer_source.read_bytes()
        try:
            installer_text = installer_original.decode("utf-8")
        except UnicodeDecodeError as error:
            raise BuildError(f"Installer.cs is not valid UTF-8: {error}") from error
        version = read_version(installer_text)
        if args.version:
            version = args.version
        validate_version(version)

        launcher_original = launcher_source.read_bytes() if launcher_source.is_file() else None
        if launcher_original is not None:
            try:
                launcher_text = launcher_original.decode("utf-8")
            except UnicodeDecodeError as error:
                raise BuildError(f"Launcher.cs is not valid UTF-8: {error}") from error
            validate_product_parity(launcher_text, installer_text)

        uninstaller_original = uninstaller_source.read_bytes()
        try:
            uninstaller_text = uninstaller_original.decode("utf-8")
        except UnicodeDecodeError as error:
            raise BuildError(f"Uninstaller.cs is not valid UTF-8: {error}") from error
        validate_product_parity(uninstaller_text, installer_text)

        notes_source = repo_dir / "RELEASE_NOTES.md"
        if notes_source.is_file():
            if version not in notes_source.read_text(encoding="utf-8"):
                raise BuildError(f"RELEASE_NOTES.md does not mention version {version}; update the release notes before building.")

        journal_source = repo_dir / "journal.py"
        if journal_source.is_file():
            match = re.search(r"^VERSION\s*=\s*['\"]([^'\"]+)['\"]", journal_source.read_text(encoding="utf-8"), re.M)
            if not match:
                raise BuildError("journal.py does not define VERSION; update it before building.")
            if match.group(1) != version:
                raise BuildError(f"journal.py VERSION is {match.group(1)} but build version is {version}; update journal.py before building.")

        test_root = validate_test_root(args.test_root, repo_dir, output_dir, source_path) if args.test_root else None
        csc = find_csc(args.csc)

        try:
            output_dir.mkdir(parents=True, exist_ok=True)
        except OSError as error:
            raise BuildError(f"cannot create output folder {output_dir}: {error}") from error
        if not output_dir.is_dir():
            raise BuildError(f"output path is not a folder: {output_dir}")

        repo_files = collect_repo_files(repo_dir)
        if not repo_files:
            raise BuildError(f"no application files found in {repo_dir}")

        if launcher_original is None:
            repo_files.pop("Launcher.cs", None)

        work_dir = Path(tempfile.mkdtemp(prefix="voxora-build-"))
        work_installer = work_dir / "Installer.cs"
        work_installer.write_bytes(installer_original)

        launcher_work: Path | None = None
        if launcher_original is not None:
            launcher_work = work_dir / "Launcher.cs"
            launcher_work.write_bytes(launcher_original)
            update_launcher(launcher_work, version)
            validate_assembly_versions(launcher_work.read_text("utf-8"), version, "Launcher.cs")
            repo_files["Launcher.cs"] = launcher_work

        uninstaller_work = work_dir / "Uninstaller.cs"
        uninstaller_work.write_bytes(uninstaller_original)
        update_uninstaller(uninstaller_work, version)
        validate_assembly_versions(uninstaller_work.read_text("utf-8"), version, "Uninstaller.cs")
        repo_files["Uninstaller.cs"] = uninstaller_work

        payload_path = work_dir / "payload.zip"
        setup_name = f"Voxora-{version}-Setup.exe"

        log(f"Repository: {repo_dir}")
        log(f"Version: {version}")
        origin = "embedded payload" if source_kind == "setup" else "runtime ZIP"
        log(f"Source: {source_path} ({origin})")

        source_runtime = runtime_fingerprint(source_kind, source_path)
        changed, added = rewrite_payload(source_kind, source_path, repo_files, payload_path, csc, repo_dir, launcher_work, uninstaller_work, work_dir)
        if changed:
            log("Updated payload files: " + ", ".join(changed))
        if added:
            log("Added payload files: " + ", ".join(added))

        payload_digest = sha256_file(payload_path)
        payload_hex = payload_digest.hex()
        log(f"Payload: {payload_path.stat().st_size} bytes, SHA-256 {payload_hex}")

        installer_changed, installer_version_changed = update_installer(work_installer, version, payload_hex)
        validate_assembly_versions(work_installer.read_text("utf-8"), version, "Installer.cs")

        stub_path = work_dir / "stub" / setup_name
        log(f"Compiling stub with {csc} ...")
        compile_stub(csc, repo_dir, work_installer, stub_path)

        staged_setup = output_dir / ("." + setup_name + ".tmp")
        staged_sha = output_dir / f".Voxora-{version}-SHA256.txt.tmp"
        staged_notes = output_dir / f".Voxora-{version}-RELEASE-NOTES.md.tmp"
        staged_tmp_paths.extend([staged_setup, staged_sha, staged_notes])

        setup_digest, final_size = assemble_setup(stub_path, payload_path, payload_digest, staged_setup)
        with staged_sha.open("w", encoding="ascii", newline="\n") as handle:
            handle.write(f"{setup_digest}  {setup_name}\n")
        staged: list[tuple[Path, Path]] = [
            (staged_setup, output_dir / setup_name),
            (staged_sha, output_dir / f"Voxora-{version}-SHA256.txt"),
        ]
        update_name = f"Voxora-{version}-Update.zip"
        manifest_name = f"Voxora-{version}-Update.json"
        update_digest = ""
        update_size = 0
        update_count = 0
        if source_runtime == runtime_fingerprint("zip", payload_path):
            staged_update, staged_update_manifest, update_digest, update_size, update_count = stage_update_package(
                payload_path, version, output_dir, staged_tmp_paths
            )
            staged.append((staged_update, output_dir / update_name))
            staged.append((staged_update_manifest, output_dir / manifest_name))
        else:
            log("Warning: Python runtime changed; in-app update package skipped. Publish the full setup only.")
        notes_target = None
        if notes_source.is_file():
            staged_notes.write_bytes(notes_source.read_bytes())
            notes_target = output_dir / f"Voxora-{version}-RELEASE-NOTES.md"
            staged.append((staged_notes, notes_target))

        if test_root is not None:
            expected_files: dict[str, Path] = {}
            for name in ("BUILD.md", "CHANGELOG.md", "RELEASE_NOTES.md", "README.md", "README.fr.md"):
                candidate = repo_dir / name
                if candidate.is_file():
                    expected_files[name] = candidate
            if launcher_work is not None:
                expected_files["Launcher.cs"] = launcher_work
            expected_files["Uninstaller.cs"] = uninstaller_work
            run_install_test(csc, repo_dir, version, work_installer, staged_setup, test_root, work_dir, expected_files)

        installer_new = work_installer.read_bytes()
        launcher_new = launcher_work.read_bytes() if launcher_work is not None else None
        launcher_changed = launcher_new is not None and launcher_new != launcher_original
        uninstaller_new = uninstaller_work.read_bytes()
        uninstaller_changed = uninstaller_new != uninstaller_original

        installer_written = False
        launcher_written = False
        uninstaller_written = False
        try:
            if installer_changed:
                write_atomic(installer_source, installer_new)
                installer_written = True
            if launcher_changed and launcher_new is not None and launcher_original is not None:
                write_atomic(launcher_source, launcher_new)
                launcher_written = True
            if uninstaller_changed:
                write_atomic(uninstaller_source, uninstaller_new)
                uninstaller_written = True
            publish_outputs(staged)
        except BuildError:
            if uninstaller_written:
                try:
                    write_atomic(uninstaller_source, uninstaller_original)
                except BuildError as error:
                    log(f"Warning: could not restore Uninstaller.cs: {error}")
            if launcher_written and launcher_original is not None:
                try:
                    write_atomic(launcher_source, launcher_original)
                except BuildError as error:
                    log(f"Warning: could not restore Launcher.cs: {error}")
            if installer_written:
                try:
                    write_atomic(installer_source, installer_original)
                except BuildError as error:
                    log(f"Warning: could not restore Installer.cs: {error}")
            raise

        staged_tmp_paths.clear()
        if installer_changed:
            detail = "PayloadHash, version " + version if installer_version_changed else "PayloadHash"
            log(f"Installer.cs updated ({detail})")
        else:
            log("Installer.cs already up to date")
        if launcher_changed:
            log(f"Launcher.cs updated (version {version})")
        if uninstaller_changed:
            log(f"Uninstaller.cs updated (version {version})")
        log(f"Setup: {output_dir / setup_name}")
        log(f"Size: {final_size} bytes ({final_size / 1024 ** 3:.2f} GiB)")
        log(f"SHA-256: {setup_digest}")
        log(f"SHA-256 file: {output_dir / f'Voxora-{version}-SHA256.txt'}")
        if update_digest:
            log(f"In-app update: {output_dir / update_name} ({update_size} bytes, {update_count} files, SHA-256 {update_digest})")
            log(f"In-app update manifest: {output_dir / manifest_name}")
        if notes_target is not None:
            log(f"Release notes copy: {notes_target}")
        else:
            log("Warning: RELEASE_NOTES.md is missing; no notes copy written.")
        log("Build complete.")
        return 0
    except BuildError as error:
        print(f"[build_setup] Error: {error}", file=sys.stderr, flush=True)
        return 1
    except KeyboardInterrupt:
        print("[build_setup] Cancelled.", file=sys.stderr, flush=True)
        return 130
    finally:
        for temporary in staged_tmp_paths:
            try:
                if temporary.exists():
                    temporary.unlink()
            except OSError:
                pass
        if work_dir is not None and work_dir.exists():
            if args.keep_work:
                print(f"[build_setup] Work folder kept: {work_dir}", flush=True)
            else:
                shutil.rmtree(work_dir, ignore_errors=True)


if __name__ == "__main__":
    sys.exit(main())
