"""Local WebView2 interface; audio and translation remain Python/offline."""
import json,pathlib,queue,threading,time,ctypes,re,os
import pyaudiowpatch as pa
import runtime,journal,updater,speech,voice_manager
from app import App,DEFAULT,LANGS
from styles import STYLE_KEYS,channel_key,migrate_styles,validate_styles
from i18n import TRANSLATIONS,INTERFACES,translate_ui
from exports import write_channel,write_separate,write_merged

BASE=dict(interface_language='Français',font_family='Segoe UI',bold=True,background='#151821',original_color='#b4b9c9',original_size=17,align='center',borderless=False,display_duration=15,lines=4,padding=16,show_header=True,show_status=True,show_tags=True,show_latency=True,click_through=True,game_layout=False,game_overlay_auto=True,mic_source='Français',mic_target='Anglais',mic_device_name='',mic_geometry='1000x190+430+550',mic_threshold=0.004,setup_completed=False,setup_dismissed=False,tts_enabled=True,tts_voice='',tts_rate=0,tts_volume=100)

def normalize_tts(config):
    config['tts_enabled']=bool(config.get('tts_enabled',True))
    config['tts_voice']=str(config.get('tts_voice') or '')
    try:config['tts_rate']=max(-4,min(4,int(round(float(config.get('tts_rate',0))))))
    except (TypeError,ValueError):config['tts_rate']=0
    try:config['tts_volume']=max(0,min(100,int(round(float(config.get('tts_volume',100))))))
    except (TypeError,ValueError):config['tts_volume']=100
    return config


def migrate_thresholds(config,saved):
    """Move the legacy shared threshold to the microphone and restore a sensitive Discord default."""
    if 'mic_threshold' not in saved:
        try:legacy=float(saved.get('threshold',config.get('mic_threshold',DEFAULT['threshold'])))
        except (TypeError,ValueError):legacy=float(DEFAULT['threshold'])
        legacy=max(.0001,min(.1,legacy))
        config['mic_threshold']=legacy
        # The old global value often came from microphone noise and hid quiet Discord voices.
        config['threshold']=min(legacy,float(DEFAULT['threshold']))
    for key in ('threshold','mic_threshold'):
        try:config[key]=max(.0001,min(.1,float(config.get(key,DEFAULT['threshold']))))
        except (TypeError,ValueError):config[key]=float(DEFAULT['threshold'])
    return config

def parse_geometry(geometry):
    match=re.fullmatch(r'(\d+)x(\d+)\+(-?\d+)\+(-?\d+)',str(geometry or ''))
    return tuple(map(int,match.groups())) if match else None

def valid_geometry(geometry):
    parsed=parse_geometry(geometry)
    if not parsed:return False
    width,height,x,y=parsed
    if width<300 or height<150 or x<=-10000 or y<=-10000:return False
    try:
        user32=ctypes.windll.user32
        vx=user32.GetSystemMetrics(76);vy=user32.GetSystemMetrics(77);vw=user32.GetSystemMetrics(78);vh=user32.GetSystemMetrics(79)
        if vw>0 and vh>0:
            overlap_w=min(x+width,vx+vw)-max(x,vx);overlap_h=min(y+height,vy+vh)-max(y,vy)
            if overlap_w<80 or overlap_h<50:return False
    except Exception:pass
    return True

def work_area():
    from ctypes import wintypes
    rect=wintypes.RECT()
    try:
        if ctypes.windll.user32.SystemParametersInfoW(0x0030,0,ctypes.byref(rect),0) and rect.right>rect.left and rect.bottom>rect.top:return rect.left,rect.top,rect.right,rect.bottom
    except Exception:pass
    return 0,0,ctypes.windll.user32.GetSystemMetrics(0),ctypes.windll.user32.GetSystemMetrics(1)

