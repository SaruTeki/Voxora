"""Local support journal and diagnostic text.

The journal stores technical events only: no audio, no subtitle text and no
conversation history. It stays on this PC, next to the settings.
"""
import ctypes
import datetime
import platform
import sys
import threading
import time

import runtime

VERSION = '1.5.3'
MAX_BYTES = 400_000
LOCK = threading.Lock()
RECENT_LOCK = threading.Lock()
RECENT_ERRORS = {}


def log_path():
    return runtime.ROOT / 'journal.log'


def backup_path():
    return runtime.ROOT / 'journal.1.log'


def _clean(message):
    text = ' '.join(str(message).replace('\r', ' ').split('\n'))
    text = ' '.join(text.split())
    return text[:600] or '(sans message)'


def add(message, level='INFO'):
    # One line per event keeps the file readable and easy to attach to a report.
    line = f"{datetime.datetime.now():%Y-%m-%d %H:%M:%S} {level:<7} {_clean(message)}\n"
    path = log_path()
    with LOCK:
        try:
            if path.exists() and path.stat().st_size > MAX_BYTES:
                backup = backup_path()
                try:
                    backup.unlink()
                except OSError:
                    pass
                path.replace(backup)
            with path.open('a', encoding='utf-8') as file:
                file.write(line)
        except OSError:
            # A full or read-only disk must never stop audio capture.
            pass


def error(message):
    # A broken bridge can repeat the same error many times per second.
    text = _clean(message)
    now = time.monotonic()
    with RECENT_LOCK:
        if now - RECENT_ERRORS.get(text, 0) < 10:
            return
        if len(RECENT_ERRORS) > 64:
            RECENT_ERRORS.clear()
        RECENT_ERRORS[text] = now
    add(text, 'ERREUR')


def last_error():
    # Current file first, then the previous one after a rotation.
    for path in (log_path(), backup_path()):
        try:
            lines = path.read_text('utf-8', errors='replace').splitlines()
        except OSError:
            continue
        for line in reversed(lines):
            parts = line.split(None, 2)
            if len(parts) == 3 and parts[2].startswith('ERREUR'):
                return f'{parts[0]} {parts[1]} · {parts[2][6:].strip()}'
    return 'Aucune erreur enregistrée.'


def log_size():
    total = 0
    for path in (log_path(), backup_path()):
        try:
            total += path.stat().st_size
        except OSError:
            pass
    return total


def recent(limit=24):
    # Newest last. Only technical lines reach this list: no audio, no subtitles.
    entries = []
    for path in (backup_path(), log_path()):
        try:
            lines = path.read_text('utf-8', errors='replace').splitlines()
        except OSError:
            continue
        for line in lines:
            parts = line.split(None, 2)
            if len(parts) != 3:
                continue
            level, _, message = parts[2].partition(' ')
            entries.append(dict(date=parts[0], time=parts[1], level=level, message=message.strip()))
    return entries[-max(1, int(limit)):]


def clear():
    # Remove both files under the writer lock so rotation cannot race.
    with LOCK:
        for path in (log_path(), backup_path()):
            try:
                path.unlink(missing_ok=True)
            except OSError:
                return False
    add('Journal effacé · réglages et modèles conservés')
    return True


def windows_label():
    if sys.platform == 'win32':
        version = sys.getwindowsversion()
        name = 'Windows 11' if version.build >= 22000 else 'Windows 10' if version.major == 10 else f'Windows {version.major}.{version.minor}'
        machine = platform.machine() or 'inconnu'
        return f'{name} · {version.major}.{version.minor}.{version.build} ({machine})'
    return f'{platform.system()} {platform.release()} ({platform.machine() or "inconnu"})'


def _display_adapters():
    if sys.platform != 'win32':
        return []
    try:
        from ctypes import wintypes

        class DisplayDevice(ctypes.Structure):
            _fields_ = [('cb', wintypes.DWORD), ('DeviceName', wintypes.WCHAR * 32),
                        ('DeviceString', wintypes.WCHAR * 128), ('StateFlags', wintypes.DWORD),
                        ('DeviceID', wintypes.WCHAR * 128), ('DeviceKey', wintypes.WCHAR * 128)]

        user32 = ctypes.windll.user32
        user32.EnumDisplayDevicesW.argtypes = [wintypes.LPCWSTR, ctypes.POINTER(DisplayDevice), wintypes.DWORD]
        user32.EnumDisplayDevicesW.restype = wintypes.BOOL
        names = []
        for index in range(16):
            device = DisplayDevice()
            device.cb = ctypes.sizeof(DisplayDevice)
            if not user32.EnumDisplayDevicesW(None, index, ctypes.byref(device), 0):
                break
            if device.StateFlags & 0x1 and device.DeviceString.strip():
                names.append(device.DeviceString.strip())
        return list(dict.fromkeys(names))
    except Exception:
        return []


