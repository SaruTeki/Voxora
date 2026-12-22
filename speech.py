"""Local text-to-speech: downloadable Piper voices plus Windows desktop and OneCore voices."""
import base64, ctypes, io, json, queue, subprocess, threading, time, wave
import voice_manager

try:
    import winreg
except ImportError:
    winreg = None

_SPEECH_ASSEMBLY = "System.Speech, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35"
_ONECORE_KEY = r'SOFTWARE\Microsoft\Speech_OneCore\Voices\Tokens'
_ONECORE_SCRIPT = r'''
$ErrorActionPreference = 'Stop'
$enc = New-Object System.Text.UTF8Encoding($false)
[Console]::InputEncoding = $enc
[Console]::OutputEncoding = $enc
$voice = New-Object -ComObject SAPI.SpVoice
$cat = New-Object -ComObject SAPI.SpObjectTokenCategory
$cat.SetID('HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices', $false)
$map = @{}
foreach($t in @($cat.EnumerateTokens())){ $map[[string]$t.GetAttribute('Name')] = $t }
[Console]::Out.WriteLine('READY')
[Console]::Out.Flush()
while($true){
  $line = [Console]::In.ReadLine()
  if($null -eq $line -or $line -eq 'QUIT'){ break }
  try{
    $cmd = $line | ConvertFrom-Json
    $name = [string]$cmd.voice
    if($name -and $map.ContainsKey($name)){ $voice.Voice = $map[$name] }
    elseif($name){ throw "Voix introuvable : $name" }
    $voice.Rate = [int]$cmd.rate
    $voice.Volume = [int]$cmd.volume
    $voice.Speak([string]$cmd.text, 0) | Out-Null
    [Console]::Out.WriteLine('DONE')
  }catch{
    [Console]::Out.WriteLine('ERR ' + (($_.Exception.Message) -replace '[\r\n]+',' '))
  }
  [Console]::Out.Flush()
}
'''
_ONECORE_COMMAND = ['powershell.exe', '-NoProfile', '-NonInteractive', '-STA', '-ExecutionPolicy', 'Bypass', '-EncodedCommand',
                    base64.b64encode(_ONECORE_SCRIPT.encode('utf-16-le')).decode('ascii')]
# OneCore voices are cached at startup; a newly installed Windows voice is listed after the next launch.
_ONECORE_CACHE = None


def _synthesizer_class():
    import clr
    try:
        clr.AddReference(_SPEECH_ASSEMBLY)
    except Exception:
        clr.AddReference('System.Speech')
    from System.Speech.Synthesis import SpeechSynthesizer
    return SpeechSynthesizer


def _locale_name(langid):
    try:
        buffer = ctypes.create_unicode_buffer(85)
        if ctypes.windll.kernel32.LCIDToLocaleName(int(langid), buffer, len(buffer), 0):
            return buffer.value
    except Exception:
        pass
    return ''


def _voice_base(name):
    name = str(name or '').strip().lower()
    return name[:-7].strip() if name.endswith(' desktop') else name


def _onecore_voices():
    """Return Windows voices installed in the OneCore category (Julie, Paul, …)."""
    global _ONECORE_CACHE
    if _ONECORE_CACHE is not None:
        return [dict(item) for item in _ONECORE_CACHE]
    voices = []
    if winreg is not None:
        try:
            with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, _ONECORE_KEY) as root:
                index = 0
                while True:
                    try:
                        key_name = winreg.EnumKey(root, index)
                        index += 1
                    except OSError:
                        break
                    try:
                        with winreg.OpenKey(root, key_name + r'\Attributes') as attrs:
                            name = str(winreg.QueryValueEx(attrs, 'Name')[0]).strip()
                            raw = winreg.QueryValueEx(attrs, 'Language')[0]
                            language = int(str(raw), 16) if isinstance(raw, str) else int(raw)
                            culture = _locale_name(language)
                            if name and culture and all(item['name'] != name for item in voices):
                                voices.append(dict(name=name, culture=culture, engine='onecore'))
                    except (OSError, ValueError, TypeError):
                        continue
        except OSError:
            pass
    _ONECORE_CACHE = voices
    return [dict(item) for item in _ONECORE_CACHE]


