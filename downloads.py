"""Resumable downloads, identity checks and validated archive installation."""
import hashlib,json,os,re,time,zipfile,shutil,tempfile
from pathlib import Path
import requests

class DownloadCancelled(Exception):pass

def sha256(path):
    h=hashlib.sha256()
    with Path(path).open('rb') as f:
        for data in iter(lambda:f.read(1024*1024),b''):h.update(data)
    return h.hexdigest()

def download(url,destination,progress=lambda done,total:None,cancel=None,expected_sha256=None,attempts=4):
    destination=Path(destination);destination.parent.mkdir(parents=True,exist_ok=True)
    part=destination.with_name(destination.name+'.part');meta=part.with_name(part.name+'.json')
    if destination.exists():
        if expected_sha256 and sha256(destination)==expected_sha256:return destination
        if not expected_sha256:return destination
        destination.unlink()
    try:identity=json.loads(meta.read_text('utf-8'))
    except (OSError,ValueError):identity={}
    if identity.get('url')!=url:
        part.unlink(missing_ok=True);identity={'url':url};meta.write_text(json.dumps(identity),'utf-8')
    last_error=None
    for attempt in range(attempts):
        if cancel and cancel.is_set():raise DownloadCancelled()
        offset=part.stat().st_size if part.exists() else 0
        headers={'Accept-Encoding':'identity'}
        if offset:
            headers['Range']=f'bytes={offset}-'
            if identity.get('etag'):headers['If-Range']=identity['etag']
        try:
            with requests.get(url,headers=headers,stream=True,timeout=(20,30)) as response:
                if response.status_code==416:
                    # The partial may already be complete, but only a trusted hash can prove it.
                    if expected_sha256 and part.exists() and sha256(part)==expected_sha256:
                        part.replace(destination);meta.unlink(missing_ok=True);return destination
                    part.unlink(missing_ok=True);continue
                response.raise_for_status()
                if response.status_code==206:
                    match=re.fullmatch(r'bytes (\d+)-(\d+)/(\d+)',response.headers.get('Content-Range',''))
                    if not match or int(match[1])!=offset:raise ValueError('Invalid download range')
                    total=int(match[3])
                    etag=response.headers.get('ETag')
                    if identity.get('etag') and etag and identity['etag']!=etag:
                        part.unlink(missing_ok=True);identity.pop('etag',None);continue
                else:
                    offset=0;total=int(response.headers.get('Content-Length',0))
                identity={'url':url,'etag':response.headers.get('ETag')}
                meta.write_text(json.dumps(identity),'utf-8')
                done=offset;progress(done,total)
                with part.open('ab' if offset else 'wb') as output:
                    for block in response.iter_content(256*1024):
                        if cancel and cancel.is_set():raise DownloadCancelled()
                        if block:output.write(block);done+=len(block);progress(done,total)
                if total and done!=total:raise IOError('Incomplete download')
                if expected_sha256 and sha256(part)!=expected_sha256:
                    part.unlink(missing_ok=True);raise ValueError('Download checksum mismatch')
                part.replace(destination);meta.unlink(missing_ok=True);return destination
        except DownloadCancelled:raise
        except (requests.RequestException,IOError,ValueError) as error:
            last_error=error
            if cancel and cancel.wait(min(attempt+1,3)):raise DownloadCancelled()
            if not cancel:time.sleep(min(attempt+1,3))
    raise IOError('Download interrupted; retry to resume. '+str(last_error))

def validate_zip(path):
    with zipfile.ZipFile(path) as archive:
        for info in archive.infolist():
            name=info.filename.replace('\\','/')
            if name.startswith('/') or ':' in name or '..' in Path(name).parts or (info.external_attr>>16)&0o170000==0o120000:
                raise ValueError('Unsafe archive path')
        if archive.testzip() is not None:raise ValueError('Corrupt archive')

def install_argos(path,root):
    """Validate/extract fully before atomically installing a new package directory."""
    validate_zip(path);root=Path(root);root.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='.install-',dir=root) as temporary:
        stage=Path(temporary)
        with zipfile.ZipFile(path) as z:z.extractall(stage)
        packages=[p.parent for p in stage.glob('*/metadata.json')]
        if not packages:raise ValueError('Invalid translation model')
        for package in packages:
            metadata=json.loads((package/'metadata.json').read_text('utf-8'))
            if not metadata.get('from_code') or not metadata.get('to_code'):raise ValueError('Invalid translation model metadata')
            target=root/package.name
            if target.exists():raise ValueError('Translation model already exists; preserve the installed package')
        for package in packages:package.replace(root/package.name)
