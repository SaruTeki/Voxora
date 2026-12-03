"""Local WebView2 interface; audio and translation remain Python/offline."""
import json,pathlib,queue,threading,time,ctypes,re,os
import pyaudiowpatch as pa
import runtime
from app import App,DEFAULT,LANGS
from styles import STYLE_KEYS,channel_key,migrate_styles,validate_styles
from i18n import TRANSLATIONS,INTERFACES,translate_ui
from exports import write_channel,write_separate

BASE=dict(interface_language='Français',font_family='Segoe UI',bold=True,background='#151821',original_color='#b4b9c9',original_size=17,align='center',borderless=False,display_duration=15,mic_source='Français',mic_target='Anglais',mic_device_name='',mic_geometry='1000x190+430+550')

class TaggedEvents:
    def __init__(self,parent,channel):self.parent=parent;self.channel=channel
    def put(self,event):self.parent.put((self.channel,event))

class Desktop:
    def __init__(self):
        self.lock=threading.RLock();self.model_lock=threading.RLock();self.events=queue.Queue();self.window=None;self.overlays={};self.alerts=[];self.closed=threading.Event();self.busy=False;self.revision=0
        self.config={**DEFAULT,**BASE}
        try:self.config.update(json.loads((runtime.ROOT/'settings.json').read_text('utf-8')))
        except (OSError,ValueError):pass
        migrate_styles(self.config)
        if int(self.config.get('performance_version',0))<2:self.config.update(seconds=1.2,performance_version=2)
        self.config['seconds']=max(.6,min(4,float(self.config['seconds'])))
        self.config=validate_styles(self.config)
        self.audio={name:pa.PyAudio() for name in ('discord','microphone')};self.devices={}
        self.states={name:dict(status='Capture arrêtée.' if name=='discord' else 'Microphone arrêté.',level=0,last=None,last_at=0,history=[]) for name in self.audio}
        self.threads={name:None for name in self.audio};self.stops={name:threading.Event() for name in self.audio}
        self._loaded_model=None;self._loaded_model_key=None;self._maximized=False
        self.scan_devices()
    def t(self,text):return translate_ui(str(text),INTERFACES.get(self.config['interface_language'],'fr'))
    def error_message(self,message):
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
    def load_model(self,size,device):
        with self.model_lock:
            if self._loaded_model_key and self._loaded_model_key!=(size,device) and any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez les deux écoutes avant de changer de modèle.')
            return App.load_model(self,size,device)
    def bootstrap(self):
        with self.lock:
            return dict(config=dict(self.config),languages=list(LANGS),interfaces=list(INTERFACES),devices={c:[d['name'] for d in v] for c,v in self.devices.items()},translations={key:self.t(key) for key in TRANSLATIONS},version='1.4.0',revision=self.revision)
    def setting(self,key,value):
        with self.lock:
            if key not in self.config:raise ValueError('Réglages hors limites.')
            old=self.config[key]
            try:
                if key in ('source','target','mic_source','mic_target') and value not in LANGS:raise ValueError('Réglages hors limites.')
                if key=='interface_language' and value not in INTERFACES:raise ValueError('Réglages hors limites.')
                if key=='model' and value not in ('tiny','base','small','medium','large-v3','turbo'):raise ValueError('Réglages hors limites.')
                if key=='device' and value not in ('cpu','cuda'):raise ValueError('Réglages hors limites.')
                if key=='seconds' and not .6<=float(value)<=4:raise ValueError('Réglages hors limites.')
                if key=='threshold' and not .0001<=float(value)<=.1:raise ValueError('Réglages hors limites.')
                self.config[key]=value;self.save();self.revision+=1
            except Exception:self.config[key]=old;raise
        if key in STYLE_KEYS or key.startswith('mic_'):self.apply_overlay_style('microphone' if key.startswith('mic_') else 'discord')
        return self.bootstrap()
    def start(self,channel):
        if channel not in self.states:return False
        if self.active(channel) or self.busy:return False
        with self.lock:config=dict(self.config)
        if channel=='microphone':config.update(source=config['mic_source'],target=config['mic_target'],device_name=config['mic_device_name'])
        device=next((d.copy() for d in self.devices[channel] if d['name']==config['device_name']),None)
        if device is None:self.alerts.append(dict(title=self.t('Erreur'),text=self.t('Aucun microphone disponible.' if channel=='microphone' else 'Aucun périphérique audio disponible.')));return False
        engine=object.__new__(App);engine.audio=self.audio[channel];engine.events=TaggedEvents(self.events,channel);engine.stop=self.stops[channel];engine.load_model=self.load_model
        self.stops[channel].clear();self.states[channel]['status']='Chargement du modèle local…'
        self.threads[channel]=threading.Thread(target=engine.run,args=(config,device),daemon=True);self.threads[channel].start();return True
    def stop(self,channel):
        if channel in self.stops:self.stops[channel].set()
        return True
    def prepare(self,channel):
        if self.busy or any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez les deux écoutes avant de préparer les modèles.')
        config=dict(self.config)
        if channel=='microphone':config.update(source=config['mic_source'],target=config['mic_target'])
        if LANGS[config['source']]=='auto':raise RuntimeError('Choisissez une langue source pour télécharger sa traduction. Vous pourrez ensuite revenir à Automatique.')
        self.busy=True
        def task():
            try:
                self.events.put((channel,('status','Téléchargement du modèle vocal…')))
                runtime.whisper_model(config['model'],config['device'],False)
                runtime.install_languages(LANGS[config['source']],LANGS[config['target']],lambda s:self.events.put((channel,('status',s))))
                import argostranslate.translate as translator
                translator.get_installed_languages.cache_clear();runtime.WARMED_PAIRS.clear()
                runtime.warm_translations(LANGS[config['source']],LANGS[config['target']])
                self.events.put((channel,('status','Modèles prêts pour une utilisation hors ligne.')))
            except Exception as error:self.events.put((channel,('error',str(error))))
            finally:self.busy=False
        threading.Thread(target=task,daemon=True).start();return True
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
                translated=self.t(value);known=translated!=value or value in TRANSLATIONS
                self.alerts.append(dict(title=self.t('Erreur'),text=translated if known else self.t('Une erreur technique est survenue. Consultez les détails ci-dessous.'),details=value if not known else ''))
                state['status']=value if known else 'Une erreur technique est survenue. Consultez les détails ci-dessous.'
            elif kind in ('partial','subtitle','commit'):
                original,translation,language,elapsed=value
                item=dict(channel=channel,time=time.strftime('%H:%M:%S'),source=language,original=original,translation=translation,elapsed=elapsed)
                if kind!='commit':state['last']=item;state['last_at']=time.monotonic()
                if kind!='partial':state['history'].append(item)
        for channel,state in self.states.items():
            duration=float(self.config[channel_key(channel,'display_duration')])
            if state['last'] and duration and time.monotonic()-state['last_at']>duration:state['last']=None
    def snapshot(self,cursors=None):
        cursors=cursors or {};self.drain()
        with self.lock:
            states={c:dict(active=self.active(c),status=self.t(v['status']),level=v['level'] if self.active(c) else 0,last=v['last'],history=v['history'][int(cursors.get(c,0)):],count=len(v['history'])) for c,v in self.states.items()}
            alerts=self.alerts[:];self.alerts.clear()
        return dict(states=states,alerts=alerts,busy=self.busy,revision=self.revision)
    def export(self,channel):
        import webview
        if channel not in self.states:return False
        selected=self.window.create_file_dialog(webview.FileDialog.SAVE,save_filename=f'Voxora-{channel}.json',file_types=('JSON (*.json)','Text (*.txt)'))
        if selected:write_channel(self.states[channel]['history'],channel,selected[0]);return True
        return False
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
            candidate={**self.config,**{k:v for k,v in profile.items() if k in self.config}};validate_styles(candidate)
            with self.lock:self.config=candidate;self.save();self.revision+=1
        return self.bootstrap()
    def refresh_devices(self):
        if any(self.active(c) for c in self.states):raise RuntimeError('Arrêtez la capture avant de changer de périphérique.')
        self.scan_devices();return self.bootstrap()
    def show_overlay(self,channel):
        import webview
        if channel not in self.states:return False
        existing=self.overlays.get(channel)
        if existing:existing.show();return True
        style={key:self.config[channel_key(channel,key)] for key in STYLE_KEYS}
        geometry=self.config['mic_geometry' if channel=='microphone' else 'overlay_geometry']
        match=re.fullmatch(r'(\d+)x(\d+)\+(-?\d+)\+(-?\d+)',geometry)
        width,height,x,y=map(int,match.groups()) if match else (1000,190,200,600)
        title='Voxora — '+self.t('Ma voix' if channel=='microphone' else 'Ce que j’entends')
        overlay=webview.create_window(title,html=self.overlay_html(channel),width=width,height=height,x=x,y=y,min_size=(380,100),frameless=bool(style['borderless']),easy_drag=True,on_top=True,background_color=style['background'],js_api=OverlayAPI(self,channel))
        self.overlays[channel]=overlay
        overlay.events.closed+=lambda:self.overlays.pop(channel,None)
        overlay.events.loaded+=lambda:self.apply_overlay_style(channel)
        return True
    def overlay_state(self,channel):
        self.drain();state=self.states[channel]
        return dict(last=state['last'],style={key:self.config[channel_key(channel,key)] for key in STYLE_KEYS})
    def overlay_html(self,channel):
        return '''<!doctype html><meta charset="utf-8"><style>html,body{height:100%;margin:0;overflow:hidden}body{display:flex;flex-direction:column;justify-content:center;box-sizing:border-box;padding:18px 25px;word-break:break-word}#translation{line-height:1.25}#original{margin-top:8px;line-height:1.25}</style><body class="pywebview-drag-region"><div id="translation"></div><div id="original"></div><script>async function tick(){try{let s=await pywebview.api.state(),v=s.style;document.body.style.background=v.background;document.body.style.textAlign=v.align;let a=document.querySelector('#translation'),b=document.querySelector('#original');a.style.cssText=`font-family:${v.font_family};font-size:${v.font}px;font-weight:${v.bold?700:400};color:${v.color}`;b.style.cssText=`font-family:${v.font_family};font-size:${v.original_size}px;color:${v.original_color}`;a.textContent=s.last?s.last.translation:'';b.textContent=s.last&&v.original&&s.last.original.trim().toLowerCase()!==s.last.translation.trim().toLowerCase()?s.last.original:'';}catch(e){}setTimeout(tick,100)}window.addEventListener('pywebviewready',tick)</script>'''
    def apply_overlay_style(self,channel):
        window=self.overlays.get(channel)
        if not window or window.native is None:return
        try:
            from System import Action
            opacity=float(self.config[channel_key(channel,'opacity')])
            borderless=bool(self.config[channel_key(channel,'borderless')])
            def apply():
                import System.Windows.Forms as Forms
                window.native.Opacity=opacity
                window.native.FormBorderStyle=getattr(Forms.FormBorderStyle,'None') if borderless else Forms.FormBorderStyle.Sizable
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
        self.closed.set()
        for channel,event in self.stops.items():
            event.set();window=self.overlays.get(channel)
            if window:
                try:
                    self.config['mic_geometry' if channel=='microphone' else 'overlay_geometry']=f'{window.width}x{window.height}+{window.x}+{window.y}'
                    window.destroy()
                except Exception:pass
        try:self.save()
        except Exception:pass