def list_voices():
    """Return enabled desktop voices plus installed OneCore voices without duplicates."""
    voices = []
    try:
        synth = _synthesizer_class()()
    except Exception:
        synth = None
    if synth is not None:
        try:
            for voice in synth.GetInstalledVoices():
                try:
                    if not voice.Enabled:
                        continue
                    info = voice.VoiceInfo
                    name = str(info.Name)
                    if name and all(item['name'] != name for item in voices):
                        voices.append(dict(name=name, culture=str(info.Culture.Name), engine='desktop'))
                except Exception:
                    continue
        except Exception:
            pass
        finally:
            try:
                synth.Dispose()
            except Exception:
                pass
    seen = {item['name'].lower() for item in voices}
    bases = {_voice_base(item['name']) for item in voices}
    for item in _onecore_voices():
        base = _voice_base(item['name'])
        if item['name'].lower() in seen or base in bases:
            continue
        voices.append(dict(name=item['name'], culture=item['culture'], engine='onecore'))
        seen.add(item['name'].lower())
        bases.add(base)
    return voices


TEST_SAMPLES = {
    'fr': "Bonjour, ceci est un test de la voix de Voxora.",
    'en': "Hello, this is a test of the Voxora voice.",
    'de': "Hallo, dies ist ein Test der Voxora-Stimme.",
    'es': "Hola, esta es una prueba de la voz de Voxora.",
    'it': "Ciao, questo è un test della voce di Voxora.",
    'pt': "Olá, este é um teste da voz do Voxora.",
    'nl': "Hallo, dit is een test van de Voxora-stem.",
    'pl': "Cześć, to jest test głosu Voxora.",
    'ru': "Привет, это проверка голоса Voxora.",
    'uk': "Привіт, це перевірка голосу Voxora.",
    'ar': "مرحباً، هذا اختبار لصوت فوكسورا.",
    'zh': "你好，这是 Voxora 语音的测试。",
    'ja': "こんにちは。これは Voxora の音声テストです。",
    'ko': "안녕하세요. Voxora 음성 테스트입니다.",
    'tr': "Merhaba, bu Voxora sesinin bir testidir.",
    'hi': "नमस्ते, यह Voxora आवाज़ का परीक्षण है।",
    'cs': "Dobrý den, toto je test hlasu Voxora.",
    'sv': "Hej, detta är ett test av Voxora-rösten.",
    'fi': "Hei, tämä on Voxora-äänen testi.",
    'da': "Hej, dette er en test af Voxora-stemmen.",
    'el': "Γεια σας, αυτή είναι μια δοκιμή της φωνής Voxora.",
    'ro': "Bună, acesta este un test al vocii Voxora.",
    'hu': "Helló, ez a Voxora hangjának tesztje.",
    'id': "Halo, ini adalah tes suara Voxora.",
    'vi': "Xin chào, đây là bài kiểm tra giọng nói Voxora.",
}


def test_sample(language):
    return TEST_SAMPLES.get(language, TEST_SAMPLES['en'])


