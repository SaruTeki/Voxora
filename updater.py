"""Find, download and apply Voxora updates from GitHub releases.

Updates contain only application files. The Python runtime, settings, models
and archives outside the application folder are never touched.
"""
import hashlib
import json
import os
import re
import shutil
import tempfile
import uuid
import zipfile
from pathlib import Path

import requests

import journal
import runtime
from downloads import download, validate_zip

REPOSITORY = 'SaruTeki/Voxora'
RELEASES_URL = f'https://github.com/{REPOSITORY}/releases'
API_LATEST = f'https://api.github.com/repos/{REPOSITORY}/releases/latest'
ASSET_PREFIX = f'https://github.com/{REPOSITORY}/releases/download/'
REQUIRED_FILES = ('Voxora.exe', 'Uninstall.exe', 'desktop.py', 'journal.py', 'dashboard.html', 'dashboard.js', 'updater.py')
PROTECTED_FILES = {'data-location.txt', 'installation-info.txt'}
WINDOWS_RESERVED = {'CON', 'PRN', 'AUX', 'NUL', *(f'COM{i}' for i in range(1, 10)), *(f'LPT{i}' for i in range(1, 10))}
MAX_MANIFEST_BYTES = 200_000
MAX_UPDATE_BYTES = 128 * 1024 * 1024


def parse_version(value):
    text = str(value or '').strip()
    if text[:1] in ('v', 'V'):
        text = text[1:]
    match = re.fullmatch(r'(\d+)\.(\d+)\.(\d+)(?:[-+].*)?', text)
    if not match:
        raise ValueError(f'Invalid version: {value!r}')
    return tuple(int(part) for part in match.groups())


def format_version(parts):
    return '.'.join(str(part) for part in parts)


def _trusted_asset_url(url):
    return isinstance(url, str) and url.startswith(ASSET_PREFIX)


def _trusted_release_url(url):
    return isinstance(url, str) and (url == RELEASES_URL or url.startswith(RELEASES_URL + '/'))


def check_update(current=None, timeout=(8, 15)):
    """Return the latest published release and how it can be installed."""
    current = current or journal.VERSION
    result = dict(
        ok=False, current=current, latest='', available=False, can_update=False,
        requires_full_setup=False, no_release=False, notes='', release_url=RELEASES_URL,
        error_code='', error='', manifest_url='', manifest_name='', manifest_sha256='',
        asset_url='', asset_name='', asset_size=0,
    )
    headers = {'User-Agent': f'Voxora/{current}', 'Accept': 'application/vnd.github+json'}
    try:
        response = requests.get(API_LATEST, headers=headers, timeout=timeout)
    except requests.RequestException as error:
        result.update(error_code='network', error=str(error))
        return result
    if response.status_code == 404:
        result.update(ok=True, latest=current, no_release=True)
        return result
    if response.status_code in (403, 429):
        code = 'rate_limit' if response.headers.get('X-RateLimit-Remaining') == '0' else 'http'
        result.update(error_code=code, error=f'HTTP {response.status_code}')
        return result
    if response.status_code >= 400:
        result.update(error_code='http', error=f'HTTP {response.status_code}')
        return result
    try:
        data = response.json()
    except ValueError:
        result.update(error_code='invalid', error='Invalid GitHub response')
        return result
    if not isinstance(data, dict):
        result.update(error_code='invalid', error='Invalid GitHub release')
        return result
    try:
        latest_parts = parse_version(data.get('tag_name'))
    except ValueError:
        result.update(error_code='invalid', error='Invalid release version')
        return result
    try:
        current_parts = parse_version(current)
    except ValueError:
        current_parts = (0, 0, 0)
    latest = format_version(latest_parts)
    release_url = data.get('html_url')
    if not _trusted_release_url(release_url):
        release_url = RELEASES_URL
    notes = str(data.get('body') or '')[:6000]
    result.update(ok=True, latest=latest, release_url=release_url, notes=notes)
    if latest_parts <= current_parts:
        return result
    result.update(available=True)
    assets = {}
    for asset in data.get('assets') or []:
        if isinstance(asset, dict) and isinstance(asset.get('name'), str):
            assets[asset['name']] = asset
    manifest_name = f'Voxora-{latest}-Update.json'
    zip_name = f'Voxora-{latest}-Update.zip'
    manifest = assets.get(manifest_name)
    archive = assets.get(zip_name)
    if not manifest or not archive:
        result.update(requires_full_setup=True)
        return result
    manifest_url = manifest.get('browser_download_url')
    archive_url = archive.get('browser_download_url')
    if not _trusted_asset_url(manifest_url) or not _trusted_asset_url(archive_url):
        result.update(requires_full_setup=True)
        return result
    digest = str(manifest.get('digest') or '').strip().lower()
    if digest.startswith('sha256:'):
        digest = digest[7:]
    if not re.fullmatch(r'[0-9a-f]{64}', digest):
        digest = ''
    try:
        archive_size = int(archive.get('size') or 0)
    except (TypeError, ValueError):
        archive_size = 0
    result.update(
        can_update=True, requires_full_setup=False,
        manifest_url=manifest_url, manifest_name=manifest_name, manifest_sha256=digest,
        asset_url=archive_url, asset_name=zip_name, asset_size=archive_size,
    )
    return result