class OverlayAPI:
    def __init__(self,parent,channel):self._parent=parent;self._channel=channel
    def state(self):return self._parent.overlay_state(self._channel)

class Bridge:
    def __init__(self,desktop):self._desktop=desktop
    def bootstrap(self):return self._desktop.bootstrap()
    def snapshot(self,cursors=None):return self._desktop.snapshot(cursors)
    def setting(self,key,value):return self._desktop.setting(key,value)
    def start(self,channel):return self._desktop.start(channel)
    def stop(self,channel):return self._desktop.stop(channel)
    def prepare(self,channel):return self._desktop.prepare(channel)
    def export(self,channel):return self._desktop.export(channel)
    def profiles(self):return self._desktop.profiles()
    def save_profile(self,name):return self._desktop.save_profile(name)
    def load_profile(self,name):return self._desktop.load_profile(name)
    def refresh_devices(self):return self._desktop.refresh_devices()
    def show_overlay(self,channel):return self._desktop.show_overlay(channel)
    def window_action(self,action):return self._desktop.window_action(action)
    def error_message(self,message):return self._desktop.error_message(message)

def launch():
    import webview,msvcrt
    ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID('Voxora.Local.1')
    lock=open(runtime.ROOT/'application.lock','a+b');lock.seek(0);lock.write(b'0');lock.flush();lock.seek(0)
    try:msvcrt.locking(lock.fileno(),msvcrt.LK_NBLCK,1)
    except OSError:ctypes.windll.user32.MessageBoxW(0,'Voxora est déjà ouvert.','Voxora',64);return
    api=Desktop()
    html=(runtime.ROOT/'dashboard.html').read_text('utf-8').replace('/*INLINE_CSS*/',(runtime.ROOT/'dashboard.css').read_text('utf-8')).replace('/*INLINE_JS*/',(runtime.ROOT/'dashboard.js').read_text('utf-8'))
    width=min(1560,ctypes.windll.user32.GetSystemMetrics(0)-70);height=min(980,ctypes.windll.user32.GetSystemMetrics(1)-90)
    api.window=webview.create_window('Voxora',html=html,js_api=Bridge(api),width=width,height=height,x=30,y=25,min_size=(1100,720),frameless=True,easy_drag=False,shadow=True,background_color='#10111b')
    api.window.events.closed+=api.shutdown
    webview.settings['ALLOW_DOWNLOADS']=False;webview.settings['OPEN_EXTERNAL_LINKS_IN_BROWSER']=False
    webview.start(gui='edgechromium',private_mode=True,storage_path=str(runtime.ROOT/'webview-cache'),icon=str(runtime.ROOT/'icon.ico'))

if __name__=='__main__':
    import traceback
    try:launch()
    except Exception:
        (runtime.ROOT/'erreur-demarrage.txt').write_text(traceback.format_exc(),'utf-8');raise