class _OneCoreVoice:
    """Owns the lazy PowerShell/SAPI helper used for OneCore voices (Julie, Paul, …)."""

    START_TIMEOUT = 5.0

    def __init__(self):
        self.lock = threading.RLock()
        self.proc = None
        self.closed = False
        self._lines = None

    @staticmethod
    def _read_lines(proc, lines):
        try:
            while True:
                raw = proc.stdout.readline()
                if not raw:
                    break
                text = raw.decode('utf-8', 'replace').strip()
                if text:
                    lines.put(text)
        except Exception:
            pass
        finally:
            try:
                proc.stdout.close()
            except Exception:
                pass
            lines.put(None)

    @staticmethod
    def _terminate(proc):
        if proc is None:
            return
        try:
            if proc.poll() is None:
                proc.kill()
        except Exception:
            pass
        try:
            proc.wait(timeout=1)
        except Exception:
            pass
        try:
            if proc.stdin is not None:
                proc.stdin.close()
        except Exception:
            pass

    def _clear(self, proc=None):
        with self.lock:
            if proc is None or self.proc is proc:
                current = self.proc
                self.proc = None
                self._lines = None
                return current
            return None

    def stop(self):
        proc = self._clear()
        self._terminate(proc)

    def close(self):
        with self.lock:
            self.closed = True
        self.stop()

    def start(self):
        with self.lock:
            if self.closed:
                raise RuntimeError('La voix Windows a été interrompue.')
            current = self.proc
            lines = self._lines
            if current is not None and lines is not None and current.poll() is None:
                return
        self.stop()
        creation_flags = getattr(subprocess, 'CREATE_NO_WINDOW', 0)
        try:
            proc = subprocess.Popen(_ONECORE_COMMAND, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                    stderr=subprocess.DEVNULL, creationflags=creation_flags)
        except Exception as error:
            raise RuntimeError('La voix Windows n’a pas pu démarrer.') from error
        lines = queue.Queue()
        threading.Thread(target=self._read_lines, args=(proc, lines), daemon=True).start()
        with self.lock:
            cancelled = self.closed
            if not cancelled:
                self.proc = proc
                self._lines = lines
        if cancelled:
            self._terminate(proc)
            raise RuntimeError('La voix Windows a été interrompue.')
        try:
            ready = lines.get(timeout=self.START_TIMEOUT)
        except queue.Empty:
            self.stop()
            raise RuntimeError('La voix Windows n’a pas démarré à temps.')
        if ready != 'READY':
            self.stop()
            if ready is None:
                raise RuntimeError('La voix Windows a été interrompue.')
            raise RuntimeError('La voix Windows n’a pas pu démarrer.')

    def request(self, payload, timeout):
        with self.lock:
            proc = self.proc
            lines = self._lines
        if proc is None or lines is None or proc.poll() is not None:
            raise RuntimeError('La voix Windows a été interrompue.')
        try:
            if proc.stdin is None:
                raise RuntimeError('La voix Windows a été interrompue.')
            proc.stdin.write((payload + '\n').encode('utf-8'))
            proc.stdin.flush()
        except Exception as error:
            self.stop()
            raise RuntimeError('La voix Windows a été interrompue.') from error
        try:
            line = lines.get(timeout=timeout)
        except queue.Empty:
            self.stop()
            raise RuntimeError('La voix Windows ne répond pas.')
        if line is None:
            self.stop()
            raise RuntimeError('La voix Windows a été interrompue.')
        if line == 'DONE':
            return True
        if line.startswith('ERR '):
            raise RuntimeError(line[4:].strip() or 'La voix Windows n’a pas pu lire le texte.')
        self.stop()
        raise RuntimeError('La voix Windows a été interrompue.')


