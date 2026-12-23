//! Windows audio: WASAPI loopback capture (Discord output) and microphone capture,
//! mono 16 kHz conversion, voice activity segmentation and level metering.

#![cfg(target_os = "windows")]

use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDevice, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::System::Variant::{VT_BSTR, VT_LPWSTR};

/// COM for worker threads (capture, audio tests): multithreaded apartment.
pub fn init_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

/// COM for the UI thread: apartment threaded, compatible with tao/OleInitialize.
pub fn init_com_ui() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

#[derive(Clone, Debug)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct Devices {
    pub discord: Vec<DeviceInfo>,
    pub microphone: Vec<DeviceInfo>,
    pub default_discord: String,
    pub default_microphone: String,
}

unsafe fn pwstr_to_string_and_free(ptr: windows::core::PWSTR) -> String {
    let text = ptr.to_string().unwrap_or_default();
    CoTaskMemFree(Some(ptr.0 as *const c_void));
    text
}

unsafe fn friendly_name(device: &IMMDevice) -> String {
    let store = match device.OpenPropertyStore(STGM_READ) {
        Ok(store) => store,
        Err(_) => return String::new(),
    };
    let prop = match store.GetValue(&PKEY_Device_FriendlyName) {
        Ok(prop) => prop,
        Err(_) => return String::new(),
    };
    let vt = prop.Anonymous.Anonymous.vt;
    // PROPVARIANT owns its string: read it and let its Drop (PropVariantClear) free it once.
    if vt == VT_LPWSTR {
        let ptr = prop.Anonymous.Anonymous.Anonymous.pwszVal;
        if ptr.0.is_null() {
            return String::new();
        }
        return unsafe { ptr.to_string() }.unwrap_or_default();
    }
    if vt == VT_BSTR {
        let bstr = &*(std::ptr::addr_of!(prop.Anonymous.Anonymous.Anonymous.bstrVal) as *const windows::core::BSTR);
        return bstr.to_string();
    }
    String::new()
}

unsafe fn device_identity(device: &IMMDevice) -> (String, String) {
    let id = device.GetId().map(|p| pwstr_to_string_and_free(p)).unwrap_or_default();
    let name = friendly_name(device);
    (id, name)
}

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

pub fn list_devices() -> Devices {
    let mut devices = Devices::default();
    let Ok(enumerator) = enumerator() else {
        return devices;
    };
    unsafe {
        if let Ok(default) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) {
            let (id, name) = device_identity(&default);
            devices.default_discord = id.clone();
            devices.discord.push(DeviceInfo { id: id.clone(), name: format!("{name} [Loopback]") });
        }
        if let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) {
            if let Ok(count) = collection.GetCount() {
                for index in 0..count {
                    if let Ok(device) = collection.Item(index) {
                        let (id, name) = device_identity(&device);
                        if id.is_empty() || devices.discord.iter().any(|d| d.id == id) {
                            continue;
                        }
                        devices.discord.push(DeviceInfo { id, name: format!("{name} [Loopback]") });
                    }
                }
            }
        }
        if let Ok(default) = enumerator.GetDefaultAudioEndpoint(eCapture, eConsole) {
            let (id, name) = device_identity(&default);
            devices.default_microphone = id.clone();
            devices.microphone.push(DeviceInfo { id: id.clone(), name });
        }
        if let Ok(collection) = enumerator.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) {
            if let Ok(count) = collection.GetCount() {
                for index in 0..count {
                    if let Ok(device) = collection.Item(index) {
                        let (id, name) = device_identity(&device);
                        if id.is_empty() || devices.microphone.iter().any(|d| d.id == id) {
                            continue;
                        }
                        devices.microphone.push(DeviceInfo { id, name });
                    }
                }
            }
        }
    }
    devices
}

pub fn resolve_device(channel: &str, wanted_name: &str) -> Option<DeviceInfo> {
    let devices = list_devices();
    let (list, default_id) = if channel == "microphone" {
        (&devices.microphone, &devices.default_microphone)
    } else {
        (&devices.discord, &devices.default_discord)
    };
    if !wanted_name.is_empty() {
        if let Some(found) = list.iter().find(|d| d.name == wanted_name) {
            return Some(found.clone());
        }
    }
    list.iter()
        .find(|d| !default_id.is_empty() && &d.id == default_id)
        .or_else(|| list.first())
        .cloned()
}

pub struct CaptureStream {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    pub rate: u32,
    channels: usize,
    bits: u16,
    block_align: usize,
    is_float: bool,
}

