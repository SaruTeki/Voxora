"""Downloadable Piper voices, stored in the Voxora data folder.

The catalogue is bundled in assets/piper_voices.json. Voice files are fetched
from Hugging Face when the user asks for them, then played fully offline.
"""
from __future__ import annotations

import hashlib
import io
import json
import pathlib
import shutil
import sys
import wave

import runtime

_BASE_URL = 'https://huggingface.co/rhasspy/piper-voices/resolve/main/'
_PREFERRED = {'medium': 0, 'high': 1, 'low': 2, 'x_low': 3}
_CATALOG = None
_VENDOR_READY = False


def _ensure_vendor():
    global _VENDOR_READY
    if _VENDOR_READY:
        return
    vendor = runtime.APP_ROOT / 'vendor'
    if vendor.is_dir() and str(vendor) not in sys.path:
        sys.path.insert(0, str(vendor))
    _VENDOR_READY = True


def load_catalog():
    global _CATALOG
    if _CATALOG is None:
        try:
            data = json.loads((runtime.APP_ROOT / 'assets' / 'piper_voices.json').read_text('utf-8'))
        except (OSError, ValueError):
            data = {}
        _CATALOG = data if isinstance(data, dict) else {}
    return _CATALOG


def voices():
    items = load_catalog().get('voices', [])
    return [dict(item) for item in items if isinstance(item, dict) and item.get('id')]


def base_url():
    return str(load_catalog().get('base_url') or _BASE_URL)


def by_id(voice_id):
    voice_id = str(voice_id or '')
    for entry in load_catalog().get('voices', []):
        if isinstance(entry, dict) and entry.get('id') == voice_id:
            return entry
    return None


def _require(voice_id):
    entry = by_id(voice_id)
    if entry is None:
        raise ValueError('Voix inconnue.')
    return entry


def storage_root():
    return runtime.ROOT / 'voices' / 'piper'


def voice_dir(entry):
    entry = _require(entry if isinstance(entry, str) else entry.get('id'))
    folder = storage_root() / entry['id']
    root = storage_root().resolve()
    resolved = folder.resolve()
    if root != resolved and root not in resolved.parents:
        raise ValueError('Dossier de voix invalide.')
    return folder


def _file_path(entry, file_info):
    name = pathlib.Path(str(file_info.get('name') or '')).name
    if not name or name != file_info.get('name'):
        raise ValueError('Nom de fichier de voix invalide.')
    return voice_dir(entry) / name


def _md5(path):
    digest = hashlib.md5()
    with pathlib.Path(path).open('rb') as handle:
        for block in iter(lambda: handle.read(1024 * 1024), b''):
            digest.update(block)
    return digest.hexdigest()


def is_installed(entry):
    entry = _require(entry if isinstance(entry, str) else entry.get('id'))
    files = entry.get('files') or []
    if not files:
        return False
    folder = voice_dir(entry)
    for file_info in files:
        path = _file_path(entry, file_info)
        try:
            if not path.is_file() or path.stat().st_size != int(file_info.get('size') or 0):
                return False
        except OSError:
            return False
    return True


def installed_ids():
    root = storage_root()
    try:
        folders = {item.name for item in root.iterdir() if item.is_dir()}
    except OSError:
        return []
    if not folders:
        return []
    return [entry['id'] for entry in load_catalog().get('voices', [])
            if isinstance(entry, dict) and entry.get('id') in folders and is_installed(entry)]


def installed_entries():
    wanted = set(installed_ids())
    return [entry for entry in load_catalog().get('voices', [])
            if isinstance(entry, dict) and entry.get('id') in wanted]


def _voice_label(entry):
    name = str(entry.get('name') or entry.get('id') or '').replace('_', ' ').strip()
    if name:
        name = name[0].upper() + name[1:]
    language = str(entry.get('language_name') or entry.get('language') or '').strip()
    region = str(entry.get('region') or '').strip()
    place = f'{language} ({region})' if language and region else language
    quality = str(entry.get('quality') or '').replace('x_low', 'x-low')
    return ' · '.join(part for part in (name, place, quality) if part)


def installed_choices():
    choices = []
    for entry in installed_entries():
        choices.append(dict(
            name='piper:' + entry['id'],
            label=_voice_label(entry),
            culture=str(entry.get('locale') or '').replace('_', '-'),
            engine='piper',
            kind='piper',
            language=entry.get('language', ''),
            quality=entry.get('quality', ''),
        ))
    return choices