class Speaker:
    """Speaks phrases in order on one worker thread. Idle only after the audio tail."""

    TAIL_SECONDS = 0.6

    def __init__(self):
        self.queue = queue.Queue()
        self.lock = threading.RLock()
        self.thread = None
        self.synth = None
        self.onecore = _OneCoreVoice()
        self.pending = 0
        self.generation = 0
        self.tail_until = 0.0
        self.closed = False
        self.error = None
        self.spoken = 0
        self.voice = None

    def _ensure_thread(self):
        with self.lock:
            if self.thread is not None and self.thread.is_alive():
                return
            if self.closed:
                return
            if self.thread is not None:
                self.pending = 0
                self.tail_until = time.monotonic() + self.TAIL_SECONDS
            self.thread = threading.Thread(target=self._run, daemon=True)
            self.thread.start()

    def speak(self, text, voice='', language='', rate=0, volume=100):
        text = ' '.join(str(text or '').split())
        if not text or self.closed:
            return False
        try:
            rate = max(-4, min(4, int(round(float(rate)))))
        except (TypeError, ValueError):
            rate = 0
        try:
            volume = max(0, min(100, int(round(float(volume)))))
        except (TypeError, ValueError):
            volume = 100
        self._ensure_thread()
        item = dict(text=text, voice=str(voice or ''), language=str(language or '').lower().split('-')[0], rate=rate, volume=volume)
        with self.lock:
            if self.closed:
                return False
            self.pending += 1
            self.queue.put(item)
        return True

    def cancel_queue(self):
        with self.lock:
            while True:
                try:
                    self.queue.get_nowait()
                except queue.Empty:
                    break
                self.pending = max(0, self.pending - 1)
            if self.pending == 0:
                self.tail_until = time.monotonic() + self.TAIL_SECONDS

    def _interrupt(self):
        with self.lock:
            self.generation += 1
            synth = self.synth
            onecore = self.onecore
        if synth is not None:
            try:
                synth.SpeakAsyncCancelAll()
            except Exception:
                pass
        onecore.stop()

    def stop(self):
        """Drop waiting phrases and stop the phrase that is currently playing."""
        self.cancel_queue()
        self._interrupt()

    def busy(self):
        with self.lock:
            return self.pending > 0 or time.monotonic() < self.tail_until

    def close(self):
        with self.lock:
            if self.closed:
                return
            self.closed = True
            self.pending = 0
            self.tail_until = 0.0
        while True:
            try:
                self.queue.get_nowait()
            except queue.Empty:
                break
        self._interrupt()
        self.onecore.close()
        self.queue.put(None)
        thread = self.thread
        if thread is not None and thread.is_alive():
            thread.join(timeout=4)
        self.onecore.close()

    @staticmethod
    def _desktop_voices(synth):
        voices = []
        default_voice = ''
        if synth is None:
            return voices, default_voice
        try:
            for voice in synth.GetInstalledVoices():
                if voice.Enabled:
                    voices.append((str(voice.VoiceInfo.Name), str(voice.VoiceInfo.Culture.Name).lower()))
            default_voice = str(synth.Voice.Name)
        except Exception:
            voices = []
            default_voice = ''
        return voices, default_voice

    @staticmethod
    def _resolve_voice(desktop, onecore, requested, language, default_voice, piper_installed=()):
        requested = str(requested or '')
        if requested.startswith('piper:') and requested[6:] in piper_installed:
            return 'piper', requested[6:]
        if requested and not requested.startswith('piper:') and any(name == requested for name, _ in desktop):
            return 'desktop', requested
        if requested and not requested.startswith('piper:') and any(item['name'] == requested for item in onecore):
            return 'onecore', requested
        if language and language != 'auto':
            preferred = voice_manager.preferred_for_language(language)
            if preferred:
                return 'piper', preferred
            for name, culture in desktop:
                if culture == language or culture.startswith(language + '-'):
                    return 'desktop', name
            for item in onecore:
                culture = str(item.get('culture') or '').lower()
                if culture == language or culture.startswith(language + '-'):
                    return 'onecore', item['name']
        if default_voice:
            return 'desktop', default_voice
        if onecore:
            return 'onecore', onecore[0]['name']
        if piper_installed:
            return 'piper', piper_installed[0]
        return 'desktop', ''

    @staticmethod
    def _speak_onecore(onecore, item, voice, generation, is_cancelled):
        payload = json.dumps(dict(text=item['text'], voice=voice, rate=int(item['rate']), volume=int(item['volume'])), ensure_ascii=False)
        timeout = min(120.0, max(30.0, len(item['text']) * 0.6))
        try:
            onecore.start()
            if is_cancelled(generation):
                onecore.stop()
                return False
            onecore.request(payload, timeout)
            return True
        except Exception:
            if is_cancelled(generation):
                onecore.stop()
                return False
            raise

    @staticmethod
    def _speak_piper(pyaudio, wav_bytes, generation, is_cancelled):
        import pyaudiowpatch as pa
        with wave.open(io.BytesIO(wav_bytes), 'rb') as reader:
            channels = reader.getnchannels()
            width = reader.getsampwidth()
            rate = reader.getframerate()
            if width != 2 or channels < 1 or rate <= 0:
                raise RuntimeError('Format audio de voix non pris en charge.')
            frames = reader.readframes(reader.getnframes())
        if not frames:
            return False
        stream = pyaudio.open(format=pa.paInt16, channels=channels, rate=rate, output=True, frames_per_buffer=1024)
        try:
            frame_bytes = channels * width
            step = 1024 * frame_bytes
            for offset in range(0, len(frames), step):
                if is_cancelled(generation):
                    return False
                block = frames[offset:offset + step]
                if len(block) % frame_bytes:
                    block += b'\x00' * (frame_bytes - len(block) % frame_bytes)
                stream.write(block)
            if is_cancelled(generation):
                return False
            # Let the last buffered words play before the stream stops.
            stream.write(b'\x00' * step)
            return not is_cancelled(generation)
        finally:
            try:
                stream.stop_stream()
            except Exception:
                pass
            try:
                stream.close()
            except Exception:
                pass

    def _run(self):
        synth = None
        selected = ''
        pyaudio = None
        piper_loaded_id = ''
        piper_loaded = None
        try:
            onecore_voices = _onecore_voices()
            try:
                synth = _synthesizer_class()()
            except Exception:
                synth = None
            desktop_voices, default_voice = self._desktop_voices(synth)
            if synth is not None:
                selected = default_voice
                with self.lock:
                    self.synth = synth
                    self.voice = selected
            while True:
                item = self.queue.get()
                if item is None or self.closed:
                    break
                with self.lock:
                    generation = self.generation
                try:
                    def cancelled(gen):
                        with self.lock:
                            return self.closed or gen != self.generation
                    engine, voice_name = self._resolve_voice(desktop_voices, onecore_voices, item['voice'], item['language'], default_voice, voice_manager.installed_ids())
                    if engine == 'piper':
                        if not cancelled(generation):
                            if voice_name != piper_loaded_id:
                                piper_loaded = voice_manager.load_voice(voice_name)
                                piper_loaded_id = voice_name
                            wav_bytes = voice_manager.synthesize_wav(piper_loaded, item['text'], item['rate'], item['volume'])
                            if not cancelled(generation):
                                if pyaudio is None:
                                    import pyaudiowpatch as pa
                                    pyaudio = pa.PyAudio()
                                if self._speak_piper(pyaudio, wav_bytes, generation, cancelled):
                                    with self.lock:
                                        self.voice = 'piper:' + voice_name
                                        self.spoken += 1
                                        self.error = None
                    elif engine == 'onecore':
                        if self._speak_onecore(self.onecore, item, voice_name, generation, cancelled):
                            with self.lock:
                                self.voice = voice_name
                                self.spoken += 1
                                self.error = None
                    else:
                        if synth is None or not voice_name:
                            raise RuntimeError('Aucune voix Windows disponible.')
                        if voice_name != selected:
                            try:
                                synth.SelectVoice(voice_name)
                                selected = str(synth.Voice.Name)
                            except Exception:
                                if selected:
                                    try:
                                        synth.SelectVoice(selected)
                                    except Exception:
                                        pass
                                else:
                                    raise
                        synth.Rate = int(item['rate'])
                        synth.Volume = int(item['volume'])
                        with self.lock:
                            if generation != self.generation or self.closed:
                                continue
                            self.voice = selected
                        synth.Speak(item['text'])
                        with self.lock:
                            self.spoken += 1
                            self.error = None
                except Exception as error:
                    with self.lock:
                        was_cancelled = generation != self.generation or self.closed
                        if not was_cancelled:
                            self.error = str(error) or 'La voix n’a pas pu lire le texte.'
                finally:
                    with self.lock:
                        self.pending = max(0, self.pending - 1)
                        if self.pending == 0:
                            self.tail_until = time.monotonic() + self.TAIL_SECONDS
        except Exception as error:
            with self.lock:
                self.error = str(error)
                self.pending = 0
                self.tail_until = 0.0
        finally:
            with self.lock:
                if self.synth is synth:
                    self.synth = None
            if synth is not None:
                try:
                    synth.Dispose()
                except Exception:
                    pass
            if pyaudio is not None:
                try:
                    pyaudio.terminate()
                except Exception:
                    pass
            piper_loaded = None
            self.onecore.stop()