impl CaptureStream {
    /// Open a shared-mode capture stream. `loopback` captures a render endpoint (all output sound).
    pub fn open(device_id: Option<&str>, loopback: bool) -> Result<Self, String> {
        init_com();
        unsafe {
            let enumerator = enumerator().map_err(|e| format!("WASAPI : {e}"))?;
            let device = match device_id {
                Some(id) if !id.is_empty() => enumerator
                    .GetDevice(&windows::core::HSTRING::from(id))
                    .map_err(|e| format!("Périphérique audio introuvable : {e}"))?,
                _ => {
                    let flow = if loopback { eRender } else { eCapture };
                    enumerator
                        .GetDefaultAudioEndpoint(flow, eConsole)
                        .map_err(|e| format!("Aucun périphérique audio par défaut : {e}"))?
                }
            };
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(|e| format!("WASAPI : {e}"))?;
            let format_ptr = client.GetMixFormat().map_err(|e| format!("Format audio : {e}"))?;
            let format = *format_ptr;
            let rate = format.nSamplesPerSec;
            let channels = format.nChannels.max(1) as usize;
            let bits = format.wBitsPerSample;
            let block_align = format.nBlockAlign.max(1) as usize;
            let is_float = bits == 32 && (format.wFormatTag == 3 || format.wFormatTag == 0xFFFE);
            let flags = if loopback { AUDCLNT_STREAMFLAGS_LOOPBACK } else { 0 };
            // In shared mode a zero buffer duration lets the audio engine choose its own buffer.
            let result = client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 0, 0, format_ptr, None);
            CoTaskMemFree(Some(format_ptr as *const c_void));
            result.map_err(|e| format!("Initialisation audio : {e}"))?;
            let capture: IAudioCaptureClient = client.GetService().map_err(|e| format!("Capture audio : {e}"))?;
            client.Start().map_err(|e| format!("Démarrage audio : {e}"))?;
            Ok(Self { client, capture, rate, channels, bits, block_align, is_float })
        }
    }

    /// Read all packets that are ready and return mono samples as f32.
    pub fn read_available(&self) -> Result<Vec<f32>, String> {
        let mut out = Vec::new();
        unsafe {
            loop {
                let packet = self.capture.GetNextPacketSize().map_err(|e| e.to_string())?;
                if packet == 0 {
                    break;
                }
                let mut data: *mut u8 = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                self.capture
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)
                    .map_err(|e| e.to_string())?;
                let frames_usize = frames as usize;
                if frames_usize > 0 {
                    let silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || data.is_null();
                    if silent {
                        out.resize(out.len() + frames_usize, 0.0);
                    } else if self.is_float {
                        let count = frames_usize * self.channels;
                        let samples = std::slice::from_raw_parts(data as *const f32, count);
                        for frame in samples.chunks_exact(self.channels) {
                            out.push(frame.iter().sum::<f32>() / self.channels as f32);
                        }
                    } else if self.bits == 16 {
                        let count = frames_usize * self.channels;
                        let samples = std::slice::from_raw_parts(data as *const i16, count);
                        for frame in samples.chunks_exact(self.channels) {
                            let sum: f32 = frame.iter().map(|s| *s as f32 / 32768.0).sum();
                            out.push(sum / self.channels as f32);
                        }
                    } else if self.bits == 32 {
                        let count = frames_usize * self.channels;
                        let samples = std::slice::from_raw_parts(data as *const i32, count);
                        for frame in samples.chunks_exact(self.channels) {
                            let sum: f32 = frame.iter().map(|s| *s as f32 / 2147483648.0).sum();
                            out.push(sum / self.channels as f32);
                        }
                    } else {
                        out.resize(out.len() + frames_usize, 0.0);
                    }
                }
                let _ = self.block_align;
                self.capture.ReleaseBuffer(frames).map_err(|e| e.to_string())?;
            }
        }
        Ok(out)
    }
}

impl Drop for CaptureStream {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt()
}