def fetch_manifest(info):
    """Fetch and validate the small update manifest linked to the release."""
    url = info.get('manifest_url') if isinstance(info, dict) else None
    if not _trusted_asset_url(url):
        raise ValueError('Update manifest is unavailable')
    headers = {'User-Agent': f'Voxora/{journal.VERSION}'}
    last_error = None
    for attempt in range(2):
        try:
            response = requests.get(url, headers=headers, timeout=(8, 15))
            response.raise_for_status()
            break
        except requests.RequestException as error:
            last_error = error
            if attempt == 0:
                continue
            raise ValueError(f'Update manifest download failed: {error}') from error
    else:
        raise ValueError(f'Update manifest download failed: {last_error}')
    data = response.content
    if not data or len(data) > MAX_MANIFEST_BYTES:
        raise ValueError('Invalid update manifest size')
    expected_manifest = str(info.get('manifest_sha256') or '').strip().lower()
    if expected_manifest and hashlib.sha256(data).hexdigest() != expected_manifest:
        raise ValueError('Update manifest checksum mismatch')
    try:
        manifest = json.loads(data.decode('utf-8'))
    except (UnicodeDecodeError, ValueError) as error:
        raise ValueError('Invalid update manifest') from error
    if not isinstance(manifest, dict):
        raise ValueError('Invalid update manifest')
    if str(manifest.get('version') or '') != str(info.get('latest') or ''):
        raise ValueError('Update manifest version mismatch')
    if str(manifest.get('asset') or '') != str(info.get('asset_name') or ''):
        raise ValueError('Update manifest asset mismatch')
    if manifest.get('requires_full_setup'):
        raise ValueError('This version requires the full setup')
    digest = str(manifest.get('sha256') or '').strip().lower()
    if not re.fullmatch(r'[0-9a-f]{64}', digest):
        raise ValueError('Invalid update checksum')
    return manifest


def validate_update_archive(path):
    """Validate an application-only update archive and return its file entries."""
    validate_zip(path)
    files = {}
    total = 0
    seen = set()
    with zipfile.ZipFile(path) as archive:
        for info in archive.infolist():
            if info.is_dir():
                continue
            name = info.filename.replace('\\', '/')
            if not name.startswith('Voxora/'):
                raise ValueError('Update archive contains an unexpected path')
            relative = name[len('Voxora/'):]
            if not relative or relative.startswith('/') or ':' in relative:
                raise ValueError('Unsafe update archive path')
            parts = relative.split('/')
            for part in parts:
                if not part or part in ('.', '..') or part != part.strip() or part.endswith('.'):
                    raise ValueError('Unsafe update archive path')
                if any(ord(char) < 32 or char in '<>:"|?*' for char in part):
                    raise ValueError('Unsafe update archive path')
                if part.split('.', 1)[0].upper() in WINDOWS_RESERVED:
                    raise ValueError('Unsafe update archive path')
            if parts[0].lower() == 'python':
                raise ValueError('Update archive must not include the Python runtime')
            if relative.lower() in PROTECTED_FILES:
                raise ValueError('Update archive must not replace personal files')
            key = relative.lower()
            if key in seen:
                raise ValueError('Update archive contains duplicate paths')
            seen.add(key)
            total += info.file_size
            if total > MAX_UPDATE_BYTES:
                raise ValueError('Update archive is too large')
            files[relative] = info
    for required in REQUIRED_FILES:
        if required not in files:
            raise ValueError(f'Update archive is missing {required}')
    return files


def download_update(info, destination, progress=lambda done, total: None, cancel=None):
    """Download, verify and validate the application update archive."""
    manifest = fetch_manifest(info)
    path = Path(destination)
    downloaded = download(
        info.get('asset_url'), path, progress=progress, cancel=cancel,
        expected_sha256=manifest['sha256'],
    )
    validate_update_archive(downloaded)
    return manifest, downloaded


