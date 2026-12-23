"""Build the standalone Windows installer for Voxora (Rust app, no Python runtime).

Outputs in rust/dist/:
  Voxora-<version>-Rust-Setup.exe      offline installer (app, Whisper CPU, Piper, Argos)
  Voxora-<version>-Rust-Update.json    manifest used by the in-app updater
  Voxora-<version>-Rust-SHA256.txt     SHA-256 of the installer
  Voxora-<version>-CUDA-Pack.zip       optional NVIDIA CUDA DLLs for Whisper, downloaded on demand

Usage: python rust/package.py [--skip-build]
"""
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import sys
import time
import zipfile

ROOT = pathlib.Path(os.path.abspath(__file__)).parent
REPO = ROOT.parent
BUILD = ROOT / 'build'
PAYLOAD_DIR = BUILD / 'package' / 'Voxora'
DIST = ROOT / 'dist'
MAGIC = b'VOXORAR1'
FOOTER_LEN = 8 + 8 + 8 + 32

# DLLs extracted from the optional CUDA pack (same list as whisper.rs CUDA_PACK_FILES).
CUDA_DLLS = [
    'whisper.dll',
    'ggml.dll',
    'ggml-base.dll',
    'ggml-cpu.dll',
    'ggml-cuda.dll',
    'cublas64_12.dll',
    'cublasLt64_12.dll',
    'cudart64_12.dll',
]
VC_DLLS = ['msvcp140.dll', 'msvcp140_1.dll', 'vcomp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll']


def app_version():
    text = (ROOT / 'src' / 'main.rs').read_text(encoding='utf-8')
    marker = 'pub(crate) const VERSION: &str = "'
    start = text.index(marker) + len(marker)
    version = text[start:text.index('"', start)]
    numeric = version.split('-')[0]
    return version, numeric


def log(message):
    print(f'[{time.strftime("%H:%M:%S")}] {message}', flush=True)


def run(command, cwd=None, env=None):
    log(' '.join(str(part) for part in command))
    result = subprocess.run(command, cwd=cwd, env=env)
    if result.returncode != 0:
        raise SystemExit(f'Command failed with exit code {result.returncode}: {command[0]}')


def build_app():
    run(['powershell.exe', '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', str(ROOT / 'build.ps1'), 'build', '--release'])
    env = os.environ.copy()
    cargo = pathlib.Path.home() / '.cargo' / 'bin'
    cargo_exe = cargo / 'cargo.exe'
    tools = pathlib.Path(os.environ.get('LOCALAPPDATA', '')) / 'Programs' / 'rust-gnu-tools' / 'bin'
    env['PATH'] = os.pathsep.join([str(cargo), str(tools), env.get('PATH', '')])
    run(
        [
            str(cargo_exe), '+stable-x86_64-pc-windows-gnu', 'build', '--release',
            '--manifest-path', str(ROOT / 'installer' / 'Cargo.toml'),
        ],
        cwd=REPO,
        env=env,
    )


def tree_size(path):
    total = 0
    for directory, _dirs, files in os.walk(path):
        for name in files:
            try:
                total += (pathlib.Path(directory) / name).stat().st_size
            except OSError:
                pass
    return total


def copy_file(source, target):
    if not source.is_file():
        raise SystemExit(f'Missing file for the payload: {source}')
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)


def stage_payload():
    log('Staging application payload')
    if PAYLOAD_DIR.exists():
        shutil.rmtree(PAYLOAD_DIR)
    PAYLOAD_DIR.mkdir(parents=True)

    exe = ROOT / 'target' / 'release' / 'voxora-desktop.exe'
    if not exe.is_file():
        raise SystemExit(f'Release executable missing: {exe}')
    copy_file(exe, PAYLOAD_DIR / 'voxora-desktop.exe')
    copy_file(ROOT / 'target' / 'release' / 'WebView2Loader.dll', PAYLOAD_DIR / 'WebView2Loader.dll')

    installer = ROOT / 'installer' / 'target' / 'release' / 'voxora-installer.exe'
    if not installer.is_file():
        raise SystemExit(f'Installer executable missing: {installer}')
    copy_file(installer, PAYLOAD_DIR / 'Uninstall.exe')

    # Interface assets and Piper voice catalog.
    shutil.copytree(REPO / 'assets', PAYLOAD_DIR / 'assets')

    # Whisper CPU engine (official whisper.cpp DLLs).
    whisper_cpu = ROOT / 'vendor' / 'whisper-cpu'
    for name in ['whisper.dll', 'ggml.dll', 'ggml-base.dll', 'ggml-cpu.dll']:
        copy_file(whisper_cpu / name, PAYLOAD_DIR / 'whisper' / name)

    # Piper: ONNX Runtime, eSpeak NG data and the Visual C++ runtime DLLs.
    copy_file(ROOT / 'vendor' / 'ort' / 'onnxruntime.dll', PAYLOAD_DIR / 'onnxruntime.dll')
    for name in VC_DLLS:
        copy_file(ROOT / 'vendor' / 'vcredist' / name, PAYLOAD_DIR / name)
    espeak = REPO / 'vendor' / 'piper_tts' / 'espeak-ng-data'
    if not espeak.is_dir():
        raise SystemExit(f'Missing eSpeak NG data: {espeak}')
    shutil.copytree(espeak, PAYLOAD_DIR / 'espeak-ng-data')

    log(f'Payload staged: {tree_size(PAYLOAD_DIR) / 1048576:.0f} MB')


