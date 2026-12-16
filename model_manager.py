"""Offline readiness checks and selective model preparation."""
import json,threading
from collections import deque
import runtime

# Packages used by the download and inference path. A packaged install has them all.
REQUIRED_MODULES=('huggingface_hub','faster_whisper','argostranslate','minisbd','onnxruntime')

def missing_modules():
    import importlib.util
    missing=[]
    for name in REQUIRED_MODULES:
        try:
            if importlib.util.find_spec(name) is None:missing.append(name)
        except (ImportError,ValueError):missing.append(name)
    return missing

def installed_pairs():
    pairs=set()
    for path in (runtime.ROOT/'models'/'argos').glob('*/metadata.json'):
        try:
            data=json.loads(path.read_text('utf-8'));pairs.add((data['from_code'],data['to_code']))
        except (OSError,ValueError,KeyError):continue
    return pairs

def translation_route(source,target,edges):
    if source==target:return []
    pending=deque([(source,[])]);seen={source}
    while pending:
        node,route=pending.popleft()
        for a,b in sorted(edges):
            if a!=node or b in seen:continue
            candidate=route+[(a,b)]
            if b==target:return candidate
            seen.add(b);pending.append((b,candidate))
    return None

def whisper_path(size):
    try:
        from faster_whisper.utils import download_model
        from pathlib import Path
        path=Path(download_model(size,cache_dir=str(runtime.ROOT/'models'/'whisper'),local_files_only=True))
        if all((path/name).is_file() for name in ('model.bin','config.json','tokenizer.json')):return path
    except Exception:pass
    return None

def sbd_assets(edges):
    import minisbd.models as models
    result={}
    for path in (runtime.ROOT/'models'/'argos').glob('*/metadata.json'):
        try:data=json.loads(path.read_text('utf-8'))
        except (OSError,ValueError):continue
        if (data.get('from_code'),data.get('to_code')) not in edges:continue
        if list((path.parent/'minisbd').glob('*.onnx')):continue
        code={'zh':'zh-hans','zt':'zh-hant','pb':'pt','no':'nb','tl':'en'}.get(data['from_code'],data['from_code'])
        if code not in models.MODELS:code='en'
        result[code]=runtime.ROOT/'models'/'data'/'argos-translate'/'minisbd'/models.MODELS[code]
    return result

def readiness(config):
    from app import LANGS
    pairs=installed_pairs();voice=whisper_path(config['model']);channels={}
    for channel,prefix in [('discord',''),('microphone','mic_')]:
        source=LANGS[config[prefix+'source']];target=LANGS[config[prefix+'target']]
        sources=['fr','en','de','es'] if source=='auto' else [source]
        missing=[s+' → '+target for s in sources if translation_route(s,target,pairs) is None]
        edges=set()
        for source in sources:edges.update(translation_route(source,target,pairs) or [])
        try:assets=sbd_assets(edges)
        except Exception:assets={};missing.append('MiniSBD')
        missing += ['MiniSBD '+code for code,path in assets.items() if not path.is_file()]
        channels[channel]={'ready':bool(voice) and not missing,'missing':missing,'voice':bool(voice)}
    return channels

def hardware():
    import os
    try:
        import ctranslate2
        gpu=ctranslate2.get_cuda_device_count()>0
    except Exception:gpu=False
    return {'gpu':gpu,'threads':os.cpu_count() or 2,'device':'cuda' if gpu else 'cpu','model':'small' if gpu else 'base'}

def prepare(config,progress,transfer,cancel,selection=None):
    from app import LANGS
    from huggingface_hub import snapshot_download
    from faster_whisper.utils import _MODELS
    from tqdm import tqdm
    from downloads import DownloadCancelled
    voices=selection['voices'] if selection is not None else [config['model']]
    for size in voices:
        if cancel.is_set():raise DownloadCancelled()
        if whisper_path(size) is not None:continue
        progress('Téléchargement du modèle vocal…')
        class Progress(tqdm):
            def __init__(self,*args,**kwargs):kwargs['disable']=False;kwargs['file']=__import__('io').StringIO();super().__init__(*args,**kwargs)
            def update(self,n=1):
                if cancel.is_set():raise DownloadCancelled()
                result=super().update(n)
                if self.unit=='B':transfer(self.n,self.total or 0)
                return result
        snapshot_download(_MODELS[size],cache_dir=str(runtime.ROOT/'models'/'whisper'),token=False,
                          allow_patterns=['config.json','preprocessor_config.json','model.bin','tokenizer.json','vocabulary.*'],tqdm_class=Progress,max_workers=1)
    if cancel.is_set():raise DownloadCancelled()
    requested=set()
    if selection is not None:
        for code in selection['languages']:
            if code!='en':requested.update([(code,'en'),('en',code)])
    else:
        for prefix in ('','mic_'):
            source=LANGS[config[prefix+'source']];target=LANGS[config[prefix+'target']]
            for code in (['fr','en','de','es'] if source=='auto' else [source]):requested.add((code,target))
    for source,target in sorted(requested):
        if cancel.is_set():raise DownloadCancelled()
        runtime.install_languages(source,target,progress,cancel,transfer)
    import minisbd.models as sbd
    from downloads import download
    edges=set()
    for source,target in requested:edges.update(translation_route(source,target,installed_pairs()) or [])
    for code,path in sbd_assets(edges).items():
        if cancel.is_set():raise DownloadCancelled()
        if not path.is_file():
            progress('Téléchargement du modèle auxiliaire…')
            download(sbd.REPO_URL+sbd.MODELS[code],path,progress=transfer,cancel=cancel)
            try:
                import onnxruntime
                onnxruntime.InferenceSession(str(path),providers=['CPUExecutionProvider'])
            except Exception:path.unlink(missing_ok=True);raise
    return readiness(config)


def validate_selection(voices,languages):
    from app import LANGS
    allowed_voices={'tiny','base','small','medium','large-v3','turbo'}
    allowed_languages=set(LANGS.values())-{'auto'}
    if not isinstance(voices,list) or not isinstance(languages,list):raise ValueError('Sélection de modèles invalide.')
    if not all(isinstance(v,str) and v in allowed_voices for v in voices):raise ValueError('Sélection de modèles invalide.')
    if not all(isinstance(v,str) and v in allowed_languages for v in languages):raise ValueError('Sélection de modèles invalide.')
    if not voices and not languages:raise ValueError('Cochez au moins un modèle ou une langue.')
    return dict(voices=list(dict.fromkeys(voices)),languages=list(dict.fromkeys(languages)))

def catalog():
    from app import LANGS
    voices=[dict(id=size,installed=whisper_path(size) is not None) for size in ('tiny','base','small','medium','large-v3','turbo')]
    pairs=installed_pairs();languages=[]
    for label,code in LANGS.items():
        if code=='auto':continue
        if code=='en':
            # English is the pivot language: it is included automatically when another language needs it.
            languages.append(dict(code=code,label=label,installed=True,included=True,partial=False))
            continue
        a=translation_route(code,'en',pairs);b=translation_route('en',code,pairs)
        edges=set((a or [])+(b or []))
        try:assets=sbd_assets(edges)
        except Exception:assets={}
        installed=a is not None and b is not None and bool(assets) and all(path.is_file() for path in assets.values())
        languages.append(dict(code=code,label=label,installed=installed,partial=not installed and (bool(a) or bool(b))))
    import base64
    flags={path.stem:'data:image/svg+xml;base64,'+base64.b64encode(path.read_bytes()).decode('ascii') for path in (runtime.APP_ROOT/'assets'/'flags').glob('*.svg')}
    return dict(voices=voices,languages=languages,flags=flags)