/// Resample mono audio with linear interpolation (voice quality is preserved well enough for speech).
pub fn resample(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    if input.is_empty() || from == 0 || to == 0 {
        return Vec::new();
    }
    if from == to {
        return input.to_vec();
    }
    let ratio = from as f64 / to as f64;
    let out_len = ((input.len() as f64) / ratio).floor() as usize;
    let mut out = Vec::with_capacity(out_len);
    // Small box prefilter when downsampling to avoid aliasing of high frequencies.
    if ratio > 1.5 {
        let width = ratio.ceil() as usize;
        for index in 0..out_len {
            let start = (index as f64 * ratio).round() as usize;
            let end = (start + width).min(input.len());
            if start >= input.len() {
                break;
            }
            let slice = &input[start..end];
            out.push(slice.iter().sum::<f32>() / slice.len() as f32);
        }
        return out;
    }
    for index in 0..out_len {
        let position = index as f64 * ratio;
        let base = position.floor() as usize;
        let frac = (position - base as f64) as f32;
        let a = input.get(base).copied().unwrap_or(0.0);
        let b = input.get(base + 1).copied().unwrap_or(a);
        out.push(a + (b - a) * frac);
    }
    out
}

/// Voice activity buffer ported from the Python engine (`streaming.SpeechBuffer`).
#[derive(Clone, Debug)]
pub struct SpeechChunk {
    pub audio: Vec<f32>,
    pub utterance: u64,
    pub final_chunk: bool,
}

pub struct SpeechBuffer {
    rate: u32,
    interval: f32,
    threshold: Arc<AtomicU32>,
    pause: f32,
    maximum: f32,
    preroll: VecDeque<Vec<f32>>,
    preroll_frames: usize,
    preroll_len: usize,
    frames: Vec<Vec<f32>>,
    count: usize,
    silent: f32,
    voiced_seconds: f32,
    last_emit: f32,
    utterance: u64,
}

impl SpeechBuffer {
    pub fn new(rate: u32, interval: f32, threshold: Arc<AtomicU32>, pause: f32, max_seconds: f32) -> Self {
        let preroll_frames = ((rate as f32 * 0.16) / 1024.0).max(1.0).ceil() as usize;
        Self {
            rate,
            interval,
            threshold,
            pause,
            maximum: max_seconds.max(interval + 1.0),
            preroll: VecDeque::new(),
            preroll_frames,
            preroll_len: 0,
            frames: Vec::new(),
            count: 0,
            silent: 0.0,
            voiced_seconds: 0.0,
            last_emit: 0.0,
            utterance: 0,
        }
    }

    fn threshold(&self) -> f32 {
        f32::from_bits(self.threshold.load(Ordering::Relaxed))
    }

    pub fn feed(&mut self, data: Vec<f32>, now: f64) -> Option<SpeechChunk> {
        let duration = data.len() as f32 / self.rate as f32;
        let voiced = rms(&data) >= self.threshold();
        if self.frames.is_empty() {
            if !voiced {
                if self.preroll.len() == self.preroll_frames {
                    if let Some(old) = self.preroll.pop_front() {
                        self.preroll_len -= old.len();
                    }
                }
                self.preroll_len += data.len();
                self.preroll.push_back(data);
                return None;
            }
            self.utterance += 1;
            self.frames = self.preroll.drain(..).collect();
            self.preroll_len = 0;
            self.count = self.frames.iter().map(Vec::len).sum();
            let _ = now;
        }
        self.count += data.len();
        self.frames.push(data);
        if voiced {
            self.voiced_seconds += duration;
        }
        self.silent = if voiced { 0.0 } else { self.silent + duration };
        let seconds = self.count as f32 / self.rate as f32;
        let final_chunk = self.silent >= self.pause || seconds >= self.maximum;
        let due = seconds - self.last_emit >= self.interval;
        if !final_chunk && !due {
            return None;
        }
        if self.voiced_seconds < 0.22 {
            if final_chunk {
                self.reset();
            }
            return None;
        }
        let mut audio = Vec::with_capacity(self.count);
        for frame in &self.frames {
            audio.extend_from_slice(frame);
        }
        let _ = now;
        let chunk = SpeechChunk { audio, utterance: self.utterance, final_chunk };
        self.last_emit = seconds;
        if final_chunk {
            self.reset();
        }
        Some(chunk)
    }

    pub fn reset(&mut self) {
        self.frames.clear();
        self.count = 0;
        self.silent = 0.0;
        self.voiced_seconds = 0.0;
        self.last_emit = 0.0;
    }

    /// Drop pending audio, for example while the local voice is speaking.
    pub fn flush(&mut self) {
        if !self.frames.is_empty() {
            self.utterance += 1;
        }
        self.reset();
        self.preroll.clear();
        self.preroll_len = 0;
    }
}

/// Decoded 16-bit PCM WAV audio ready for WASAPI playback.
pub struct WavAudio {
    pub rate: u32,
    pub channels: u16,
    pub data: Vec<u8>,
}

