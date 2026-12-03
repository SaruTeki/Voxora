import os, pathlib, sys, threading
ROOT = pathlib.Path(__file__).resolve().parent
os.environ['XDG_DATA_HOME'] = str(ROOT / 'models' / 'data')
os.environ['XDG_CONFIG_HOME'] = str(ROOT / 'models' / 'config')
os.environ['XDG_CACHE_HOME'] = str(ROOT / 'models' / 'cache')
os.environ['ARGOS_PACKAGES_DIR'] = str(ROOT / 'models' / 'argos')
os.environ['ARGOS_CHUNK_TYPE'] = 'MINISBD'
os.environ['ARGOS_BEAM_SIZE'] = '1'
os.environ['ARGOS_INTRA_THREADS'] = '4'
os.environ['HF_HUB_DISABLE_TELEMETRY'] = '1'
os.environ['HF_HUB_DISABLE_SYMLINKS_WARNING'] = '1'
os.environ['HF_HOME'] = str(ROOT / 'models' / 'huggingface')
DLL_HANDLES = []
TRANSLATION_LOCK = threading.RLock()
WARMED_PAIRS = set()
MODEL_LOCK = threading.RLock()
for p in (ROOT / 'python' / 'Lib' / 'site-packages' / 'nvidia').glob('*/bin'):
    os.environ['PATH'] = str(p) + os.pathsep + os.environ['PATH']
    DLL_HANDLES.append(os.add_dll_directory(str(p)))

def whisper_model(size='small', device='cuda', offline=True):
    from faster_whisper import WhisperModel
    return WhisperModel(size, device=device, compute_type='float16' if device == 'cuda' else 'int8',
                        download_root=str(ROOT / 'models' / 'whisper'), local_files_only=offline)

def install_languages(source, target, progress=print):
    import argostranslate.package as package
    installed = {(p.from_code, p.to_code) for p in package.get_installed_packages()}
    if source == target:
        return
    package.update_package_index()
    available = package.get_available_packages()
    pairs = [(source, target)] if any(p.from_code == source and p.to_code == target for p in available) else [(source, 'en'), ('en', target)]
    for a, b in pairs:
        if a == b or (a,b) in installed:
            continue
        if (a,b) == ('es','en'):
            # Argos es_en 1.9 produces repetitive output (upstream issue #504).
            import requests
            path = ROOT / 'models' / 'translate-es_en-1_0.argosmodel'
            progress('Téléchargement du modèle espagnol compatible…')
            response = requests.get('https://argos-net.com/v1/translate-es_en-1_0.argosmodel', timeout=180)
            response.raise_for_status()
            path.write_bytes(response.content)
            package.install_from_path(path)
            continue
        p = next((p for p in available if p.from_code == a and p.to_code == b), None)
        if p is None:
            raise RuntimeError(f'Aucun modèle de traduction disponible : {a} → {b}')
        progress(f'Téléchargement du modèle {a} → {b}…')
        package.install_from_path(p.download())

def _translate(text, source, target):
    if source == target:
        return text
    import argostranslate.translate as t
    languages = {l.code: l for l in t.get_installed_languages()}
    if source not in languages or target not in languages:
        raise RuntimeError(f'Modèle {source} → {target} absent. Utilisez Préparer les modèles.')
    tr = languages[source].get_translation(languages[target])
    if tr is None:
        raise RuntimeError(f'Modèle {source} → {target} absent.')
    return tr.translate(text)

def translate(text,source,target):
    with TRANSLATION_LOCK:
        return _translate(text,source,target)

def supported_sources(target):
    with TRANSLATION_LOCK:
        import argostranslate.translate as translation
        languages={l.code:l for l in translation.get_installed_languages()}
        if target not in languages:return {target}
        return {code for code,language in languages.items() if code==target or language.get_translation(languages[target]) is not None}

def warm_translations(source,target):
    """Pay import/model loading costs before opening the audio stream."""
    with TRANSLATION_LOCK:
        import argostranslate.translate as translation
        languages={l.code:l for l in translation.get_installed_languages()}
        sources=[source] if source!='auto' else list(languages)
        for code in sources:
            if code==target or (code,target) in WARMED_PAIRS:continue
            if code not in languages or target not in languages:
                if source!='auto':raise RuntimeError(f'Modèle {code} → {target} absent. Utilisez Préparer les modèles.')
                continue
            if languages[code].get_translation(languages[target]) is None:continue
            translate({'de':'Hallo.','en':'Hello.','fr':'Bonjour.','es':'Hola.'}.get(code,'Hello.'),code,target)
            WARMED_PAIRS.add((code,target))