def make_payload_zip(archive_path):
    log(f'Compressing payload -> {archive_path.name}')
    files = []
    for directory, _dirs, names in os.walk(PAYLOAD_DIR):
        for name in names:
            path = pathlib.Path(directory) / name
            files.append(path)
    files.sort()
    total = len(files)
    started = time.time()
    with zipfile.ZipFile(archive_path, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=5, allowZip64=True) as archive:
        for index, path in enumerate(files, 1):
            arcname = 'Voxora/' + path.relative_to(PAYLOAD_DIR).as_posix()
            archive.write(path, arcname)
            if index % 250 == 0 or index == total:
                log(f'  zipped {index}/{total} files ({time.time() - started:.0f}s)')
    log(f'Payload archive: {archive_path.stat().st_size / 1048576:.0f} MB')


def build_installer_exe(version, numeric, archive_path):
    installer = ROOT / 'installer' / 'target' / 'release' / 'voxora-installer.exe'
    if not installer.is_file():
        raise SystemExit(f'Installer executable missing: {installer}')
    DIST.mkdir(parents=True, exist_ok=True)
    setup = DIST / f'Voxora-{numeric}-Rust-Setup.exe'
    log(f'Assembling {setup.name}')
    with open(installer, 'rb') as source, open(setup, 'wb') as output:
        shutil.copyfileobj(source, output, length=1024 * 1024)
        offset = output.tell()
        with open(archive_path, 'rb') as payload:
            shutil.copyfileobj(payload, output, length=1024 * 1024)
        output.flush()
        length = output.tell() - offset
        hasher = hashlib.sha256()
        with open(archive_path, 'rb') as payload:
            for chunk in iter(lambda: payload.read(1024 * 1024), b''):
                hasher.update(chunk)
        digest = hasher.digest()
        output.write(MAGIC)
        output.write(offset.to_bytes(8, 'little'))
        output.write(length.to_bytes(8, 'little'))
        output.write(digest)
    setup_hash = hashlib.sha256()
    with open(setup, 'rb') as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b''):
            setup_hash.update(chunk)
    sha = setup_hash.hexdigest()
    (DIST / f'Voxora-{numeric}-Rust-SHA256.txt').write_text(f'{sha}  {setup.name}\n', encoding='ascii')
    manifest = {
        'version': numeric,
        'asset': setup.name,
        'sha256': sha,
    }
    (DIST / f'Voxora-{numeric}-Rust-Update.json').write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
    log(f'Installer ready: {setup} ({setup.stat().st_size / 1048576:.0f} MB)')
    log(f'SHA-256: {sha}')


def build_cuda_pack(numeric):
    """Pack the NVIDIA CUDA DLLs for Whisper (published next to the installer)."""
    source = ROOT / 'vendor' / 'whisper-cuda'
    missing = [name for name in CUDA_DLLS if not (source / name).is_file()]
    if missing:
        raise SystemExit(f'Missing CUDA DLLs in {source}: {", ".join(missing)}')
    DIST.mkdir(parents=True, exist_ok=True)
    archive_path = DIST / f'Voxora-{numeric}-CUDA-Pack.zip'
    log(f'Packing CUDA pack -> {archive_path.name}')
    started = time.time()
    with zipfile.ZipFile(archive_path, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=5, allowZip64=True) as archive:
        for name in CUDA_DLLS:
            archive.write(source / name, name)
    hasher = hashlib.sha256()
    with open(archive_path, 'rb') as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b''):
            hasher.update(chunk)
    log(f'CUDA pack ready: {archive_path} ({archive_path.stat().st_size / 1048576:.0f} MB, {time.time() - started:.0f}s)')
    log(f'CUDA pack SHA-256: {hasher.hexdigest()}')


def main():
    skip_build = '--skip-build' in sys.argv[1:]
    full_version, numeric = app_version()
    log(f'Voxora {full_version} (installer {numeric})')
    if not skip_build:
        build_app()
    if not (ROOT / 'target' / 'release' / 'voxora-desktop.exe').is_file():
        raise SystemExit('Missing release executable; run without --skip-build.')
    if not (ROOT / 'installer' / 'target' / 'release' / 'voxora-installer.exe').is_file():
        raise SystemExit('Missing installer executable; run without --skip-build.')
    BUILD.mkdir(parents=True, exist_ok=True)
    stage_payload()
    archive = BUILD / 'Voxora-Rust-Payload.zip'
    make_payload_zip(archive)
    build_installer_exe(full_version, numeric, archive)
    build_cuda_pack(numeric)


if __name__ == '__main__':
    main()