/// Parse an in-memory RIFF/WAVE file (16-bit PCM, the format produced by SAPI and Piper).
pub fn parse_wav(bytes: &[u8]) -> Result<WavAudio, String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Format audio de voix non pris en charge.".into());
    }
    let mut pos = 12usize;
    let mut rate = 0u32;
    let mut channels = 0u16;
    let mut bits = 0u16;
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]) as usize;
        let start = pos + 8;
        let end = start.saturating_add(size).min(bytes.len());
        match id {
            b"fmt " => {
                if end - start >= 16 {
                    let tag = u16::from_le_bytes([bytes[start], bytes[start + 1]]);
                    if tag != 1 && tag != 0xFFFE {
                        return Err("Format audio de voix non pris en charge.".into());
                    }
                    channels = u16::from_le_bytes([bytes[start + 2], bytes[start + 3]]);
                    rate = u32::from_le_bytes([bytes[start + 4], bytes[start + 5], bytes[start + 6], bytes[start + 7]]);
                    bits = u16::from_le_bytes([bytes[start + 14], bytes[start + 15]]);
                }
            }
            b"data" => {
                data = Some(&bytes[start..end]);
            }
            _ => {}
        }
        pos = start.saturating_add(size).saturating_add(size & 1);
    }
    if rate == 0 || channels == 0 || bits != 16 {
        return Err("Format audio de voix non pris en charge.".into());
    }
    let data = data.ok_or_else(|| "La voix n’a pas produit de son.".to_string())?;
    if data.is_empty() {
        return Err("La voix n’a pas produit de son.".into());
    }
    Ok(WavAudio { rate, channels, data: data.to_vec() })
}

/// Play 16-bit PCM WAV bytes on the default Windows output device.
/// Returns Ok(false) when playback was stopped by `stop` (TTS cancel).
pub fn play_wav(wav: &WavAudio, stop: &std::sync::atomic::AtomicBool) -> Result<bool, String> {
    use std::time::Duration;
    use windows::Win32::Media::Audio::{
        eMultimedia, IAudioRenderClient, WAVEFORMATEX,
        AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
    };
    unsafe {
        init_com();
        let enumerator = enumerator().map_err(|error| format!("Sortie audio indisponible : {error}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .or_else(|_| enumerator.GetDefaultAudioEndpoint(eRender, eConsole))
            .map_err(|error| format!("Aucun périphérique de sortie audio : {error}"))?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(|error| format!("Sortie audio : {error}"))?;
        let block_align = (wav.channels as u16) * 2;
        let format = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: wav.channels,
            nSamplesPerSec: wav.rate,
            nAvgBytesPerSec: wav.rate * block_align as u32,
            nBlockAlign: block_align,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        client
            .Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 0, 0, &format, None)
            .map_err(|error| format!("Initialisation de la sortie audio : {error}"))?;
        let buffer_frames = client.GetBufferSize().map_err(|error| error.to_string())?;
        let render: IAudioRenderClient = client.GetService().map_err(|error| format!("Sortie audio : {error}"))?;
        client.Start().map_err(|error| format!("Démarrage de la sortie audio : {error}"))?;
        let total_frames = (wav.data.len() / block_align as usize) as u32;
        let mut written = 0u32;
        let mut cancelled = false;
        while written < total_frames {
            if stop.load(Ordering::Relaxed) {
                cancelled = true;
                break;
            }
            let padding = client.GetCurrentPadding().unwrap_or(0);
            let available = buffer_frames.saturating_sub(padding);
            if available == 0 {
                std::thread::sleep(Duration::from_millis(8));
                continue;
            }
            let frames = available.min(total_frames - written).min(4096);
            let offset = written as usize * block_align as usize;
            let len = frames as usize * block_align as usize;
            let ptr = render.GetBuffer(frames).map_err(|error| format!("Sortie audio : {error}"))?;
            std::ptr::copy_nonoverlapping(wav.data.as_ptr().add(offset), ptr, len);
            render.ReleaseBuffer(frames, 0).map_err(|error| format!("Sortie audio : {error}"))?;
            written += frames;
        }
        if !cancelled {
            // Let the buffered tail play before stopping the stream.
            let mut waited = 0u32;
            while waited < 400 {
                if stop.load(Ordering::Relaxed) {
                    cancelled = true;
                    break;
                }
                let padding = client.GetCurrentPadding().unwrap_or(0);
                if padding == 0 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
                waited += 10;
            }
        }
        let _ = client.Stop();
        Ok(!cancelled)
    }
}