def gpu_info():
    try:
        import model_manager
        cuda = bool(model_manager.hardware().get('gpu'))
    except Exception:
        cuda = False
    names = _display_adapters() if sys.platform == 'win32' else []
    return dict(names=names, cuda=cuda)


def gpu_label():
    info = gpu_info()
    hardware = ', '.join(info['names']) if info['names'] else ('GPU NVIDIA détectée' if info['cuda'] else 'Aucun GPU détecté')
    return f'{hardware} · ' + ('CUDA disponible' if info['cuda'] else 'CUDA absent')


def diagnostic(config):
    config = config or {}
    languages = []
    for label, prefix in (('Discord', ''), ('Micro', 'mic_')):
        languages.append(f'{label} {config.get(prefix + "source", "?")} → {config.get(prefix + "target", "?")}')
    device = 'CUDA' if config.get('device') == 'cuda' else 'Processeur'
    return '\n'.join([
        f'Voxora {VERSION}',
        f'Windows : {windows_label()}',
        f'GPU : {gpu_label()}',
        f'Modèle : {config.get("model", "?")} · {device}',
        f'Langues : {" · ".join(languages)}',
        f'Dernière erreur : {last_error()}',
        f'Journal : {log_path()}',
    ])


def _windows_copy(text):
    from ctypes import wintypes
    user32 = ctypes.windll.user32
    kernel32 = ctypes.windll.kernel32
    user32.OpenClipboard.argtypes = [wintypes.HWND]
    user32.OpenClipboard.restype = wintypes.BOOL
    user32.EmptyClipboard.restype = wintypes.BOOL
    user32.SetClipboardData.argtypes = [wintypes.UINT, wintypes.HANDLE]
    user32.SetClipboardData.restype = wintypes.HANDLE
    user32.CloseClipboard.restype = wintypes.BOOL
    kernel32.GlobalAlloc.argtypes = [wintypes.UINT, ctypes.c_size_t]
    kernel32.GlobalAlloc.restype = wintypes.HANDLE
    kernel32.GlobalLock.argtypes = [wintypes.HANDLE]
    kernel32.GlobalLock.restype = wintypes.LPVOID
    kernel32.GlobalUnlock.argtypes = [wintypes.HANDLE]
    kernel32.GlobalUnlock.restype = wintypes.BOOL
    kernel32.GlobalFree.argtypes = [wintypes.HANDLE]
    kernel32.GlobalFree.restype = wintypes.HANDLE

    for _ in range(5):
        if user32.OpenClipboard(None):
            break
        time.sleep(.05)
    else:
        raise OSError('Presse-papiers indisponible.')
    handle = None
    try:
        if not user32.EmptyClipboard():
            raise OSError('Presse-papiers indisponible.')
        data = text.replace('\r\n', '\n').replace('\n', '\r\n') + '\0'
        size = len(data) * ctypes.sizeof(ctypes.c_wchar)
        handle = kernel32.GlobalAlloc(0x0002, size)
        if not handle:
            raise MemoryError('Mémoire insuffisante pour le presse-papiers.')
        pointer = kernel32.GlobalLock(handle)
        if not pointer:
            raise MemoryError('Mémoire insuffisante pour le presse-papiers.')
        try:
            ctypes.memmove(pointer, ctypes.create_unicode_buffer(data), size)
        finally:
            kernel32.GlobalUnlock(handle)
        if not user32.SetClipboardData(13, handle):
            raise OSError('Presse-papiers indisponible.')
        # Windows now owns the memory block.
        handle = None
    finally:
        if handle:
            kernel32.GlobalFree(handle)
        user32.CloseClipboard()


def copy_text(text):
    if sys.platform != 'win32':
        raise OSError('Presse-papiers Windows indisponible.')
    _windows_copy(text)
