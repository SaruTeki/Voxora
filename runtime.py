import os, pathlib, sys, threading
APP_ROOT = pathlib.Path(__file__).resolve().parent
ROOT = pathlib.Path(os.environ.get('VOXORA_DATA_DIR',str(APP_ROOT)))
ROOT.mkdir(parents=True,exist_ok=True)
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
for p in (APP_ROOT / 'python' / 'Lib' / 'site-packages' / 'nvidia').glob('*/bin'):
    os.environ['PATH'] = str(p) + os.pathsep + os.environ['PATH']
    DLL_HANDLES.append(os.add_dll_directory(str(p)))

def whisper_model(size='small', device='cuda', offline=True):
    from faster_whisper import WhisperModel
    return WhisperModel(size, device=device, compute_type='float16' if device == 'cuda' else 'int8',
                        download_root=str(ROOT / 'models' / 'whisper'), local_files_only=offline)

def install_languages(source, target, progress=print, cancel=None, transfer=None):
    from downloads import download,install_argos,validate_zip
    from model_manager import installed_pairs,translation_route
    installed=installed_pairs()
    if translation_route(source,target,installed) is not None:return
    import argostranslate.package as package
    package.update_package_index()
    available=package.get_available_packages()
    options={(p.from_code,p.to_code):p for p in available}
    route=translation_route(source,target,installed|set(options))
    if route is None:raise RuntimeError(f'Aucun modèle de traduction disponible : {source} → {target}')
    for a,b in route:
        if (a,b) in installed:continue
        item=options[(a,b)]
        url='https://argos-net.com/v1/translate-es_en-1_0.argosmodel' if (a,b)==('es','en') else item.links[0]
        progress(f'Téléchargement du modèle {a} → {b}…')
        import hashlib
        path=ROOT/'models'/'downloads'/(hashlib.sha256(url.encode()).hexdigest()[:16]+'.argosmodel')
        downloaded=download(url,path,progress=transfer or (lambda done,total:None),cancel=cancel)
        try:install_argos(downloaded,ROOT/'models'/'argos')
        except Exception:
            downloaded.unlink(missing_ok=True);raise
        downloaded.unlink(missing_ok=True)
        installed.add((a,b))
    import argostranslate.translate as translator
    translator.get_installed_languages.cache_clear();WARMED_PAIRS.clear()

def _translation_chain(languages, source, target):
    if source == target:
        return []
    from model_manager import translation_route
    edges = {(code, tr.to_lang.code) for code, language in languages.items() for tr in language.translations_from}
    route = translation_route(source, target, edges)
    if route is None:
        return None
    chain = []
    for a, b in route:
        tr = languages[a].get_translation(languages[b])
        if tr is None:
            return None
        chain.append(tr)
    return chain

def _translate(text, source, target):
    if source == target:
        return text
    configure_sbd()
    import argostranslate.translate as t
    languages = {l.code: l for l in t.get_installed_languages()}
    if source not in languages or target not in languages:
        raise RuntimeError(f'Modèle {source} → {target} absent. Utilisez Préparer les modèles.')
    chain = _translation_chain(languages, source, target)
    if chain is None:
        raise RuntimeError(f'Modèle {source} → {target} absent.')
    result = text
    for tr in chain:
        result = tr.translate(result)
    return result

def translate(text,source,target):
    with TRANSLATION_LOCK:
        return _translate(text,source,target)

def supported_sources(target):
    with TRANSLATION_LOCK:
        configure_sbd()
        import argostranslate.translate as translation
        languages={l.code:l for l in translation.get_installed_languages()}
        if target not in languages:return {target}
        return {code for code in languages if _translation_chain(languages,code,target) is not None}

def configure_sbd():
    import argostranslate.sbd,minisbd.models
    minisbd.models.cache_dir=str(ROOT/'models'/'data'/'argos-translate'/'minisbd')

def warm_translations(source,target):
    """Pay import/model loading costs before opening the audio stream."""
    with TRANSLATION_LOCK:
        configure_sbd()
        import argostranslate.translate as translation
        languages={l.code:l for l in translation.get_installed_languages()}
        sources=[source] if source!='auto' else list(languages)
        for code in sources:
            if code==target or (code,target) in WARMED_PAIRS:continue
            if code not in languages or target not in languages or _translation_chain(languages,code,target) is None:
                if source!='auto':raise RuntimeError(f'Modèle {code} → {target} absent. Utilisez Préparer les modèles.')
                continue
            _translate({'de':'Hallo.','en':'Hello.','fr':'Bonjour.','es':'Hola.'}.get(code,'Hello.'),code,target)
            WARMED_PAIRS.add((code,target))