def side_geometry(channel,work=None):
    left,top,right,bottom=work or work_area()
    screen_width=right-left;screen_height=bottom-top
    margin=max(12,min(32,int(screen_width*.015)))
    width=min(560,max(360,int(screen_width*.27)))
    width=min(width,max(280,(screen_width-3*margin)//2))
    height=min(660,max(260,int(screen_height*.55)))
    height=min(height,max(180,screen_height-2*margin))
    y=top+max(margin,int((screen_height-height)*.34))
    x=left+margin if channel=='discord' else right-margin-width
    return f'{width}x{height}+{x}+{y}'

class TaggedEvents:
    def __init__(self,parent,channel):self.parent=parent;self.channel=channel
    def put(self,event):self.parent.put((self.channel,event))

class Desktop:
    def __init__(self):
        self.lock=threading.RLock();self.model_lock=threading.RLock();self.overlay_lock=threading.RLock();self.events=queue.Queue();self.window=None;self.overlays={};self.overlay_modes={};self.overlay_edit_until=0;self.alerts=[];self.closed=threading.Event();self.busy=False;self.revision=0
        self.config={**DEFAULT,**BASE}
        saved_config={}
        try:saved_config=json.loads((runtime.ROOT/'settings.json').read_text('utf-8'));self.config.update(saved_config)
        except (OSError,ValueError):pass
        if 'setup_completed' in saved_config and 'setup_dismissed' not in saved_config:self.config['setup_dismissed']=True
        migrate_styles(self.config)
        migrate_thresholds(self.config,saved_config)
        if int(self.config.get('performance_version',0))<2:self.config.update(seconds=1.2,performance_version=2)
        self.config['seconds']=max(.6,min(4,float(self.config['seconds'])))
        self.config=validate_styles(self.config)
        normalize_tts(self.config)
        self.windows_voices=speech.list_voices()
        self.tts_voices=[]
        self._sync_tts_voices()
        self.speech=speech.Speaker()
        self._last_speech_error=None
        journal.add(f'Démarrage · Voxora {journal.VERSION} · {journal.windows_label()}')
        try:updater.register_uninstall_entry(runtime.APP_ROOT.resolve(),journal.VERSION)
        except Exception:pass
        self.audio={name:pa.PyAudio() for name in ('discord','microphone')};self.devices={}
        self.states={name:dict(status='Capture arrêtée.' if name=='discord' else 'Microphone arrêté.',level=0,last=None,last_at=0,history=[]) for name in self.audio}
        self.threads={name:None for name in self.audio};self.stops={name:threading.Event() for name in self.audio};self.engines={name:None for name in self.audio};self.thresholds={name:None for name in self.audio}
        self._loaded_model=None;self._loaded_model_key=None;self._maximized=False
        self.scan_devices()
        import model_manager
        self.recommendation=model_manager.hardware()
        if 'device' not in saved_config:self.config.update(device=self.recommendation['device'],model=self.recommendation['model'])
        self.test_states={c:dict(running=False,level=0,peak=0,noise=0,heard=False,phase='') for c in self.states}
        self.prepare_thread=None;self.download_cancel=threading.Event();self.preparation=dict(running=False,done=0,total=0,status='',error='')
        self.voice_thread=None;self.voice_cancel=threading.Event();self.voice_job=dict(running=False,cancelling=False,voice='',done=0,total=0,status='',error='',finished=False,installed=False,seq=0)
        self.update_lock=threading.RLock();self.update_cancel=threading.Event();self.update_info=None;self.restart_requested=False;self.update_thread=None;self.update_applying=False
        self.update_state=dict(running=False,phase='idle',status='',error='',error_code='',current=journal.VERSION,latest='',available=False,can_update=False,requires_full_setup=False,no_release=False,checked=False,notes='',release_url=updater.RELEASES_URL,done=0,total=0)
    def t(self,text):return translate_ui(str(text),INTERFACES.get(self.config['interface_language'],'fr'))
    def error_message(self,message):
        journal.error('Interface · '+str(message))
        text=self.t(message);known=text!=message or message in TRANSLATIONS
        return dict(title=self.t('Erreur'),text=text if known else self.t('Une erreur technique est survenue. Consultez les détails ci-dessous.'),details='' if known else message)
    def scan_devices(self):
        self.devices['discord']=list(self.audio['discord'].get_loopback_device_info_generator())
        audio=self.audio['microphone']
        try:api=audio.get_host_api_info_by_type(pa.paWASAPI)['index']
        except Exception:api=-1
        self.devices['microphone']=[d for i in range(audio.get_device_count()) if (d:=audio.get_device_info_by_index(i))['hostApi']==api and d['maxInputChannels']>0 and not d.get('isLoopbackDevice',False)]
        for channel,key in [('discord','device_name'),('microphone','mic_device_name')]:
            names=[d['name'] for d in self.devices[channel]]
            if self.config[key] not in names:
                try:
                    if channel=='discord':default=self.audio[channel].get_default_wasapi_loopback()['name']
                    else:default=audio.get_device_info_by_index(audio.get_host_api_info_by_type(pa.paWASAPI)['defaultInputDevice'])['name']
                except Exception:default=names[0] if names else ''
                self.config[key]=default
    def save(self):
        with self.lock:
            self.config=validate_styles(self.config)
            temporary=runtime.ROOT/'settings.tmp';temporary.write_text(json.dumps(self.config,ensure_ascii=False,indent=2),'utf-8');temporary.replace(runtime.ROOT/'settings.json')
    def active(self,channel):return bool(self.threads[channel] and self.threads[channel].is_alive())
    def model_pending(self):
        with self.lock:
            return bool(self._loaded_model_key is not None and any(self.active(c) for c in self.states) and tuple(self._loaded_model_key)!=(self.config.get('model'),self.config.get('device')))
    def load_model(self,size,device):
        with self.model_lock:
            if self._loaded_model_key and self._loaded_model_key!=(size,device) and any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez les deux écoutes avant de changer de modèle.')
            return App.load_model(self,size,device)
    def diagnostic(self):
        with self.lock:config=dict(self.config)
        try:return journal.diagnostic(config)
        except Exception as error:
            journal.error('Diagnostic · '+str(error))
            return f'Voxora {journal.VERSION}\nDiagnostic indisponible : {error}'
    def copy_diagnostic(self):
        text=self.diagnostic()
        try:
            journal.copy_text(text);journal.add('Diagnostic copié dans le presse-papiers')
            return dict(ok=True)
        except Exception as error:
            journal.error('Copie du diagnostic impossible · '+str(error))
            return dict(ok=False,text=text)
    def copy_text(self,text):
        text=str(text)[:4000]
        if not text.strip():return False
        journal.copy_text(text)
        journal.add('Ligne copiée dans le presse-papiers')
        return True
    def help_info(self):
        with self.lock:config=dict(self.config)
        import model_manager
        try:models=model_manager.readiness(config)
        except Exception:models={}
        last_error=journal.last_error()
        if last_error.startswith('Aucune erreur'):last_error=None
        return dict(version=journal.VERSION,windows=journal.windows_label(),gpu=journal.gpu_info(),
                    model=config.get('model','?'),device=config.get('device','cpu'),last_error=last_error,
                    log_path=str(journal.log_path()),log_size=journal.log_size(),log_entries=journal.recent(24),
                    diagnostic=self.diagnostic(),models=models,uninstall=self.uninstall_info())
    def save_diagnostic(self):
        import webview
        selected=self.window.create_file_dialog(webview.FileDialog.SAVE,save_filename=time.strftime('Voxora-diagnostic-%Y-%m-%d.txt'),file_types=('Text (*.txt)',))
        if not selected:return False
        pathlib.Path(selected[0]).write_text(self.diagnostic()+'\n','utf-8')
        journal.add(f'Rapport enregistré · {selected[0]}')
        return True
    def open_journal(self):
        if os.name!='nt':raise RuntimeError('Dossier du journal indisponible.')
        journal.add('Dossier du journal ouvert')
        os.startfile(runtime.ROOT)
        return str(journal.log_path())
    def clear_journal(self):return journal.clear()
    def update_snapshot(self):
        with self.update_lock:return dict(self.update_state)
    def update_check(self):
        with self.update_lock:
            if self.update_state.get('running'):return True
            self.update_state.update(running=True,phase='checking',status='Recherche d’une mise à jour…',error='',error_code='',done=0,total=0,checked=False,available=False,can_update=False,requires_full_setup=False,no_release=False)
        def task():
            try:result=updater.check_update()
            except Exception as error:
                journal.error('Recherche de mise à jour impossible · '+str(error))
                result=dict(ok=False,current=journal.VERSION,error_code='network',error=str(error))
            with self.update_lock:
                available=bool(result.get('available'));ok=bool(result.get('ok'))
                self.update_info=result
                self.update_state.update(running=False,checked=True,done=0,total=0,current=result.get('current') or journal.VERSION,latest=result.get('latest') or '',available=available,can_update=bool(result.get('can_update')),requires_full_setup=bool(result.get('requires_full_setup')),no_release=bool(result.get('no_release')),notes=result.get('notes') or '',release_url=result.get('release_url') or updater.RELEASES_URL,error='',error_code='',phase='idle',status='')
                if not ok:
                    self.update_state.update(phase='error',error_code=result.get('error_code') or 'network',error=result.get('error') or '')
                    journal.add('Recherche de mise à jour impossible · '+(result.get('error') or result.get('error_code') or 'erreur'))
                elif available:
                    self.update_state.update(phase='available')
                    journal.add('Mise à jour disponible · Voxora '+str(result.get('latest')))
                else:journal.add('Aucune mise à jour disponible · Voxora '+journal.VERSION)
        threading.Thread(target=task,daemon=True).start();return True
    def update_install(self):
        with self.update_lock:
            if self.update_state.get('running'):return True
            info=self.update_info
            if not info or not info.get('available') or not info.get('can_update'):raise RuntimeError('Recherche d’abord une mise à jour disponible.')
            if any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez les deux écoutes avant de mettre à jour Voxora.')
            if any(t['running'] for t in self.test_states.values()):raise RuntimeError('Un test audio est en cours. Attendez sa fin avant de mettre à jour Voxora.')
            if self.busy or (self.prepare_thread and self.prepare_thread.is_alive()):raise RuntimeError('Attendez la fin du téléchargement des modèles avant de mettre à jour Voxora.')
            if self.voice_job.get('running') and self.voice_thread and self.voice_thread.is_alive():raise RuntimeError('Attendez la fin du téléchargement de la voix avant de mettre à jour Voxora.')
            version=str(info.get('latest') or '')
            self.update_cancel.clear()
            self.update_applying=False
            self.update_state.update(running=True,phase='downloading',done=0,total=0,status='Téléchargement de la mise à jour…',error='',error_code='',available=True,can_update=True,checked=True)
        def progress(done,total):
            with self.update_lock:self.update_state.update(done=int(done),total=int(total))
        def task():
            from downloads import DownloadCancelled
            try:
                journal.add('Mise à jour · téléchargement Voxora '+version)
                target=runtime.ROOT/'updates'/f'Voxora-{version}-Update.zip'
                manifest,archive=updater.download_update(info,target,progress=progress,cancel=self.update_cancel)
                if self.update_cancel.is_set():raise DownloadCancelled()
                with self.update_lock:
                    if self.update_cancel.is_set():raise DownloadCancelled()
                    self.update_applying=True
                    self.update_state.update(phase='applying',status='Installation de la mise à jour…',done=0,total=0)
                journal.add('Mise à jour · installation Voxora '+version)
                try:updater.apply_update(archive,version)
                finally:
                    with self.update_lock:self.update_applying=False
                try:archive.unlink(missing_ok=True)
                except OSError:pass
                with self.update_lock:
                    self.update_state.update(running=False,phase='restart',done=100,total=100,status='Mise à jour installée. Redémarrage de Voxora…',current=version,latest=version,available=False,can_update=False,requires_full_setup=False,no_release=False,checked=True,error='',error_code='')
                journal.add('Mise à jour installée · Voxora '+version)
            except DownloadCancelled:
                with self.update_lock:self.update_state.update(running=False,phase='idle',done=0,total=0,status='Téléchargement de la mise à jour annulé.',error='',error_code='')
                journal.add('Téléchargement de la mise à jour annulé','AVERTISSEMENT')
            except Exception as error:
                journal.error('Mise à jour impossible · '+str(error))
                with self.update_lock:self.update_state.update(running=False,phase='error',status='',error=str(error),error_code='install',done=0,total=0)
        self.update_thread=threading.Thread(target=task,daemon=True);self.update_thread.start();return True
    def restart_after_update(self):
        with self.update_lock:
            if self.update_state.get('phase')!='restart':return False
            self.restart_requested=True
        journal.add('Redémarrage pour appliquer la mise à jour')
        self.shutdown()
        try:self.window.destroy()
        except Exception:pass
        return True
    def open_release_page(self):
        import webbrowser
        with self.update_lock:url=self.update_state.get('release_url') or updater.RELEASES_URL
        if not (url==updater.RELEASES_URL or url.startswith(updater.RELEASES_URL+'/')):url=updater.RELEASES_URL
        webbrowser.open(url)
        return True
    def uninstall_info(self):
        app_root=runtime.APP_ROOT.resolve();helper=app_root/'Uninstall.exe'
        installed=os.name=='nt' and helper.is_file() and (app_root/'INSTALLATION-INFO.txt').is_file()
        return dict(available=bool(installed),app_root=str(app_root),install_root=str(app_root.parent),data_dir=str(runtime.ROOT.resolve()))
    def uninstall_start(self,keep_data=True):
        if os.name!='nt':raise RuntimeError('La désinstallation est disponible sous Windows uniquement.')
        helper=runtime.APP_ROOT/'Uninstall.exe'
        if not self.uninstall_info()['available'] or not helper.is_file():raise RuntimeError('Désinstalleur introuvable. Téléchargez l’installateur complet.')
        with self.update_lock:
            if self.update_state.get('running'):raise RuntimeError('Attendez la fin de la mise à jour avant de désinstaller Voxora.')
        if self.busy or (self.prepare_thread and self.prepare_thread.is_alive()):raise RuntimeError('Attendez la fin du téléchargement des modèles avant de désinstaller Voxora.')
        if self.voice_job.get('running') and self.voice_thread and self.voice_thread.is_alive():raise RuntimeError('Attendez la fin du téléchargement de la voix avant de désinstaller Voxora.')
        import shutil,subprocess,tempfile,uuid
        keep=bool(keep_data);app_root=runtime.APP_ROOT.resolve();data_dir=runtime.ROOT.resolve()
        temporary=pathlib.Path(tempfile.gettempdir())/('Voxora-uninstall-'+uuid.uuid4().hex+'.exe')
        try:
            shutil.copy2(helper,temporary)
            language=INTERFACES.get(self.config.get('interface_language'),'fr')
            args=[str(temporary),'--app-root',str(app_root),'--install-root',str(app_root.parent),'--data-dir',str(data_dir),'--mode','keep' if keep else 'purge','--language',language,'--wait-pid',str(os.getpid())]
            self.save()
            journal.add('Désinstallation demandée · réglages et modèles '+('conservés' if keep else 'supprimés'))
            subprocess.Popen(args,cwd=str(pathlib.Path(tempfile.gettempdir())),close_fds=True,creationflags=getattr(subprocess,'DETACHED_PROCESS',0)|getattr(subprocess,'CREATE_NEW_PROCESS_GROUP',0))
        except Exception:
            try:temporary.unlink()
            except OSError:pass
            raise
        self.shutdown()
        try:self.window.destroy()
        except Exception:pass
        return True
    def _sync_tts_voices(self):
        windows=[dict(v,label=v['name'],kind='windows') for v in getattr(self,'windows_voices',[])]
        self.tts_voices=windows+voice_manager.installed_choices()
        names={v['name'] for v in self.tts_voices}
        if self.config.get('tts_voice') and self.config['tts_voice'] not in names:
            self.config['tts_voice']=''
        return self.tts_voices
    def _voice_snapshot_locked(self):
        job=dict(self.voice_job)
        job['status']=self.t(job.get('status') or '')
        return job
    def _voice_payload_locked(self):
        self._sync_tts_voices()
        return dict(voices=voice_manager.catalog_state(),tts_voices=list(self.tts_voices),tts_voice=self.config.get('tts_voice',''),voice_download=self._voice_snapshot_locked())
    def voice_catalog(self):
        with self.lock:return self._voice_payload_locked()
    def voice_download_start(self,voice_id):
        voice_id=str(voice_id or '')
        entry=voice_manager.by_id(voice_id)
        if entry is None:raise ValueError('Voix inconnue.')
        with self.lock:
            if self.voice_job.get('running') and self.voice_thread and self.voice_thread.is_alive():
                if self.voice_job.get('voice')==voice_id:return True
                raise RuntimeError('Un téléchargement de voix est déjà en cours.')
            if voice_manager.is_installed(entry):
                self.config['tts_voice']='piper:'+voice_id;self._sync_tts_voices();self.save();self.revision+=1
                return True
            self.voice_cancel.clear()
            total=sum(int(item.get('size') or 0) for item in entry.get('files') or [])
            self.voice_job=dict(running=True,cancelling=False,voice=voice_id,done=0,total=total,status='Téléchargement de la voix…',error='',finished=False,installed=False,seq=int(self.voice_job.get('seq',0))+1)
        def progress(done,total):
            with self.lock:
                if self.voice_job.get('voice')==voice_id and self.voice_job.get('running'):
                    self.voice_job.update(done=int(done),total=int(total) if total else self.voice_job.get('total',0))
        def task():
            from downloads import DownloadCancelled
            try:
                journal.add('Voix · téléchargement '+voice_id)
                voice_manager.download_voice(voice_id,progress=progress,cancel=self.voice_cancel)
                with self.lock:
                    self.config['tts_voice']='piper:'+voice_id
                    self._sync_tts_voices();self.save();self.revision+=1
                    total_done=max(int(self.voice_job.get('total',0)),int(self.voice_job.get('done',0)))
                    self.voice_job.update(running=False,cancelling=False,done=total_done,total=total_done,status='Voix installée et sélectionnée.',error='',finished=True,installed=True)
                journal.add('Voix installée · '+voice_id)
            except DownloadCancelled:
                with self.lock:self.voice_job.update(running=False,cancelling=False,status='Téléchargement de la voix en pause. Relancez pour reprendre.',error='',finished=False,installed=False)
                journal.add('Téléchargement de voix mis en pause · '+voice_id,'AVERTISSEMENT')
            except Exception as error:
                journal.error('Voix · '+voice_id+' · '+str(error))
                with self.lock:self.voice_job.update(running=False,cancelling=False,status='Téléchargement de la voix impossible. Réessayez.',error=str(error),finished=False,installed=False)
        with self.lock:
            self.voice_thread=threading.Thread(target=task,daemon=True);self.voice_thread.start()
        return True
    def voice_download_cancel(self):
        with self.lock:
            if self.voice_job.get('running'):
                self.voice_job.update(cancelling=True,status='Mise en pause du téléchargement de la voix…')
                self.voice_cancel.set()
                return True
        return False
    def voice_remove(self,voice_id):
        voice_id=str(voice_id or '')
        entry=voice_manager.by_id(voice_id)
        if entry is None:raise ValueError('Voix inconnue.')
        with self.lock:
            if self.voice_job.get('running') and self.voice_job.get('voice')==voice_id:
                raise RuntimeError('Attendez la fin ou mettez en pause le téléchargement.')
            selected=self.config.get('tts_voice')=='piper:'+voice_id
        if selected:
            try:self.speech.stop()
            except Exception:pass
        voice_manager.remove_voice(voice_id)
        with self.lock:
            if self.config.get('tts_voice')=='piper:'+voice_id:self.config['tts_voice']=''
            if self.voice_job.get('voice')==voice_id and not self.voice_job.get('running'):
                self.voice_job.update(status='',error='',finished=False,installed=False,done=0,total=0)
            self._sync_tts_voices();self.save();self.revision+=1
            journal.add('Voix supprimée · '+voice_id)
            return self._voice_payload_locked()
    def bootstrap(self):
        with self.lock:
            self._sync_tts_voices()
            return dict(config=dict(self.config),languages=list(LANGS),language_codes=dict(LANGS),interfaces=list(INTERFACES),devices={c:[d['name'] for d in v] for c,v in self.devices.items()},translations={key:self.t(key) for key in TRANSLATIONS},version=journal.VERSION,revision=self.revision,recommendation=self.recommendation,models=__import__('model_manager').readiness(self.config),tts_voices=list(getattr(self,'tts_voices',[])))
    def setting(self,key,value):
        with self.lock:
            if key in ('device_name','mic_device_name') and any(v['running'] for v in self.test_states.values()):raise RuntimeError('Attendez la fin du test audio.')
            if key not in self.config:raise ValueError('Réglages hors limites.')
            old=self.config[key]
            try:
                if key in ('source','target','mic_source','mic_target') and value not in LANGS:raise ValueError('Réglages hors limites.')
                if key=='interface_language' and value not in INTERFACES:raise ValueError('Réglages hors limites.')
                if key=='model' and value not in ('tiny','base','small','medium','large-v3','turbo'):raise ValueError('Réglages hors limites.')
                if key=='device' and value not in ('cpu','cuda'):raise ValueError('Réglages hors limites.')
                if key=='game_overlay_auto':value=bool(value)
                if key=='tts_enabled':value=bool(value)
                if key=='tts_voice':
                    self._sync_tts_voices()
                    value=str(value or '')
                    if value and value not in {v['name'] for v in self.tts_voices}:raise ValueError('Réglages hors limites.')
                if key=='tts_rate':
                    value=int(round(float(value)))
                    if not -4<=value<=4:raise ValueError('Réglages hors limites.')
                if key=='tts_volume':
                    value=int(round(float(value)))
                    if not 0<=value<=100:raise ValueError('Réglages hors limites.')
                if key=='seconds':
                    value=float(value)
                    if not .6<=value<=4:raise ValueError('Réglages hors limites.')
                if key in ('threshold','mic_threshold'):
                    value=float(value)
                    if not .0001<=value<=.1:raise ValueError('Réglages hors limites.')
                self.config[key]=value;self.save();self.revision+=1
            except Exception:self.config[key]=old;raise
        if key=='tts_enabled' and not self.config['tts_enabled']:
            try:self.speech.stop()
            except Exception:pass
        if key=='game_overlay_auto' and bool(value):
            self._ensure_game_layout()
            if any(self.active(c) for c in self.states):
                try:self.open_game_overlays()
                except Exception as error:journal.error('Ouverture des panneaux · '+str(error))
        if key in ('threshold','mic_threshold'):
            channel='microphone' if key=='mic_threshold' else 'discord'
            value=float(value);holder=self.thresholds.get(channel)
            if holder is not None:holder[0]=value
            engine=self.engines.get(channel)
            buffer=getattr(engine,'_buffer',None) if engine is not None and self.active(channel) else None
            if buffer is not None:
                try:buffer.set_threshold(value)
                except Exception:pass
        elif key in STYLE_KEYS or (key.startswith('mic_') and key[4:] in STYLE_KEYS):self.apply_overlay_style('microphone' if key.startswith('mic_') else 'discord')
        return self.bootstrap()
    def channel_config(self,channel):
        with self.lock:config=dict(self.config)
        config['threshold']=float(config[channel_key(channel,'threshold')])
        if channel=='microphone':config.update(source=config['mic_source'],target=config['mic_target'],device_name=config['mic_device_name'])
        return config
    def start(self,channel):
        with self.lock:
            if channel not in self.states:return False
            if self.active(channel) or self.busy:return False
            if self.test_states[channel]['running']:raise RuntimeError('Attendez la fin du test audio.')
            import model_manager
            ready=model_manager.readiness(self.config)[channel]
            if not ready['ready']:
                journal.add(f'Démarrage refusé · {channel} · modèles manquants','AVERTISSEMENT')
                self.alerts.append(dict(title=self.t('Modèles manquants'),text=self.t('Des modèles manquent. Ouvrez l’assistant pour les télécharger.'),details=('Whisper '+self.config['model']+'\n' if not ready['voice'] else '')+'\n'.join(ready['missing'])))
                return False
            config=self.channel_config(channel)
            device=next((d.copy() for d in self.devices[channel] if d['name']==config['device_name']),None)
            if device is None:
                journal.error(f'Démarrage impossible · {channel} · aucun périphérique audio')
                self.alerts.append(dict(title=self.t('Erreur'),text=self.t('Aucun microphone disponible.' if channel=='microphone' else 'Aucun périphérique audio disponible.')));return False
            engine=object.__new__(App);engine.audio=self.audio[channel];engine.events=TaggedEvents(self.events,channel);engine.stop=self.stops[channel];engine.load_model=self.load_model;engine.channel=channel;engine.tts_gate=self._tts_busy if channel=='discord' else None
            self.thresholds[channel]=[float(config['threshold'])];engine.threshold_holder=self.thresholds[channel]
            self.engines[channel]=engine
            journal.add(f'Écoute démarrée · {channel} · {config["device_name"]} · {config["source"]} → {config["target"]} · {config["model"]}/{config["device"]}')
            self.stops[channel].clear();self.states[channel]['status']='Chargement du modèle local…'
            self.threads[channel]=threading.Thread(target=engine.run,args=(config,device),daemon=True);self.threads[channel].start()
            if self.config.get('game_overlay_auto'):
                try:
                    self._ensure_game_layout()
                    self.open_game_overlays()
                except Exception as error:journal.error('Ouverture des panneaux · '+str(error))
            return True
    def stop(self,channel):
        if channel in self.stops:
            if channel=='discord':
                try:self.speech.stop()
                except Exception:pass
            active=self.active(channel)
            if active:journal.add(f'Arrêt demandé · {channel}')
            self.stops[channel].set()
            if active:
                with self.lock:
                    if self.active(channel):
                        self.states[channel]['status']='Arrêt du microphone…' if channel=='microphone' else 'Arrêt de l’écoute…'
        return True
    def toggle(self,channel):
        if channel not in self.states:return False
        if self.active(channel):return self.stop(channel)
        return self.start(channel)
    def prepare(self,channel='both',selection=None):
        missing=__import__('model_manager').missing_modules()
        if missing:raise RuntimeError('Installation incomplète · paquets Python manquants : '+', '.join(missing))
        with self.lock:
            with self.lock:
                # Repeated clicks reopen the existing operation; they do not represent audio capture.
                if self.busy and self.prepare_thread and self.prepare_thread.is_alive():return True
                if any(self.active(c) for c in self.states):
                    if any(self.active(c) and self.stops[c].is_set() for c in self.states):raise RuntimeError('Arrêt des écoutes en cours. Patientez quelques instants.')
                    raise RuntimeError('Arrêtez les deux écoutes avant de préparer les modèles.')
                if any(t['running'] for t in self.test_states.values()):raise RuntimeError('Un test audio est en cours. Attendez sa fin avant de préparer les modèles.')
                # A dead worker must never leave a persistent busy flag.
                self.busy=False;self.preparation['running']=False
                config=dict(self.config)
            def progress(message):
                with self.lock:self.preparation.update(status=message,done=0,total=0)
            def transfer(done,total):
                with self.lock:self.preparation.update(done=int(done),total=int(total))
            def task():
                from downloads import DownloadCancelled
                try:
                    journal.add('Préparation des modèles'+(' · sélection' if selection is not None else ''))
                    import model_manager
                    result=model_manager.prepare(config,progress,transfer,self.download_cancel) if selection is None else model_manager.prepare(config,progress,transfer,self.download_cancel,selection=selection)
                    progress('Modèles prêts pour une utilisation hors ligne.' if selection is None else 'Sélection installée. Les modèles déjà présents ont été conservés.')
                    journal.add('Modèles prêts pour une utilisation hors ligne.')
                    for name in self.states:self.events.put((name,('status','Modèles prêts pour une utilisation hors ligne.')))
                except DownloadCancelled:
                    journal.add('Préparation mise en pause','AVERTISSEMENT')
                    progress('Téléchargement en pause. Relancez pour reprendre.')
                except Exception as error:
                    journal.error('Préparation des modèles · '+str(error))
                    with self.lock:self.preparation.update(status=str(error) if str(error).startswith(('Aucun modèle de traduction disponible :','Modèle ')) else 'Téléchargement interrompu. Relancez pour reprendre.',error=str(error))
                finally:
                    with self.lock:self.busy=False;self.preparation['running']=False;self.preparation['cancelling']=False
            with self.lock:
                if self.busy and self.prepare_thread and self.prepare_thread.is_alive():return True
                self.busy=True;self.download_cancel.clear()
                self.preparation=dict(running=True,cancelling=False,done=0,total=0,status='Vérification des modèles déjà installés…',error='')
                self.prepare_thread=threading.Thread(target=task,daemon=True);self.prepare_thread.start()
            return True
    def model_catalog(self):
        import model_manager
        return model_manager.catalog()
    def prepare_selected(self,voices,languages):
        import model_manager
        selection=model_manager.validate_selection(voices,languages)
        return self.prepare('both',selection=selection)
    def cancel_prepare(self):
        with self.lock:
            if self.busy:
                self.preparation.update(cancelling=True,status='Mise en pause du téléchargement…')
                self.download_cancel.set()
        return True
    def setup_state(self):
        import model_manager
        with self.lock:
            return dict(tests={c:dict(v) for c,v in self.test_states.items()},download={**self.preparation,'status':self.t(self.preparation['status'])},models=model_manager.readiness(self.config),packages=model_manager.missing_modules())
    def audio_levels(self):
        # Fast meter path: no model catalogue, disk checks or history serialization.
        self.drain()
        with self.lock:
            return dict(tests={c:dict(v) for c,v in self.test_states.items()},
                        levels={c:v['level'] if self.active(c) else 0 for c,v in self.states.items()})
    def recommend(self):
        if self.busy:raise RuntimeError('Attendez la fin du téléchargement des modèles.')
        if any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez les deux écoutes avant de changer de modèle.')
        with self.lock:
            self.config.update(device=self.recommendation['device'],model=self.recommendation['model'],seconds=1.2)
            for channel in self.states:
                test=self.test_states[channel]
                if test['heard']:
                    noise=float(test['noise'] or 0)
                    if channel=='microphone':
                        # Keep the microphone threshold close to the noise floor so quiet speech is captured.
                        self.config['mic_threshold']=round(max(.001,min(.008,noise*1.5)),3)
                    else:
                        self.config['threshold']=round(max(.002,min(.02,noise*3)),3)
            self.save();self.revision+=1
        return self.bootstrap()
    def dismiss_setup(self):
        with self.lock:self.config['setup_dismissed']=True;self.save()
        return self.bootstrap()
    def complete_setup(self):
        import model_manager
        if not all(v['ready'] for v in model_manager.readiness(self.config).values()):raise RuntimeError('Des modèles manquent. Ouvrez l’assistant pour les télécharger.')
        if not all(v['heard'] for v in self.test_states.values()):raise RuntimeError('Testez le microphone et le son de Discord avant de terminer.')
        self.config['setup_completed']=True;self.save();return self.bootstrap()
    def test_audio(self,channel):
        with self.lock:
            if channel not in self.states:return False
            if self.busy:raise RuntimeError('Attendez la fin du téléchargement des modèles.')
            if any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez les deux écoutes avant de tester le son.')
            state=self.test_states[channel]
            if state['running']:
                # A silent loopback device can stall a read; never block new tests forever.
                if time.monotonic()-state.get('started_at',0)<9:return False
                state['running']=False
            key='mic_device_name' if channel=='microphone' else 'device_name'
            device=next((d.copy() for d in self.devices[channel] if d['name']==self.config[key]),None)
            if not device:raise RuntimeError('Aucun microphone disponible.' if channel=='microphone' else 'Aucun périphérique audio disponible.')
            self.test_states[channel]=dict(running=True,level=0,peak=0,noise=0,heard=False,phase='Silence puis parole',started_at=time.monotonic())
            def task():
                import numpy as np
                stream=None;noise=[];state=self.test_states[channel]
                try:
                    rate=int(device['defaultSampleRate']);channels=int(device['maxInputChannels'])
                    stream=self.audio[channel].open(format=pa.paFloat32,channels=channels,rate=rate,input=True,input_device_index=device['index'],frames_per_buffer=1024)
                    started=time.monotonic()
                    while not self.closed.is_set() and time.monotonic()-started<7:
                        elapsed=time.monotonic()-started
                        with self.lock:state['phase']='Restez silencieux…' if elapsed<1.5 else 'Parlez ou jouez du son dans Discord…'
                        # A loopback device sends nothing while the output is silent, so read only when frames are ready.
                        if stream.get_read_available()<1024:
                            time.sleep(.05);continue
                        data=np.frombuffer(stream.read(1024,exception_on_overflow=False),np.float32).reshape(-1,channels).mean(axis=1)
                        level=float(np.sqrt(np.mean(data**2)))
                        with self.lock:
                            state['level']=level;state['peak']=max(level,state['peak'])
                            if elapsed<1.5:noise.append(level);state['noise']=float(np.median(noise))
                            elif level>max(.002,state['noise']*2):state['heard']=True
                    state['phase']='Son détecté.' if state['heard'] else 'Aucun son détecté. Vérifiez le périphérique et recommencez.'
                except Exception as error:
                    journal.error(f'Test audio · {channel} · {error}')
                    state['phase']='Test audio indisponible. Vérifiez le périphérique.'
                    self.alerts.append(self.error_message(str(error)))
                finally:
                    try:
                        if stream:stream.close()
                    finally:
                        state['running']=False;state['level']=0
            threading.Thread(target=task,daemon=True).start();return True
    def _tts_busy(self):
        return self.speech.busy()
    def _queue_speech(self,text):
        if self.closed.is_set() or not text or not self.tts_voices:return False
        return self.speech.speak(text,self.config.get('tts_voice') or '',LANGS.get(self.config.get('target'),''),self.config.get('tts_rate',0),self.config.get('tts_volume',100))
    def drain(self):
        with self.lock:self._drain()
    def _drain(self):
        for _ in range(500):
            try:channel,(kind,value)=self.events.get_nowait()
            except queue.Empty:break
            state=self.states[channel]
            if kind in ('status','notice'):state['status']=value
            elif kind=='level':state['level']=float(value)
            elif kind=='error':
                journal.error(f'{channel} · {value}')
                translated=self.t(value);known=translated!=value or value in TRANSLATIONS
                self.alerts.append(dict(title=self.t('Erreur'),text=translated if known else self.t('Une erreur technique est survenue. Consultez les détails ci-dessous.'),details=value if not known else ''))
                state['status']=value if known else 'Une erreur technique est survenue. Consultez les détails ci-dessous.'
            elif kind in ('partial','subtitle','commit'):
                original,translation,language,elapsed,*rest=value
                metrics=rest[0] if rest and isinstance(rest[0],dict) else {}
                item=dict(channel=channel,time=time.strftime('%H:%M:%S'),source=language,original=original,translation=translation,elapsed=elapsed,metrics=metrics,at=time.time())
                if kind!='commit':state['last']=item;state['last_at']=time.monotonic()
                if kind!='partial':state['history'].append(item)
                if channel=='discord' and kind in ('subtitle','commit') and self.config.get('tts_enabled'):
                    self._queue_speech(translation)
        for channel,state in self.states.items():
            duration=float(self.config[channel_key(channel,'display_duration')])
            if state['last'] and duration and time.monotonic()-state['last_at']>duration:state['last']=None
        error=getattr(self.speech,'error',None)
        if error:
            if error!=self._last_speech_error:
                self._last_speech_error=error
                journal.error('Lecture vocale · '+error)
                self.alerts.append(dict(title=self.t('Lecture vocale'),text=self.t('La voix n’a pas pu lire la traduction. Vérifiez la voix choisie et la sortie audio.'),details=error))
        else:self._last_speech_error=None
    def snapshot(self,cursors=None):
        cursors=cursors or {};self.drain()
        with self.lock:
            states={c:dict(active=self.active(c),status=self.t(v['status']),level=v['level'] if self.active(c) else 0,last=v['last'],history=v['history'][int(cursors.get(c,0)):],count=len(v['history'])) for c,v in self.states.items()}
            alerts=self.alerts[:];self.alerts.clear()
            voice_download=self._voice_snapshot_locked()
        return dict(states=states,alerts=alerts,busy=self.busy,revision=self.revision,model_pending=self.model_pending(),download={**self.preparation,'status':self.t(self.preparation['status'])},voice_download=voice_download)
    def export(self,channel,fmt='json'):
        import webview
        if channel not in self.states and channel!='all':return False
        fmt='txt' if str(fmt).lower()=='txt' else 'json'
        name='session' if channel=='all' else channel
        selected=self.window.create_file_dialog(webview.FileDialog.SAVE,save_filename=f'Voxora-{name}.{fmt}',file_types=('Text (*.txt)',) if fmt=='txt' else ('JSON (*.json)','Text (*.txt)'))
        if selected:
            journal.add(f'Export · {channel} · {selected[0]}')
            if channel=='all':write_merged(sum((self.states[c]['history'] for c in self.states),[]),selected[0])
            else:write_channel(self.states[channel]['history'],channel,selected[0])
            return True
        return False
    def reset_style(self,channel):
        if channel not in self.states:return False
        defaults={**DEFAULT,**BASE}
        with self.lock:
            for key in STYLE_KEYS:self.config[channel_key(channel,key)]=defaults[key]
            self.save();self.revision+=1
        self.apply_overlay_style(channel)
        return self.bootstrap()
    def profiles(self):
        try:return json.loads((runtime.ROOT/'profiles.json').read_text('utf-8'))
        except (OSError,ValueError):return {}
    def save_profile(self,name):
        name=str(name).strip()[:100]
        if not name:return False
        profiles=self.profiles();profiles[name]=dict(self.config)
        (runtime.ROOT/'profiles.json').write_text(json.dumps(profiles,ensure_ascii=False,indent=2),'utf-8');return list(profiles)
    def load_profile(self,name):
        if any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez les deux écoutes avant de changer de modèle.')
        profile=self.profiles().get(name)
        if profile:
            candidate={**self.config,**{k:v for k,v in profile.items() if k in self.config}};migrate_thresholds(candidate,profile);validate_styles(candidate);normalize_tts(candidate)
            self._sync_tts_voices()
            names={v['name'] for v in self.tts_voices}
            if names and candidate['tts_voice'] not in names:candidate['tts_voice']=''
            with self.lock:self.config=candidate;self.save();self.revision+=1
        return self.bootstrap()
    def refresh_devices(self):
        if any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez la capture avant de changer de périphérique.')
        self.scan_devices();return self.bootstrap()
    def _call_on_ui(self,func):
        if threading.current_thread() is threading.main_thread() or self.window is None:return func()
        native=getattr(self.window,'native',None)
        if native is None:return func()
        box={}
        def run():
            try:box['value']=func()
            except Exception as error:box['error']=error
        try:
            from System import Action
            native.Invoke(Action(run))
        except Exception as error:raise RuntimeError('Interface indisponible : '+str(error))
        if 'error' in box:raise box['error']
        return box.get('value')
    def show_overlay(self,channel):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(lambda:self._show_overlay_impl(channel))
        return self._show_overlay_impl(channel)
    def _show_overlay_impl(self,channel):
        if channel not in self.states:return False
        with self.overlay_lock:
            existing=self.overlays.get(channel)
            if existing:
                existing.show();self.apply_overlay_style(channel);return True
            return self._create_overlay(channel)
    def _overlay_mode(self,channel):
        editing=time.monotonic()<self.overlay_edit_until
        click=bool(self.config[channel_key(channel,'click_through')]) and not editing
        frameless=True if click else (False if editing else bool(self.config[channel_key(channel,'borderless')]))
        return (click,editing,frameless)
    def _create_overlay(self,channel):
        import webview
        style={key:self.config[channel_key(channel,key)] for key in STYLE_KEYS}
        key='mic_geometry' if channel=='microphone' else 'overlay_geometry'
        geometry=self.config[key]
        if not valid_geometry(geometry):
            geometry=side_geometry(channel)
            with self.lock:
                self.config[key]=geometry
                self.save()
        width,height,x,y=parse_geometry(geometry)
        width=max(300,width);height=max(150,height)
        click,editing,frameless=self._overlay_mode(channel)
        title='Voxora — '+self.t('Ma voix' if channel=='microphone' else 'Ce que j’entends')+(' · '+self.t('Placement') if editing else '')
        # PyWebView keeps the client area when it removes the frame, which shrinks a frameless window by its borders.
        window_width=width+(16 if frameless else 0);window_height=height+(39 if frameless else 0)
        overlay=webview.create_window(title,html=self.overlay_html(channel),width=window_width,height=window_height,x=x,y=y,min_size=(300,150),frameless=frameless,easy_drag=not click,on_top=True,background_color=style['background'],js_api=OverlayAPI(self,channel))
        self.overlays[channel]=overlay;self.overlay_modes[channel]=(click,editing,frameless)
        def closing():
            self._remember_geometry(channel,overlay)
        def closed():
            if self.overlays.get(channel) is overlay:
                self.overlays.pop(channel,None)
                self.overlay_modes.pop(channel,None)
                if not self.closed.is_set():self._remember_geometry(channel,overlay)
        overlay.events.closing+=closing
        overlay.events.closed+=closed
        overlay.events.loaded+=lambda:self.apply_overlay_style(channel)
        return True
    def _remember_geometry(self,channel,window):
        try:
            geometry=f'{int(window.width)}x{int(window.height)}+{int(window.x)}+{int(window.y)}'
            if not valid_geometry(geometry):return False
            with self.lock:self.config['mic_geometry' if channel=='microphone' else 'overlay_geometry']=geometry
            return True
        except Exception:return False
    def _close_overlay(self,channel,save=True):
        window=self.overlays.get(channel)
        if not window:return
        if save:self._remember_geometry(channel,window)
        self.overlays.pop(channel,None);self.overlay_modes.pop(channel,None)
        try:window.destroy()
        except Exception:pass
    def reopen_overlay(self,channel):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(lambda:self._reopen_overlay_impl(channel))
        return self._reopen_overlay_impl(channel)
    def _reopen_overlay_impl(self,channel):
        if channel not in self.states:return False
        with self.overlay_lock:
            if channel not in self.overlays:return self._create_overlay(channel)
            self._close_overlay(channel,save=True)
            return self._create_overlay(channel)
    def _ensure_game_layout(self,reset=False):
        with self.lock:
            work=work_area();changed=False
            if reset or not self.config.get('game_layout'):
                for channel in ('discord','microphone'):
                    self.config['mic_geometry' if channel=='microphone' else 'overlay_geometry']=side_geometry(channel,work)
                self.config['game_layout']=True;changed=True
            else:
                for channel in ('discord','microphone'):
                    key='mic_geometry' if channel=='microphone' else 'overlay_geometry'
                    if not valid_geometry(self.config.get(key)):
                        self.config[key]=side_geometry(channel,work);changed=True
            if changed:self.save();self.revision+=1
    def open_game_overlays(self):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(self._open_game_overlays_impl)
        return self._open_game_overlays_impl()
    def _open_game_overlays_impl(self):
        with self.overlay_lock:
            for channel in ('discord','microphone'):
                if channel in self.overlays:
                    try:self.overlays[channel].show()
                    except Exception:pass
                else:self._create_overlay(channel)
        return True
    def game_mode(self):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(self._game_mode_impl)
        return self._game_mode_impl()
    def _game_mode_impl(self):
        with self.lock:
            for channel in ('discord','microphone'):self.config[channel_key(channel,'click_through')]=True
            self.config['game_overlay_auto']=True
            self.overlay_edit_until=0
            self._ensure_game_layout()
            self.save();self.revision+=1
        self._open_game_overlays_impl()
        return self.bootstrap()
    def reset_game_layout(self):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(self._reset_game_layout_impl)
        return self._reset_game_layout_impl()
    def _reset_game_layout_impl(self):
        with self.lock:
            self.config['game_overlay_auto']=True
            self.overlay_edit_until=0
            self._ensure_game_layout(reset=True)
            self.save();self.revision+=1
        with self.overlay_lock:
            for channel in ('discord','microphone'):
                if channel in self.overlays:self._close_overlay(channel,save=False)
        self._open_game_overlays_impl()
        return self.bootstrap()
    def position_overlays(self,seconds=20):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(lambda:self._position_overlays_impl(seconds))
        return self._position_overlays_impl(seconds)
    def _position_overlays_impl(self,seconds=20):
        try:seconds=max(5,min(120,int(seconds)))
        except (TypeError,ValueError):seconds=20
        with self.overlay_lock:
            with self.lock:
                work=work_area()
                self.config['game_layout']=True
                for channel in ('discord','microphone'):
                    key='mic_geometry' if channel=='microphone' else 'overlay_geometry'
                    if not valid_geometry(self.config.get(key)):self.config[key]=side_geometry(channel,work)
                self.save();self.revision+=1
            for channel in ('discord','microphone'):
                self._close_overlay(channel,save=True)
            self.overlay_edit_until=time.monotonic()+seconds
            for channel in ('discord','microphone'):
                self._create_overlay(channel)
        deadline=self.overlay_edit_until
        def finish_later():
            time.sleep(max(0,deadline-time.monotonic()))
            if self.overlay_edit_until==deadline and not self.closed.is_set():
                try:self.finish_position()
                except Exception as error:journal.error('Placement des panneaux · '+str(error))
        threading.Thread(target=finish_later,daemon=True).start()
        return self.bootstrap()
    def finish_position(self):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(self._finish_position_impl)
        return self._finish_position_impl()
    def _finish_position_impl(self):
        self.overlay_edit_until=0
        self._reopen_positioned()
        return self.bootstrap()
    def _reopen_positioned(self):
        with self.overlay_lock:
            for channel in list(self.overlays):
                self._close_overlay(channel,save=True)
                self._create_overlay(channel)
            with self.lock:self.save();self.revision+=1
    def test_tts(self):
        with self.lock:
            voice=self.config.get('tts_voice') or '';language=LANGS.get(self.config.get('target'),'fr')
            rate=self.config.get('tts_rate',0);volume=self.config.get('tts_volume',100)
        if not self.tts_voices:return False
        self._last_speech_error=None
        self.speech.stop()
        return self.speech.speak(speech.test_sample(language),voice,language,rate,volume)
    def stop_tts(self):
        self.speech.stop();return True
    def save_overlay_positions(self):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(self._save_overlay_positions_impl)
        return self._save_overlay_positions_impl()
    def _save_overlay_positions_impl(self):
        editing=time.monotonic()<self.overlay_edit_until
        with self.overlay_lock:
            for channel in list(self.overlays):
                window=self.overlays.get(channel)
                if window:self._remember_geometry(channel,window)
            with self.lock:
                self.config['game_layout']=True
                self.save();self.revision+=1
            if editing:
                self.overlay_edit_until=0
                self._reopen_positioned()
        return self.bootstrap()
    def close_overlays(self):
        if threading.current_thread() is not threading.main_thread() and self.window is not None:return self._call_on_ui(self._close_overlays_impl)
        return self._close_overlays_impl()
    def _close_overlays_impl(self):
        self.overlay_edit_until=0
        with self.overlay_lock:
            for channel in list(self.overlays):self._close_overlay(channel,save=True)
            with self.lock:self.save();self.revision+=1
        return self.bootstrap()
    def overlay_state(self,channel):
        self.drain()
        now=time.monotonic()
        with self.lock:
            state=self.states[channel]
            style={key:self.config[channel_key(channel,key)] for key in STYLE_KEYS}
            active=self.active(channel)
            editing=now<self.overlay_edit_until
            duration=float(style['display_duration'])
            items=[item for item in state['history'] if duration<=0 or time.time()-float(item.get('at',time.time()))<=duration]
            last=state['last']
            if last is not None and not any(item is last for item in items):items.append(last)
            items=items[-max(1,int(style['lines'])):]
            source=(last or {}).get('source') or LANGS.get(self.config[channel_key(channel,'source')],'')
            target=LANGS.get(self.config[channel_key(channel,'target')],'')
            status=self.t(state['status'])
            return dict(items=items,style=style,active=active,editing=editing,remaining=max(0,int(self.overlay_edit_until-now+0.999)) if editing else 0,
                labels=dict(title=self.t('Ma voix' if channel=='microphone' else 'Ce que j’entends'),active=self.t('En écoute'),idle=self.t('Arrêté'),waiting=self.t('Les traductions apparaîtront ici'),idle_wait=status,edit=self.t('Placement'),edit_hint=self.t('Déplacez et redimensionnez cette fenêtre')),
                pair=dict(source=str(source).upper(),target=str(target).upper()),status=status)
    def overlay_html(self,channel):
        return '''<!doctype html><html><head><meta charset="utf-8"><style>
*{box-sizing:border-box}html,body{height:100%;margin:0;overflow:hidden}
body{display:flex;flex-direction:column;background:#151821;color:#fff;font-family:"Segoe UI",system-ui,Arial,sans-serif;user-select:none}
body.editing{outline:3px dashed #b38cf4;outline-offset:-4px}
#editbar{flex:none;background:#b38cf4;color:#1b1128;font:600 12px "Segoe UI",sans-serif;padding:5px 10px;text-align:center;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#head{display:flex;align-items:center;flex-wrap:wrap;gap:5px 8px;flex:none;font:600 11.5px "Segoe UI",sans-serif;opacity:.92;margin-bottom:8px;letter-spacing:.02em}
#head .dot{width:7px;height:7px;border-radius:50%;background:#8c879c;flex:none}
#head .dot.live{background:#7ee0b6;box-shadow:0 0 0 3px rgba(126,224,182,.2)}
#title{font-weight:650;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:100%}
#status{font-weight:500;opacity:.8;white-space:nowrap}
.grow{flex:1 1 auto}
.chip{font:600 10.5px "Segoe UI",sans-serif;padding:2px 6px;border-radius:6px;border:1px solid rgba(128,128,128,.45);background:rgba(128,128,128,.18);white-space:nowrap}
.chips{display:inline-flex;flex-wrap:wrap;gap:3px}
.chips b{font:600 10px "Segoe UI",sans-serif;padding:2px 5px;border-radius:5px;border:1px solid rgba(128,128,128,.4);background:rgba(128,128,128,.18);white-space:nowrap}
#lines{flex:1;min-height:0;display:flex;flex-direction:column;justify-content:flex-end;gap:9px;overflow:hidden}
.line{opacity:.58}.line.current{opacity:1}
.line .tr{line-height:1.24;overflow-wrap:anywhere;white-space:pre-wrap}
.line .orig{margin-top:3px;line-height:1.25;opacity:.85;overflow-wrap:anywhere;white-space:pre-wrap}
.empty{margin:auto 0;font:500 12.5px "Segoe UI",sans-serif;opacity:.5;text-align:center;font-style:italic}
</style></head><body>
<div id="editbar" hidden></div>
<header id="head"><span class="dot" id="dot"></span><strong id="title"></strong><span id="status"></span><span class="grow"></span><span id="pair" class="chip"></span><span id="lat" class="chips"></span></header>
<main id="lines"></main>
<script>
const el=id=>document.getElementById(id);
let lastSignature="";
function fmtMs(value){value=Number(value)||0;return value>=1000?(value/1000).toFixed(1).replace(".",",")+" s":Math.round(value)+" ms"}
function render(s){
  const st=s.style,body=document.body;
  body.style.background=st.background;body.style.color=st.color;body.style.padding=st.padding+"px";body.style.textAlign=st.align;
  body.style.fontFamily='"'+String(st.font_family).replace(/["<>]/g,"")+'", "Segoe UI", sans-serif';
  body.classList.toggle("editing",Boolean(s.editing));
  el("head").style.display=st.show_header?"flex":"none";
  el("editbar").hidden=!s.editing;el("editbar").textContent=s.editing?s.labels.edit+" · "+s.remaining+" s — "+s.labels.edit_hint:"";
  el("title").textContent=s.labels.title;
  el("dot").style.display=st.show_status?"block":"none";el("dot").classList.toggle("live",Boolean(s.active));
  const status=el("status");status.style.display=st.show_status?"inline":"none";status.textContent=s.active?s.labels.active:s.labels.idle;status.title=s.status||"";
  const pair=el("pair");
  if(st.show_tags&&s.pair&&s.pair.target){pair.style.display="inline-block";pair.textContent=(s.pair.source||"??")+" → "+s.pair.target}else pair.style.display="none";
  const lat=el("lat");lat.replaceChildren();
  const last=s.items.length?s.items[s.items.length-1]:null;
  if(st.show_latency&&last){
    lat.style.display="inline-flex";const m=last.metrics||{};const total=m.total!=null?m.total:Math.round((Number(last.elapsed)||0)*1000);
    const parts=[];
    if(m.vad!=null)parts.push("VAD "+fmtMs(m.vad));
    if(m.stt!=null)parts.push("STT "+fmtMs(m.stt));
    if(m.mt!=null)parts.push("MT "+fmtMs(m.mt));
    parts.push("Σ "+fmtMs(total));
    for(const text of parts){const b=document.createElement("b");b.textContent=text;lat.append(b)}
  }else lat.style.display="none";
  const box=el("lines");box.replaceChildren();
  if(!s.items.length){
    const empty=document.createElement("div");empty.className="empty";empty.textContent=s.active?s.labels.waiting:s.labels.idle_wait;box.append(empty);
  }else{
    s.items.forEach((item,index)=>{
      const row=document.createElement("div");row.className="line"+(index===s.items.length-1?" current":"");
      const tr=document.createElement("div");tr.className="tr";tr.textContent=item.translation||"";tr.style.fontSize=st.font+"px";tr.style.fontWeight=st.bold?"700":"400";tr.style.color=st.color;row.append(tr);
      const original=String(item.original||"").trim();
      if(st.original&&original&&original.toLowerCase()!==String(item.translation||"").trim().toLowerCase()){
        const or=document.createElement("div");or.className="orig";or.textContent=item.original;or.style.fontSize=st.original_size+"px";or.style.color=st.original_color;row.append(or);
      }
      box.append(row);
    });
  }
}
async function tick(){
  try{
    const s=await window.pywebview.api.state();
    const signature=JSON.stringify(s);
    if(signature!==lastSignature){lastSignature=signature;render(s)}
  }catch(error){}
  setTimeout(tick,120);
}
window.addEventListener("pywebviewready",tick);
</script></body></html>'''
    def apply_overlay_style(self,channel):
        window=self.overlays.get(channel)
        if not window or window.native is None:return
        try:
            mode=self._overlay_mode(channel)
            if self.overlay_modes.get(channel)!=mode:
                self.reopen_overlay(channel);return
            click,editing,frameless=mode
            from System import Action
            opacity=float(self.config[channel_key(channel,'opacity')])
            def apply():
                import System.Windows.Forms as Forms
                window.native.Opacity=opacity
                user32=ctypes.windll.user32;GWL_EXSTYLE=-20;WS_EX_TRANSPARENT=0x20;WS_EX_LAYERED=0x80000;WS_EX_TOOLWINDOW=0x80;WS_EX_NOACTIVATE=0x08000000
                try:
                    if click and window.native.ShowInTaskbar:window.native.ShowInTaskbar=False
                    elif not click and not window.native.ShowInTaskbar:window.native.ShowInTaskbar=True
                except Exception:pass
                try:handle=int(window.native.Handle.ToInt64())
                except Exception:return
                ex=user32.GetWindowLongW(handle,GWL_EXSTYLE)
                if click:ex=ex|WS_EX_TRANSPARENT|WS_EX_LAYERED|WS_EX_TOOLWINDOW|WS_EX_NOACTIVATE
                else:ex=ex&~(WS_EX_TRANSPARENT|WS_EX_NOACTIVATE)
                user32.SetWindowLongW(handle,GWL_EXSTYLE,ex)
                user32.SetWindowPos(handle,0,0,0,0,0,0x27)
                ex=user32.GetWindowLongW(handle,GWL_EXSTYLE)
                if click and not (ex&WS_EX_TRANSPARENT):
                    # Some WebView2 builds reset extended styles: retry once after frame refresh.
                    user32.SetWindowLongW(handle,GWL_EXSTYLE,ex|WS_EX_TRANSPARENT|WS_EX_LAYERED|WS_EX_NOACTIVATE)
                    user32.SetWindowPos(handle,0,0,0,0,0,0x27)
            window.native.Invoke(Action(apply))
        except Exception:pass
    def window_action(self,action):
        if action=='minimize':self.window.minimize()
        elif action=='maximize':
            self.window.restore() if self._maximized else self.window.maximize();self._maximized=not self._maximized
        elif action=='close':self.shutdown();self.window.destroy()
        return True
    def shutdown(self):
        if self.closed.is_set():return
        self.closed.set();self.download_cancel.set();self.update_cancel.set();self.voice_cancel.set()
        voice_thread=getattr(self,'voice_thread',None)
        if voice_thread and voice_thread.is_alive():
            voice_thread.join(timeout=2)
        thread=getattr(self,'update_thread',None)
        if thread and thread.is_alive():
            with self.update_lock:applying=self.update_applying
            thread.join(timeout=180 if applying else 2)
        journal.add('Fermeture de Voxora')
        self.overlay_edit_until=0
        try:self.speech.close()
        except Exception:pass
        for event in self.stops.values():event.set()
        with self.overlay_lock:
            for channel in list(self.overlays):self._close_overlay(channel,save=True)
        try:self.save()
        except Exception:pass

class OverlayAPI:
    def __init__(self,parent,channel):self._parent=parent;self._channel=channel
    def state(self):return self._parent.overlay_state(self._channel)

class Bridge:
    def __init__(self,desktop):self._desktop=desktop
    def bootstrap(self):return self._desktop.bootstrap()
    def setup_state(self):return self._desktop.setup_state()
    def audio_levels(self):return self._desktop.audio_levels()
    def test_audio(self,channel):return self._desktop.test_audio(channel)
    def recommend(self):return self._desktop.recommend()
    def complete_setup(self):return self._desktop.complete_setup()
    def dismiss_setup(self):return self._desktop.dismiss_setup()
    def cancel_prepare(self):return self._desktop.cancel_prepare()
    def snapshot(self,cursors=None):return self._desktop.snapshot(cursors)
    def setting(self,key,value):return self._desktop.setting(key,value)
    def start(self,channel):return self._desktop.start(channel)
    def stop(self,channel):return self._desktop.stop(channel)
    def toggle(self,channel):return self._desktop.toggle(channel)
    def prepare(self,channel):return self._desktop.prepare(channel)
    def model_catalog(self):return self._desktop.model_catalog()
    def prepare_selected(self,voices,languages):return self._desktop.prepare_selected(voices,languages)
    def export(self,channel,fmt='json'):return self._desktop.export(channel,fmt)
    def profiles(self):return self._desktop.profiles()
    def save_profile(self,name):return self._desktop.save_profile(name)
    def load_profile(self,name):return self._desktop.load_profile(name)
    def refresh_devices(self):return self._desktop.refresh_devices()
    def show_overlay(self,channel):return self._desktop.show_overlay(channel)
    def game_mode(self):return self._desktop.game_mode()
    def position_overlays(self,seconds=20):return self._desktop.position_overlays(seconds)
    def reset_game_layout(self):return self._desktop.reset_game_layout()
    def save_overlay_positions(self):return self._desktop.save_overlay_positions()
    def test_tts(self):return self._desktop.test_tts()
    def stop_tts(self):return self._desktop.stop_tts()
    def voice_catalog(self):return self._desktop.voice_catalog()
    def voice_download(self,voice_id):return self._desktop.voice_download_start(voice_id)
    def voice_cancel(self):return self._desktop.voice_download_cancel()
    def voice_remove(self,voice_id):return self._desktop.voice_remove(voice_id)
    def finish_position(self):return self._desktop.finish_position()
    def close_overlays(self):return self._desktop.close_overlays()
    def window_action(self,action):return self._desktop.window_action(action)
    def error_message(self,message):return self._desktop.error_message(message)
    def copy_diagnostic(self):return self._desktop.copy_diagnostic()
    def copy_text(self,text):return self._desktop.copy_text(text)
    def help_info(self):return self._desktop.help_info()
    def save_diagnostic(self):return self._desktop.save_diagnostic()
    def open_journal(self):return self._desktop.open_journal()
    def clear_journal(self):return self._desktop.clear_journal()
    def reset_style(self,channel):return self._desktop.reset_style(channel)
    def update_state(self):return self._desktop.update_snapshot()
    def update_check(self):return self._desktop.update_check()
    def update_install(self):return self._desktop.update_install()
    def update_restart(self):return self._desktop.restart_after_update()
    def open_release_page(self):return self._desktop.open_release_page()
    def uninstall_info(self):return self._desktop.uninstall_info()
    def uninstall_start(self,keep_data=True):return self._desktop.uninstall_start(keep_data)

def centered_position(work, width, height):
    left, top, right, bottom = work
    return left + max(0, (right-left-width)//2), top + max(0, (bottom-top-height)//2)

def center_native_window(window):
    # Use final physical pixel bounds, after WebView/Windows applies display scaling.
    from ctypes import wintypes
    class MonitorInfo(ctypes.Structure):
        _fields_=[('cbSize',wintypes.DWORD),('rcMonitor',wintypes.RECT),
                  ('rcWork',wintypes.RECT),('dwFlags',wintypes.DWORD)]
    user32=ctypes.WinDLL('user32',use_last_error=True)
    user32.MonitorFromWindow.argtypes=[wintypes.HWND,wintypes.DWORD]
    user32.MonitorFromWindow.restype=wintypes.HANDLE
    user32.GetMonitorInfoW.argtypes=[wintypes.HANDLE,ctypes.POINTER(MonitorInfo)]
    user32.GetWindowRect.argtypes=[wintypes.HWND,ctypes.POINTER(wintypes.RECT)]
    user32.SetWindowPos.argtypes=[wintypes.HWND,wintypes.HWND,ctypes.c_int,ctypes.c_int,ctypes.c_int,ctypes.c_int,wintypes.UINT]
    hwnd=window.native.Handle.ToInt64()
    bounds=wintypes.RECT();info=MonitorInfo();info.cbSize=ctypes.sizeof(info)
    monitor=user32.MonitorFromWindow(hwnd,2)
    if not user32.GetMonitorInfoW(monitor,ctypes.byref(info)) or not user32.GetWindowRect(hwnd,ctypes.byref(bounds)):
        raise ctypes.WinError(ctypes.get_last_error())
    work=info.rcWork
    x,y=centered_position((work.left,work.top,work.right,work.bottom),bounds.right-bounds.left,bounds.bottom-bounds.top)
    if not user32.SetWindowPos(hwnd,None,x,y,0,0,0x0015):
        raise ctypes.WinError(ctypes.get_last_error())

def launch():
    import webview,msvcrt,subprocess,sys
    ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID('Voxora.Local.1')
    lock=open(runtime.ROOT/'application.lock','a+b');lock.seek(0);lock.write(b'0');lock.flush();lock.seek(0)
    try:msvcrt.locking(lock.fileno(),msvcrt.LK_NBLCK,1)
    except OSError:ctypes.windll.user32.MessageBoxW(0,'Voxora est déjà ouvert.','Voxora',64);return
    api=Desktop()
    html=(runtime.APP_ROOT/'dashboard.html').read_text('utf-8').replace('/*INLINE_CSS*/',(runtime.APP_ROOT/'dashboard.css').read_text('utf-8')).replace('/*INLINE_JS*/',(runtime.APP_ROOT/'dashboard.js').read_text('utf-8')).replace('/*SETUP_JS*/',(runtime.APP_ROOT/'setup.js').read_text('utf-8')).replace('/*MODELS_JS*/',(runtime.APP_ROOT/'models.js').read_text('utf-8'))
    width=min(1560,ctypes.windll.user32.GetSystemMetrics(0)-70);height=min(980,ctypes.windll.user32.GetSystemMetrics(1)-90)
    api.window=webview.create_window('Voxora',html=html,js_api=Bridge(api),width=width,height=height,min_size=(1100,720),frameless=True,easy_drag=False,shadow=True,background_color='#10111b')
    api.window.events.shown+=lambda: center_native_window(api.window)
    api.window.events.closed+=api.shutdown
    webview.settings['ALLOW_DOWNLOADS']=False;webview.settings['OPEN_EXTERNAL_LINKS_IN_BROWSER']=False
    webview.start(gui='edgechromium',private_mode=True,storage_path=str(runtime.ROOT/'webview-cache'),icon=str(runtime.APP_ROOT/'icon.ico'))
    if getattr(api,'restart_requested',False):
        try:msvcrt.locking(lock.fileno(),msvcrt.LK_UNLCK,1)
        except OSError:pass
        try:lock.close()
        except OSError:pass
        try:
            pythonw=pathlib.Path(sys.executable).with_name('pythonw.exe')
            program=str(pythonw if pythonw.is_file() else sys.executable)
            env=os.environ.copy();env['VOXORA_DATA_DIR']=str(runtime.ROOT)
            subprocess.Popen([program,'-X','utf8',str(runtime.APP_ROOT/'desktop.py')],cwd=str(runtime.APP_ROOT),env=env,creationflags=getattr(subprocess,'CREATE_NO_WINDOW',0))
        except Exception as error:journal.error('Redémarrage impossible · '+str(error))

if __name__=='__main__':
    import traceback
    try:launch()
    except Exception:
        trace=traceback.format_exc()
        (runtime.ROOT/'erreur-demarrage.txt').write_text(trace,'utf-8')
        journal.error('Démarrage impossible · '+trace.strip().splitlines()[-1]);raise