def preferred_for_language(language):
    """Pick an installed Piper voice for automatic mode, best quality first."""
    language = str(language or '').lower().split('-')[0]
    if not language or language == 'auto':
        return ''
    candidates = [entry for entry in installed_entries() if entry.get('language') == language]
    if not candidates:
        return ''
    candidates.sort(key=lambda entry: (_PREFERRED.get(entry.get('quality'), 9), str(entry.get('name') or '')))
    return candidates[0]['id']


def catalog_state():
    installed = set(installed_ids())
    items = []
    for entry in load_catalog().get('voices', []):
        if not isinstance(entry, dict) or not entry.get('id'):
            continue
        items.append(dict(
            id=entry['id'],
            name=entry.get('name') or entry['id'],
            label=_voice_label(entry),
            language=entry.get('language') or '',
            locale=entry.get('locale') or '',
            region=entry.get('region') or '',
            language_name=entry.get('language_name') or '',
            quality=entry.get('quality') or '',
            speakers=int(entry.get('speakers') or 1),
            size=sum(int(item.get('size') or 0) for item in entry.get('files') or []),
            installed=entry['id'] in installed,
        ))
    return items


def download_voice(voice_id, progress=None, cancel=None):
    """Download and verify one voice. A cancelled download keeps its .part files."""
    entry = _require(voice_id)
    if is_installed(entry):
        return entry
    from downloads import download
    folder = voice_dir(entry)
    folder.mkdir(parents=True, exist_ok=True)
    files = entry.get('files') or []
    if not files:
        raise ValueError('Voix sans fichier à télécharger.')
    total = sum(int(item.get('size') or 0) for item in files)
    base = 0
    for file_info in files:
        target = _file_path(entry, file_info)
        expected = str(file_info.get('md5') or '').lower()
        size = int(file_info.get('size') or 0)
        if target.is_file() and target.stat().st_size == size and (not expected or _md5(target) == expected):
            base += size
            if progress:
                progress(base, total)
            continue
        if target.exists():
            target.unlink()
        url = base_url() + str(file_info.get('path') or '')

        def transfer(done, file_total, start=base):
            if not progress:
                return
            span = int(file_total or size)
            value = min(span, max(0, int(done)))
            progress(min(total, start + value), total)

        download(url, target, progress=transfer, cancel=cancel, attempts=4)
        if expected and _md5(target) != expected:
            target.unlink(missing_ok=True)
            raise ValueError('Téléchargement de la voix altéré. Recommencez.')
        base += size
        if progress:
            progress(min(total, base), total)
    if not is_installed(entry):
        raise IOError('Fichiers de voix incomplets.')
    return entry


def remove_voice(voice_id):
    entry = _require(voice_id)
    folder = voice_dir(entry)
    if folder.exists():
        shutil.rmtree(folder)
    return True


def load_voice(voice_id):
    entry = _require(voice_id)
    if not is_installed(entry):
        raise RuntimeError('La voix téléchargée est introuvable.')
    _ensure_vendor()
    from piper_tts import PiperVoice
    model = next((item for item in entry['files'] if str(item.get('name')).endswith('.onnx')), None)
    if model is None:
        raise RuntimeError('Modèle de voix introuvable.')
    return PiperVoice.load(str(_file_path(entry, model)))


def synthesis_config(rate=0, volume=100):
    _ensure_vendor()
    from piper_tts import SynthesisConfig
    try:
        rate = max(-4, min(4, int(round(float(rate)))))
    except (TypeError, ValueError):
        rate = 0
    try:
        volume = max(0, min(100, int(round(float(volume)))))
    except (TypeError, ValueError):
        volume = 100
    # Piper length_scale < 1 is faster. Keep the same -4..+4 range as Windows voices.
    length_scale = 2.0 ** (-rate / 4.0)
    return SynthesisConfig(length_scale=length_scale, volume=volume / 100.0,
                           normalize_audio=True, sentence_silence=0.05)


def synthesize_wav(voice, text, rate=0, volume=100):
    text = ' '.join(str(text or '').split())
    if not text:
        raise ValueError('Texte vide.')
    buffer = io.BytesIO()
    writer = wave.open(buffer, 'wb')
    try:
        voice.synthesize_wav(text, writer, syn_config=synthesis_config(rate, volume))
    finally:
        writer.close()
    data = buffer.getvalue()
    if len(data) <= 44:
        raise RuntimeError('La voix n’a pas produit de son.')
    return data