def register_uninstall_entry(app_root, version):
    """Keep Voxora visible in Windows Settings > Installed apps for an installed copy."""
    if os.name != 'nt':
        return
    app_root = Path(app_root)
    helper = app_root / 'Uninstall.exe'
    if not helper.is_file() or not (app_root / 'INSTALLATION-INFO.txt').is_file():
        return
    try:
        import winreg
        key_path = r'Software\Microsoft\Windows\CurrentVersion\Uninstall\Voxora'
        with winreg.CreateKeyEx(winreg.HKEY_CURRENT_USER, key_path, 0, winreg.KEY_SET_VALUE) as key:
            winreg.SetValueEx(key, 'DisplayName', 0, winreg.REG_SZ, 'Voxora')
            winreg.SetValueEx(key, 'DisplayVersion', 0, winreg.REG_SZ, str(version))
            winreg.SetValueEx(key, 'Publisher', 0, winreg.REG_SZ, 'SaruTeki')
            winreg.SetValueEx(key, 'InstallLocation', 0, winreg.REG_SZ, str(app_root))
            winreg.SetValueEx(key, 'DisplayIcon', 0, winreg.REG_SZ, str(app_root / 'icon.ico'))
            winreg.SetValueEx(key, 'UninstallString', 0, winreg.REG_SZ, '"' + str(helper) + '"')
            winreg.SetValueEx(key, 'NoModify', 0, winreg.REG_DWORD, 1)
            winreg.SetValueEx(key, 'NoRepair', 0, winreg.REG_DWORD, 1)
    except OSError:
        pass


def _update_installation_metadata(app_root, version):
    info_path = app_root / 'INSTALLATION-INFO.txt'
    if not info_path.is_file():
        return
    try:
        lines = info_path.read_text('utf-8', errors='replace').splitlines()
        output = []
        found = False
        for line in lines:
            if line.lower().startswith('version:'):
                output.append('Version: ' + version)
                found = True
            else:
                output.append(line)
        if not found:
            output.append('Version: ' + version)
        temporary = info_path.with_name('.INSTALLATION-INFO.txt.tmp')
        temporary.write_text('\n'.join(output) + '\n', 'utf-8')
        os.replace(temporary, info_path)
    except OSError:
        pass
    if os.name == 'nt' and app_root == runtime.APP_ROOT.resolve():
        try:
            import winreg
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r'Software\Voxora', 0, winreg.KEY_SET_VALUE) as key:
                winreg.SetValueEx(key, 'Version', 0, winreg.REG_SZ, version)
                winreg.SetValueEx(key, 'InstallPath', 0, winreg.REG_SZ, str(app_root))
        except OSError:
            pass
        register_uninstall_entry(app_root, version)


def apply_update(archive, version, app_root=None):
    """Replace application files atomically with rollback, keeping runtime and data."""
    parse_version(version)
    app_root = Path(app_root or runtime.APP_ROOT).resolve()
    if not app_root.is_dir() or not (app_root / 'desktop.py').is_file():
        raise ValueError('Voxora application folder not found')
    files = validate_update_archive(archive)
    try:
        stage = Path(tempfile.mkdtemp(prefix='.voxora-update-', dir=str(app_root.parent)))
        backup = Path(tempfile.mkdtemp(prefix='.voxora-update-backup-', dir=str(app_root.parent)))
    except OSError:
        stage = Path(tempfile.mkdtemp(prefix='.voxora-update-', dir=str(app_root)))
        backup = Path(tempfile.mkdtemp(prefix='.voxora-update-backup-', dir=str(app_root)))
    backups = []
    created = []
    temps = []
    try:
        with zipfile.ZipFile(archive) as source:
            for relative, info in files.items():
                target = stage / Path(relative)
                target.parent.mkdir(parents=True, exist_ok=True)
                with source.open(info) as reader, target.open('wb') as writer:
                    shutil.copyfileobj(reader, writer, 256 * 1024)
        for relative in files:
            staged_file = stage / Path(relative)
            destination = app_root / Path(relative)
            destination.parent.mkdir(parents=True, exist_ok=True)
            if destination.exists():
                saved = backup / Path(relative)
                saved.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(destination, saved)
                backups.append((destination, saved))
            else:
                created.append(destination)
            temporary = destination.with_name(destination.name + '.voxora-update-' + uuid.uuid4().hex)
            temps.append(temporary)
            shutil.copy2(staged_file, temporary)
            os.replace(temporary, destination)
            temps.remove(temporary)
        _update_installation_metadata(app_root, version)
        shutil.rmtree(app_root / '__pycache__', ignore_errors=True)
    except Exception:
        for destination, saved in reversed(backups):
            try:
                if saved.exists():
                    shutil.copy2(saved, destination)
            except OSError:
                pass
        for destination in created:
            try:
                destination.unlink(missing_ok=True)
            except OSError:
                pass
        raise
    finally:
        for temporary in temps:
            try:
                temporary.unlink(missing_ok=True)
            except OSError:
                pass
        shutil.rmtree(stage, ignore_errors=True)
        shutil.rmtree(backup, ignore_errors=True)
    return version
