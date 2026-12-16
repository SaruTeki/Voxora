import runtime
import json, queue, threading, time, traceback
import tkinter as tk
from tkinter import ttk, messagebox, colorchooser, filedialog
import numpy as np
import pyaudiowpatch as pa
from scipy.signal import resample_poly
from math import gcd

LANGS = {'Automatique':'auto','Allemand':'de','Français':'fr','Anglais':'en','Espagnol':'es','Italien':'it','Portugais':'pt','Néerlandais':'nl','Polonais':'pl','Russe':'ru','Ukrainien':'uk','Arabe':'ar','Chinois':'zh','Japonais':'ja','Coréen':'ko','Turc':'tr','Hindi':'hi','Tchèque':'cs','Suédois':'sv','Finnois':'fi','Danois':'da','Grec':'el','Roumain':'ro','Hongrois':'hu','Indonésien':'id','Vietnamien':'vi'}
DEFAULT = dict(source='Allemand', target='Français', model='small', device='cuda', seconds=1.2, threshold=0.004, font=25, opacity=0.9, original=True, color='#ffffff', device_name='', overlay_geometry='1000x190+150+650')

class App:
    def dialog(self,kind,title,body):
        t=getattr(self,'t',lambda text:text)
        getattr(messagebox,kind)(t(title),t(body),parent=self.root)

    def load_model(self,size,device):
        key=(size,device)
        if getattr(self,'_loaded_model_key',None)!=key:
            self._loaded_model=None
            self._loaded_model_key=None
            self._loaded_model=runtime.whisper_model(size,device,True)
            self._loaded_model_key=key
        return self._loaded_model

    def __init__(self):
        self.root=tk.Tk(); self.root.title('Sous-titres locaux • Multilingue'); self.root.geometry('820x740')
        self.cfg=DEFAULT.copy()
        try: self.cfg.update(json.loads((runtime.ROOT/'settings.json').read_text('utf-8')))
        except (OSError,ValueError): pass
        self.events=queue.Queue(); self.stop=threading.Event(); self.worker=None; self.history=[]; self.busy=False
        self.vars={k: (tk.BooleanVar(value=v) if isinstance(v,bool) else tk.StringVar(value=str(v))) for k,v in self.cfg.items()}
        self.status=tk.StringVar(value='Prêt. Choisissez les langues puis Démarrer.'); self.level=tk.DoubleVar()
        self.audio=pa.PyAudio(); self.devices=list(self.audio.get_loopback_device_info_generator())
        self.names=[d['name'] for d in self.devices]
        if self.cfg['device_name'] not in self.names:
            try: default=self.audio.get_default_wasapi_loopback()['name']
            except Exception: default=self.names[0] if self.names else ''
            self.vars['device_name'].set(default)
        f=ttk.Frame(self.root,padding=18); f.pack(fill='both',expand=True)
        ttk.Label(f,text='Sous-titres locaux',font=('Segoe UI',22,'bold')).pack(anchor='w')
        ttk.Label(f,text='Reconnaissance Whisper • Traduction Argos • Aucun compte ni API').pack(anchor='w',pady=(0,12))
        form=ttk.Frame(f); form.pack(fill='x'); form.columnconfigure(1,weight=1)
        def combo(row,label,key,values):
            ttk.Label(form,text=label).grid(row=row,column=0,sticky='w',pady=5)
            ttk.Combobox(form,textvariable=self.vars[key],values=values,state='readonly').grid(row=row,column=1,sticky='ew',padx=12)
        combo(0,'Langue parlée','source',list(LANGS)); combo(1,'Traduire vers','target',list(LANGS)[1:])
        combo(2,'Sortie audio de Discord','device_name',self.names)
        combo(3,'Modèle vocal','model',['tiny','base','small','medium','large-v3','turbo'])
        combo(4,'Calcul','device',['cuda','cpu'])
        for row,label,key,lo,hi,inc in [(5,'Intervalle des sous-titres','seconds',0.6,4,0.2),(6,'Seuil de silence','threshold',0.0001,0.1,0.001),(7,'Taille des sous-titres','font',12,60,1),(8,'Opacité (0.2 à 1)','opacity',0.2,1,0.05)]:
            ttk.Label(form,text=label).grid(row=row,column=0,sticky='w',pady=5)
            ttk.Spinbox(form,textvariable=self.vars[key],from_=lo,to=hi,increment=inc,width=12).grid(row=row,column=1,sticky='w',padx=12)
        ttk.Checkbutton(f,text='Afficher aussi le texte original',variable=self.vars['original'],command=self.style_overlay).pack(anchor='w',pady=6)
        buttons=ttk.Frame(f); buttons.pack(fill='x',pady=7)
        for label,fn in [('Démarrer',self.start),('Arrêter',self.stop.set),('Préparer les modèles',self.prepare),('Overlay',self.show_overlay),('Couleur',self.color),('Exporter',self.export)]:
            ttk.Button(buttons,text=label,command=fn).pack(side='left',padx=2)
        ttk.Label(f,textvariable=self.status,wraplength=760).pack(fill='x',pady=5)
        ttk.Progressbar(f,variable=self.level,maximum=0.1).pack(fill='x')
        self.text=tk.Text(f,height=9,wrap='word',font=('Segoe UI',11)); self.text.pack(fill='both',expand=True,pady=9)
        ttk.Label(f,text='Capture toute la sortie choisie, sans enregistrer le son. Jeux : utiliser le mode fenêtré sans bordure.',wraplength=760).pack(anchor='w')
        self.overlay=None; self.show_overlay(); self.root.after(100,self.poll); self.root.protocol('WM_DELETE_WINDOW',self.close)

    def settings(self):
        c={k:v.get() for k,v in self.vars.items()}
        for k in ['seconds','threshold','opacity']: c[k]=float(c[k])
        c['font']=int(c['font'])
        if not 0.6<=c['seconds']<=4 or not 0.0001<=c['threshold']<=0.1 or not 0.2<=c['opacity']<=1 or not 12<=c['font']<=60: raise ValueError('Réglages hors limites.')
        if self.overlay and self.overlay.winfo_exists(): c['overlay_geometry']=self.overlay.geometry()
        (runtime.ROOT/'settings.json').write_text(json.dumps(c,ensure_ascii=False,indent=2),'utf-8'); return c

    def show_overlay(self):
        if self.overlay and self.overlay.winfo_exists(): self.overlay.deiconify(); self.style_overlay(); return
        self.overlay=tk.Toplevel(self.root); self.overlay.title('Sous-titres • Déplacer et redimensionner')
        self.overlay.geometry(self.cfg['overlay_geometry']); self.overlay.configure(bg='#141820'); self.overlay.attributes('-topmost',True)
        self.subtitle=tk.Label(self.overlay,text='Les traductions apparaîtront ici',bg='#141820',fg='white',wraplength=950)
        self.subtitle.pack(fill='both',expand=True,padx=18,pady=10)
        self.overlay.bind('<Configure>',lambda e:self.subtitle.configure(wraplength=max(200,self.overlay.winfo_width()-40)))
        self.overlay.protocol('WM_DELETE_WINDOW',self.overlay.withdraw); self.style_overlay()

    def style_overlay(self):
        if self.overlay:
            try: self.overlay.attributes('-alpha',float(self.vars['opacity'].get())); self.subtitle.configure(font=('Segoe UI',int(self.vars['font'].get()),'bold'),fg=self.vars['color'].get())
            except (ValueError,tk.TclError): pass

    def color(self):
        c=colorchooser.askcolor(self.vars['color'].get())[1]
        if c:self.vars['color'].set(c);self.style_overlay()

    def prepare(self):
        if self.busy or (self.worker and self.worker.is_alive()): self.dialog('showinfo','En cours','Arrêtez la capture et attendez la fin du traitement.'); return
        try: c=self.settings()
        except Exception as e: self.dialog('showerror','Réglages',str(e));return
        if LANGS[c['source']]=='auto': self.dialog('showinfo','Modèles','Choisissez une langue source pour télécharger sa traduction. Vous pourrez ensuite revenir à Automatique.');return
        self.busy=True
        def task():
            try:
                self.events.put(('status','Téléchargement du modèle vocal…'))
                runtime.whisper_model(c['model'],c['device'],False)
                runtime.install_languages(LANGS[c['source']],LANGS[c['target']],lambda s:self.events.put(('status',s)))
                runtime.translate('Hallo Welt.',LANGS[c['source']],LANGS[c['target']])
                self.events.put(('status','Modèles prêts pour une utilisation hors ligne.'))
            except Exception as e:self.events.put(('error',str(e)))
            finally:self.events.put(('prepared',None))
        threading.Thread(target=task,daemon=True).start()

    def start(self):
        if self.busy or (self.worker and self.worker.is_alive()):return
        try:
            c=self.settings(); device=next((d.copy() for d in self.devices if d['name']==c['device_name']),None)
            if device is None:raise ValueError('Aucun périphérique audio disponible.')
        except Exception as e:self.dialog('showerror','Réglages',str(e));return
        self.style_overlay();self.stop.clear(); self.worker=threading.Thread(target=self.run,args=(c,device),daemon=True);self.worker.start()

    def run(self,c,device):
        from streaming import SpeechBuffer,LatestChunks
        from recognition import accept_segment,clean_text
        audio_queue=LatestChunks();stop=self.stop
        def capture():
            stream=None
            try:
                rate=int(device['defaultSampleRate']);channels=int(device['maxInputChannels'])
                holder=getattr(self,'threshold_holder',None)
                buffer=SpeechBuffer(rate,interval=c['seconds'],threshold=holder[0] if holder is not None else c['threshold'])
                self._buffer=buffer
                silence=np.zeros(1024,np.float32)
                stream=self.audio.open(format=pa.paFloat32,channels=channels,rate=rate,input=True,input_device_index=device['index'],frames_per_buffer=1024)
                last_level=0.0
                while not stop.is_set():
                    # A loopback device sends nothing while the output is silent; never block on read.
                    if stream.get_read_available()<1024:
                        now=time.monotonic()
                        if buffer.active:
                            # Feed silence while idle so a finished utterance is finalized promptly.
                            for chunk in buffer.feed(silence,now):audio_queue.put((chunk,rate))
                        if now-last_level>.1:self.events.put(('level',0.0));last_level=now
                        time.sleep(.02);continue
                    data=np.frombuffer(stream.read(1024,exception_on_overflow=False),np.float32).reshape(-1,channels).mean(axis=1)
                    self.events.put(('level',float(np.sqrt(np.mean(data**2)))))
                    for chunk in buffer.feed(data,time.monotonic()):audio_queue.put((chunk,rate))
            except Exception as e:
                if not stop.is_set():self.events.put(('error','Capture : '+str(e)))
                stop.set()
            finally:
                self._buffer=None
                if stream:
                    try:stream.close()
                    except Exception:pass
        capture_thread=None
        source=LANGS[c['source']];target=LANGS[c['target']]
        vad=dict(threshold=0.35,neg_threshold=0.2,min_speech_duration_ms=80,min_silence_duration_ms=200,speech_pad_ms=100)
        def decode(audio,language,preview,vad_filter,beam):
            # Use the VAD for previews as well: short noisy game audio otherwise turns
            # into hallucinated lines and makes language detection unreliable.
            segments,info=model.transcribe(audio,language=language,beam_size=beam,temperature=0,
                vad_filter=vad_filter,vad_parameters=dict(vad) if vad_filter else None,condition_on_previous_text=False)
            accepted=[];seen=False
            for segment in segments:
                if stop.is_set():return None,info,seen
                seen=True
                if accept_segment(segment,preview):accepted.append(segment.text.strip())
            return clean_text(' '.join(accepted)),info,seen
        def transcribe_locked(audio,language,preview):
            text,info,seen=decode(audio,language,preview,True,1 if preview else 3)
            if text is None:return '',info
            if text or preview or seen:return text,info
            # Only retry without the VAD when it found no speech at all. If it returned a
            # segment rejected as hallucinated, retrying without it would bring noise back.
            if stop.is_set():return '',info
            text,info,_=decode(audio,language,preview,False,3)
            return (text or ''),info
        def transcribe(audio,language,preview):
            # Wait for the shared model lock, but leave at once when Stop is pressed.
            while not stop.is_set():
                if runtime.MODEL_LOCK.acquire(timeout=0.1):break
            else:return '',None
            try:
                if stop.is_set():return '',None
                return transcribe_locked(audio,language,preview)
            finally:
                runtime.MODEL_LOCK.release()
        try:
            if stop.is_set():return
            self.events.put(('status','Chargement du modèle local…'))
            model=self.load_model(c['model'],c['device'])
            if stop.is_set():return
            self.events.put(('status','Préparation de la traduction locale…'))
            runtime.warm_translations(source,target)
            if stop.is_set():return
            # Initialize GPU kernels before we announce that listening is ready.
            allowed=runtime.supported_sources(target)
            if stop.is_set():return
            acquired=False
            while not stop.is_set():
                if runtime.MODEL_LOCK.acquire(timeout=0.1):acquired=True;break
            if acquired:
                try:
                    if not stop.is_set():
                        list(model.transcribe(np.zeros(16000,np.float32),language='en',beam_size=1,condition_on_previous_text=False)[0])
                finally:
                    runtime.MODEL_LOCK.release()
            if stop.is_set():return
            capture_thread=threading.Thread(target=capture,daemon=True);capture_thread.start()
            self.events.put(('status','Écoute active • '+device['name']))
            utterance=None;detected=None;previous_text=None;last_result=None;last_final=None
            while not stop.is_set():
                try:chunk,rate=audio_queue.get(timeout=0.1)
                except queue.Empty:continue
                if chunk.utterance!=utterance:
                    if last_result and last_final!=utterance:
                        self._displayed_result=last_result
                        self.events.put(('subtitle',last_result));last_final=utterance
                    utterance=chunk.utterance;detected=None;previous_text=None;last_result=None
                divisor=gcd(rate,16000)
                audio=resample_poly(chunk.audio,16000//divisor,rate//divisor).astype(np.float32)
                started=time.monotonic()
                preview=not chunk.final
                language=source if source!='auto' else detected
                original,info=transcribe(audio,language,preview)
                if stop.is_set():break
                if preview and audio_queue.has_newer(chunk):continue
                if not original:
                    if chunk.final and last_result and last_final!=utterance:
                        # The final pass can reject a short utterance already transcribed in preview.
                        self._displayed_result=last_result
                        self.events.put(('subtitle',last_result));last_final=utterance
                    continue
                if source=='auto':
                    lang=getattr(info,'language',None) or ''
                    probability=float(getattr(info,'language_probability',0) or 0)
                    if lang not in allowed or probability<(.75 if preview else .45):
                        # A short/noisy phrase can be detected as an unexpected language.
                        # Wait for the next preview instead of stopping both channels.
                        self.events.put(('notice','Langue incertaine : passage ignoré, écoute maintenue.'))
                        continue
                    if probability>=.75:detected=lang
                    translate_from=detected or lang
                    if translate_from not in allowed:translate_from=lang
                else:
                    translate_from=source;lang=source
                if original==previous_text and last_result:
                    result=last_result
                else:
                    try:translated=clean_text(runtime.translate(original,translate_from,target))
                    except Exception:
                        self.events.put(('notice','Traduction momentanément indisponible. Écoute maintenue.'));continue
                    if not translated:continue
                    result=(original,translated,translate_from,round(time.monotonic()-started,2))
                    previous_text=original;last_result=result
                if stop.is_set():break
                if preview and result==getattr(self,'_displayed_result',None):continue
                self._displayed_result=result
                self.events.put(('subtitle' if chunk.final else 'partial',result))
                if chunk.final:last_final=utterance
        except Exception as e:
            if not stop.is_set():self.events.put(('error',str(e)))
        finally:
            stop.set()
            if capture_thread:capture_thread.join(timeout=3)
            self.events.put(('status','Microphone arrêté.' if getattr(self,'channel','discord')=='microphone' else 'Capture arrêtée.'))

    def poll(self):
        for _ in range(100):
            try:kind,value=self.events.get_nowait()
            except queue.Empty:break
            if kind=='status':self.status.set(value)
            elif kind=='level':self.level.set(value)
            elif kind=='prepared':self.busy=False
            elif kind=='microphone':self.handle_microphone_event(value)
            elif kind=='notice':
                self.status.set(value)
            elif kind=='error':
                t=getattr(self,'t',lambda text:text)
                text=getattr(self,'error_text',lambda message:t(message))(value)
                self.text.insert('end',t('Erreur').upper()+' : '+text+'\n');self.dialog('showerror','Sous-titres locaux',value)
            elif kind=='partial':
                self.display_subtitle(value[0],value[1])
            elif kind in ('subtitle','commit'):
                original,translated,lang,elapsed=value
                self.history.append(dict(time=time.strftime('%H:%M:%S'),channel='discord',source=lang,original=original,translation=translated))
                self.text.insert('end',f'[{lang} • {elapsed}s] {original}\n→ {translated}\n\n');self.text.see('end')
                if kind=='subtitle':self.display_subtitle(original,translated)
        self.root.after(40,self.poll)

    def display_subtitle(self,original,translated):
        if self.overlay and self.overlay.winfo_exists():
            same=original.strip().casefold()==translated.strip().casefold()
            self.subtitle.config(text=translated+('\n'+original if self.vars['original'].get() and not same else ''))

    def export(self):
        t=getattr(self,'t',lambda text:text)
        path=filedialog.asksaveasfilename(parent=self.root,title=t('Exporter la session'),defaultextension='.json',filetypes=[(t('Historique JSON'),'*.json')])
        if path:open(path,'w',encoding='utf-8').write(json.dumps(self.history,ensure_ascii=False,indent=2))

    def close(self):
        self.stop.set()
        try:self.settings()
        except Exception:pass
        self.root.destroy()

if __name__=='__main__':
    App().root.mainloop()
