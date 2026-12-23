//! Whisper speech recognition in Rust.
//!
//! The engine loads whisper.cpp (prebuilt official 1.8.3 DLLs) at runtime through
//! its C API: the CPU build (`whisper/` next to the app) or the CUDA build from the
//! optional CUDA pack (`<data>/cuda/`, cuBLAS + cuBLASLt + cudart + ggml-cuda).
//! Both use the same quantized GGML models.

#![allow(non_snake_case)]

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Files extracted from the CUDA pack (official whisper.cpp 1.8.3 cuBLAS build).
pub const CUDA_PACK_FILES: &[&str] = &[
    "whisper.dll",
    "ggml.dll",
    "ggml-base.dll",
    "ggml-cpu.dll",
    "ggml-cuda.dll",
    "cublas64_12.dll",
    "cublasLt64_12.dll",
    "cudart64_12.dll",
];

/// Whisper sizes shown in the interface and their quantized GGML files.
pub const MODEL_FILES: &[(&str, &str)] = &[
    ("tiny", "ggml-tiny-q5_1.bin"),
    ("base", "ggml-base-q5_1.bin"),
    ("small", "ggml-small-q5_1.bin"),
    ("medium", "ggml-medium-q5_0.bin"),
    ("large-v3", "ggml-large-v3-q5_0.bin"),
    ("turbo", "ggml-large-v3-turbo-q5_0.bin"),
];

const MODEL_BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/";

pub fn model_file(size: &str) -> Option<&'static str> {
    MODEL_FILES.iter().find(|(id, _)| *id == size).map(|(_, file)| *file)
}

pub fn model_url(size: &str) -> Option<String> {
    model_file(size).map(|file| format!("{MODEL_BASE_URL}{file}"))
}

pub fn model_path(data_dir: &Path, size: &str) -> Option<PathBuf> {
    model_file(size).map(|file| data_dir.join("models").join("whisper").join(file))
}

pub fn model_installed(data_dir: &Path, size: &str) -> bool {
    model_path(data_dir, size)
        .and_then(|path| std::fs::metadata(path).ok())
        .map(|meta| meta.is_file() && meta.len() > 10 * 1024 * 1024)
        .unwrap_or(false)
}

pub fn model_installed_for(data_dir: &Path, size: &str, device: &str) -> bool {
    if device == "cuda" {
        cuda_available() && model_installed(data_dir, size)
    } else {
        model_installed(data_dir, size)
    }
}

static APP_ROOT: OnceLock<PathBuf> = OnceLock::new();
static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Register the app folder and the data folder once at startup.
pub fn register_paths(app_root: &Path, data_dir: &Path) {
    let _ = APP_ROOT.set(app_root.to_path_buf());
    let _ = DATA_DIR.set(data_dir.to_path_buf());
}

/// True when an NVIDIA GPU and its driver are present (hardware only).
pub fn gpu_hardware_present() -> bool {
    if !cfg!(target_os = "windows") {
        return false;
    }
    let has_gpu = crate::journal::gpu_names()
        .iter()
        .any(|name| name.to_ascii_lowercase().contains("nvidia"));
    let has_driver = std::env::var("SystemRoot")
        .ok()
        .map(|root| Path::new(&root).join("System32").join("nvcuda.dll").is_file())
        .unwrap_or(false);
    has_gpu || has_driver
}

/// Folder that holds the CUDA pack (override with `VOXORA_CUDA_DIR` in development).
pub fn cuda_dir(data_dir: &Path) -> PathBuf {
    if let Ok(value) = std::env::var("VOXORA_CUDA_DIR") {
        if !value.trim().is_empty() {
            return PathBuf::from(value);
        }
    }
    data_dir.join("cuda")
}

/// True when every DLL of the CUDA pack is installed in `<data>/cuda`.
pub fn cuda_pack_installed(data_dir: &Path) -> bool {
    let dir = cuda_dir(data_dir);
    CUDA_PACK_FILES.iter().all(|name| {
        std::fs::metadata(dir.join(name))
            .map(|meta| meta.is_file() && meta.len() > 0)
            .unwrap_or(false)
    })
}

/// True when CUDA can be used: NVIDIA GPU/driver present and CUDA pack installed.
pub fn cuda_available() -> bool {
    if !gpu_hardware_present() {
        return false;
    }
    let Some(data_dir) = DATA_DIR.get() else { return false };
    cuda_pack_installed(data_dir)
}

/// URL of the CUDA pack shown in the release (`VOXORA_CUDA_PACK_URL` overrides it for tests).
pub fn cuda_pack_url() -> String {
    if let Ok(url) = std::env::var("VOXORA_CUDA_PACK_URL") {
        if !url.trim().is_empty() {
            return url;
        }
    }
    let version = env!("CARGO_PKG_VERSION");
    format!("https://github.com/SaruTeki/Voxora/releases/download/v{version}/Voxora-{version}-CUDA-Pack.zip")
}

pub fn cuda_pack_name() -> String {
    format!("Voxora-{}-CUDA-Pack.zip", env!("CARGO_PKG_VERSION"))
}

/// Extract the required DLLs from the CUDA pack zip into `<data>/cuda`.
pub fn install_cuda_pack(zip_path: &Path, data_dir: &Path) -> Result<(), String> {
    let target = cuda_dir(data_dir);
    std::fs::create_dir_all(&target).map_err(|error| format!("Dossier CUDA impossible : {error}"))?;
    let file = std::fs::File::open(zip_path).map_err(|error| format!("Pack CUDA illisible : {error}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|error| format!("Pack CUDA invalide : {error}"))?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let base = Path::new(entry.name())
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if !CUDA_PACK_FILES.contains(&base) {
            continue;
        }
        let destination = target.join(base);
        let partial = target.join(format!("{base}.part"));
        let mut output = std::fs::File::create(&partial).map_err(|error| format!("Écriture du pack CUDA impossible : {error}"))?;
        std::io::copy(&mut entry, &mut output).map_err(|error| format!("Extraction du pack CUDA impossible : {error}"))?;
        drop(output);
        if destination.exists() {
            let _ = std::fs::remove_file(&destination);
        }
        std::fs::rename(&partial, &destination).map_err(|error| format!("Installation du pack CUDA impossible : {error}"))?;
    }
    if !cuda_pack_installed(data_dir) {
        return Err("Pack CUDA incomplet après extraction.".into());
    }
    Ok(())
}

// ---------- whisper.cpp C API (dynamic loading) ----------

#[repr(C)]
#[derive(Clone, Copy)]
struct WhisperAheads {
    n_heads: usize,
    heads: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WhisperVadParams {
    threshold: f32,
    min_speech_duration_ms: c_int,
    min_silence_duration_ms: c_int,
    max_speech_duration_s: f32,
    speech_pad_ms: c_int,
    samples_overlap: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WhisperContextParams {
    use_gpu: bool,
    flash_attn: bool,
    gpu_device: c_int,
    dtw_token_timestamps: bool,
    dtw_aheads_preset: u32,
    dtw_n_top: c_int,
    dtw_aheads: WhisperAheads,
    dtw_mem_size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WhisperGreedy {
    best_of: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WhisperBeamSearch {
    beam_size: c_int,
    patience: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct WhisperFullParams {
    strategy: u32,
    n_threads: c_int,
    n_max_text_ctx: c_int,
    offset_ms: c_int,
    duration_ms: c_int,
    translate: bool,
    no_context: bool,
    no_timestamps: bool,
    single_segment: bool,
    print_special: bool,
    print_progress: bool,
    print_realtime: bool,
    print_timestamps: bool,
    token_timestamps: bool,
    thold_pt: f32,
    thold_ptsum: f32,
    max_len: c_int,
    split_on_word: bool,
    max_tokens: c_int,
    debug_mode: bool,
    audio_ctx: c_int,
    tdrz_enable: bool,
    suppress_regex: *const c_char,
    initial_prompt: *const c_char,
    carry_initial_prompt: bool,
    prompt_tokens: *const c_int,
    prompt_n_tokens: c_int,
    language: *const c_char,
    detect_language: bool,
    suppress_blank: bool,
    suppress_nst: bool,
    temperature: f32,
    max_initial_ts: f32,
    length_penalty: f32,
    temperature_inc: f32,
    entropy_thold: f32,
    logprob_thold: f32,
    no_speech_thold: f32,
    greedy: WhisperGreedy,
    beam_search: WhisperBeamSearch,
    new_segment_callback: *const c_void,
    new_segment_callback_user_data: *mut c_void,
    progress_callback: *const c_void,
    progress_callback_user_data: *mut c_void,
    encoder_begin_callback: *const c_void,
    encoder_begin_callback_user_data: *mut c_void,
    abort_callback: *const c_void,
    abort_callback_user_data: *mut c_void,
    logits_filter_callback: *const c_void,
    logits_filter_callback_user_data: *mut c_void,
    grammar_rules: *mut *const c_void,
    n_grammar_rules: usize,
    i_start_rule: usize,
    grammar_penalty: f32,
    vad: bool,
    vad_model_path: *const c_char,
    vad_params: WhisperVadParams,
}

type FnInit = unsafe extern "C" fn(*const c_char, WhisperContextParams) -> *mut c_void;
type FnFree = unsafe extern "C" fn(*mut c_void);
type FnCtxDefaultParams = unsafe extern "C" fn() -> *mut WhisperContextParams;
type FnFreeCtxParams = unsafe extern "C" fn(*mut WhisperContextParams);
type FnFullDefaultParams = unsafe extern "C" fn(u32) -> *mut WhisperFullParams;
type FnFreeParams = unsafe extern "C" fn(*mut WhisperFullParams);
type FnFull =
    unsafe extern "C" fn(*mut c_void, WhisperFullParams, *const f32, c_int) -> c_int;
type FnNSegments = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnSegmentText = unsafe extern "C" fn(*mut c_void, c_int) -> *const c_char;
type FnSegmentNoSpeech = unsafe extern "C" fn(*mut c_void, c_int) -> f32;
type FnNTokens = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnTokenP = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> f32;
type FnLangMaxId = unsafe extern "C" fn() -> c_int;
type FnLangStr = unsafe extern "C" fn(c_int) -> *const c_char;
type FnPcmToMel = unsafe extern "C" fn(*mut c_void, *const f32, c_int, c_int) -> c_int;
type FnLangAutoDetect = unsafe extern "C" fn(*mut c_void, c_int, c_int, *mut f32) -> c_int;

struct WhisperLib {
    dir: PathBuf,
    _module: windows::Win32::Foundation::HMODULE,
    init: FnInit,
    free: FnFree,
    ctx_default_params: FnCtxDefaultParams,
    free_ctx_params: FnFreeCtxParams,
    full_default_params: FnFullDefaultParams,
    free_params: FnFreeParams,
    full: FnFull,
    n_segments: FnNSegments,
    segment_text: FnSegmentText,
    segment_no_speech: FnSegmentNoSpeech,
    n_tokens: FnNTokens,
    token_p: FnTokenP,
    lang_max_id: FnLangMaxId,
    lang_str: FnLangStr,
    pcm_to_mel: FnPcmToMel,
    lang_auto_detect: FnLangAutoDetect,
}

unsafe impl Send for WhisperLib {}
unsafe impl Sync for WhisperLib {}

// The whisper/ggml DLLs are never unloaded. ggml keeps a process-wide backend registry
// and exception handler; freeing whisper.dll and loading it again (CPU ↔ CUDA switch)
// trips its assertion and aborts the process. The CPU and CUDA sets share the same
// whisper/ggml DLLs anyway.

impl WhisperLib {
    fn load(dir: &Path) -> Result<Self, String> {
        use windows::core::{HSTRING, PCSTR};
        use windows::Win32::Foundation::HMODULE;
        use windows::Win32::System::LibraryLoader::{
            GetProcAddress, LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH,
        };
        let file = dir.join("whisper.dll");
        if !file.is_file() {
            return Err(format!("Bibliothèque Whisper introuvable : {}", file.display()));
        }
        let module: HMODULE = unsafe {
            LoadLibraryExW(
                &HSTRING::from(file.to_string_lossy().as_ref()),
                None,
                LOAD_WITH_ALTERED_SEARCH_PATH,
            )
        }
        .map_err(|error| format!("Chargement de Whisper impossible : {error}"))?;
        unsafe fn symbol<T: Copy>(module: HMODULE, name: &str, _size: usize) -> Result<T, String> {
            let cname = CString::new(name).map_err(|error| error.to_string())?;
            let address = unsafe { GetProcAddress(module, PCSTR(cname.as_ptr() as *const u8)) }
                .ok_or_else(|| format!("Fonction Whisper absente : {name}"))?;
            Ok(unsafe { std::mem::transmute_copy(&address) })
        }
        let loaded = (|| -> Result<WhisperLib, String> {
            macro_rules! sym {
                ($name:literal, $ty:ty) => {
                    unsafe { symbol::<$ty>(module, $name, std::mem::size_of::<$ty>())? }
                };
            }
            Ok(WhisperLib {
                dir: dir.to_path_buf(),
                _module: module,
                init: sym!("whisper_init_from_file_with_params", FnInit),
                free: sym!("whisper_free", FnFree),
                ctx_default_params: sym!("whisper_context_default_params_by_ref", FnCtxDefaultParams),
                free_ctx_params: sym!("whisper_free_context_params", FnFreeCtxParams),
                full_default_params: sym!("whisper_full_default_params_by_ref", FnFullDefaultParams),
                free_params: sym!("whisper_free_params", FnFreeParams),
                full: sym!("whisper_full", FnFull),
                n_segments: sym!("whisper_full_n_segments", FnNSegments),
                segment_text: sym!("whisper_full_get_segment_text", FnSegmentText),
                segment_no_speech: sym!("whisper_full_get_segment_no_speech_prob", FnSegmentNoSpeech),
                n_tokens: sym!("whisper_full_n_tokens", FnNTokens),
                token_p: sym!("whisper_full_get_token_p", FnTokenP),
                lang_max_id: sym!("whisper_lang_max_id", FnLangMaxId),
                lang_str: sym!("whisper_lang_str", FnLangStr),
                pcm_to_mel: sym!("whisper_pcm_to_mel", FnPcmToMel),
                lang_auto_detect: sym!("whisper_lang_auto_detect", FnLangAutoDetect),
            })
        })();
        loaded
    }
}

static LIBRARY: Mutex<Option<Arc<WhisperLib>>> = Mutex::new(None);
static CUDA_BACKEND_REGISTERED: AtomicBool = AtomicBool::new(false);

fn cpu_dir() -> Option<PathBuf> {
    let root = APP_ROOT.get()?;
    let installed = root.join("whisper");
    if installed.join("whisper.dll").is_file() {
        return Some(installed);
    }
    let dev = root.join("rust").join("vendor").join("whisper-cpu");
    if dev.join("whisper.dll").is_file() {
        return Some(dev);
    }
    None
}

fn ensure_lib(cuda: bool) -> Result<Arc<WhisperLib>, String> {
    // Always load the core whisper/ggml DLLs from the CPU folder: they are identical in
    // the CPU and CUDA packs, and loading a second copy from another folder would leave
    // the CUDA backend registered in a different ggml.dll than the one whisper uses.
    let dir = cpu_dir().ok_or_else(|| {
        "Bibliothèque Whisper CPU introuvable. Réinstallez Voxora avec l’installateur complet.".to_string()
    })?;
    let lib = {
        let mut current = LIBRARY.lock().unwrap();
        match current.as_ref() {
            Some(lib) => lib.clone(),
            None => {
                let lib = Arc::new(WhisperLib::load(&dir)?);
                *current = Some(lib.clone());
                lib
            }
        }
    };
    if cuda {
        let data_dir = DATA_DIR
            .get()
            .ok_or_else(|| "Dossier de données Voxora inconnu.".to_string())?;
        if !cuda_available() {
            return Err("Pack CUDA absent ou carte NVIDIA indisponible.".into());
        }
        register_cuda_backend(&lib.dir, &cuda_dir(data_dir))?;
    }
    Ok(lib)
}

/// Load `ggml-cuda.dll` (and the CUDA runtime it needs) from the CUDA pack folder and
/// register the backend in the ggml.dll already loaded by Whisper. Done once per process.
fn register_cuda_backend(core_dir: &Path, cuda_dir: &Path) -> Result<(), String> {
    if CUDA_BACKEND_REGISTERED.load(Ordering::SeqCst) {
        return Ok(());
    }
    use windows::core::{HSTRING, PCSTR};
    use windows::Win32::Foundation::HMODULE;
    use windows::Win32::System::LibraryLoader::{
        GetProcAddress, LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH,
    };
    let load = |path: &Path| -> Result<HMODULE, String> {
        if !path.is_file() {
            return Err(format!("Bibliothèque CUDA introuvable : {}", path.display()));
        }
        unsafe {
            LoadLibraryExW(
                &HSTRING::from(path.to_string_lossy().as_ref()),
                None,
                LOAD_WITH_ALTERED_SEARCH_PATH,
            )
        }
        .map_err(|error| format!("Chargement de {} impossible : {error}", path.display()))
    };
    for name in ["cudart64_12.dll", "cublas64_12.dll", "cublasLt64_12.dll"] {
        load(&cuda_dir.join(name))?;
    }
    let cuda = load(&cuda_dir.join("ggml-cuda.dll"))?;
    // Reuse the ggml.dll already loaded with whisper.dll (same module, no second copy).
    let ggml = load(&core_dir.join("ggml.dll"))?;
    unsafe {
        let reg_fn = GetProcAddress(cuda, PCSTR(b"ggml_backend_cuda_reg\0".as_ptr()))
            .ok_or_else(|| "Fonction CUDA absente : ggml_backend_cuda_reg".to_string())?;
        let register_fn = GetProcAddress(ggml, PCSTR(b"ggml_backend_register\0".as_ptr()))
            .ok_or_else(|| "Fonction ggml absente : ggml_backend_register".to_string())?;
        let cuda_reg: unsafe extern "C" fn() -> *mut c_void = std::mem::transmute_copy(&reg_fn);
        let register: unsafe extern "C" fn(*mut c_void) = std::mem::transmute_copy(&register_fn);
        let reg = cuda_reg();
        if reg.is_null() {
            return Err("Enregistrement du backend CUDA impossible.".into());
        }
        register(reg);
    }
    CUDA_BACKEND_REGISTERED.store(true, Ordering::SeqCst);
    Ok(())
}

struct ContextHandle {
    lib: Arc<WhisperLib>,
    ctx: *mut c_void,
}

unsafe impl Send for ContextHandle {}

impl Drop for ContextHandle {
    fn drop(&mut self) {
        unsafe {
            (self.lib.free)(self.ctx);
        }
    }
}

fn cstr_to_string(pointer: *const c_char) -> String {
    if pointer.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(pointer) }.to_string_lossy().into_owned()
}

pub struct Transcript {
    pub text: String,
    pub language: String,
    /// Probability of the detected language (1.0 when the language was fixed).
    pub language_probability: f32,
}

struct Loaded {
    size: String,
    use_gpu: bool,
    handle: ContextHandle,
}

pub struct WhisperEngine {
    data_dir: PathBuf,
    loaded: Mutex<Option<Loaded>>,
    /// Name of the loaded model, tracked outside the inference lock so UI polling never waits
    /// for a running transcription.
    loaded_name: Mutex<Option<String>>,
}

impl WhisperEngine {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            loaded: Mutex::new(None),
            loaded_name: Mutex::new(None),
        }
    }

    /// Free the CUDA model (VRAM) when the user switches back to the CPU.
    pub fn release_gpu(&self) {
        let mut loaded = self.loaded.lock().unwrap();
        if loaded.as_ref().map(|item| item.use_gpu).unwrap_or(false) {
            *loaded = None;
            *self.loaded_name.lock().unwrap() = None;
        }
    }

    pub fn shutdown(&self) {
        self.release_gpu();
        let mut loaded = self.loaded.lock().unwrap();
        *loaded = None;
        *self.loaded_name.lock().unwrap() = None;
    }

    /// Load (or reuse) the model on the NVIDIA GPU (CUDA pack).
    pub fn ensure_gpu_loaded(&self, size: &str) -> Result<(), String> {
        if !cuda_available() {
            return Err("Accélération NVIDIA indisponible. Installez les pilotes NVIDIA et le pack CUDA, ou choisissez « Processeur » dans Modèles.".into());
        }
        if !model_installed(&self.data_dir, size) {
            return Err(format!("Modèle Whisper {size} absent. Utilisez Préparer les modèles."));
        }
        self.ensure_loaded_internal(size, true)
    }

    /// Model size currently loaded in memory, if any.
    pub fn loaded_size(&self) -> Option<String> {
        self.loaded_name.lock().unwrap().clone()
    }

    /// Load the model for `size` (CPU), or return an error if it is not installed.
    pub fn ensure_loaded(&self, size: &str) -> Result<(), String> {
        self.ensure_loaded_internal(size, false)
    }

    fn ensure_loaded_internal(&self, size: &str, use_gpu: bool) -> Result<(), String> {
        let mut loaded = self.loaded.lock().unwrap();
        if let Some(current) = loaded.as_ref() {
            if current.size == size && current.use_gpu == use_gpu {
                return Ok(());
            }
        }
        // Drop the previous context before loading another model or device.
        *loaded = None;
        let path = model_path(&self.data_dir, size).ok_or_else(|| format!("Modèle Whisper inconnu : {size}"))?;
        if !model_installed(&self.data_dir, size) {
            return Err(format!("Modèle Whisper {size} absent. Utilisez Préparer les modèles."));
        }
        let lib = ensure_lib(use_gpu)?;
        let path_c = CString::new(path.to_string_lossy().as_bytes())
            .map_err(|_| "Chemin du modèle Whisper invalide.".to_string())?;
        let ctx = unsafe {
            let params_ptr = (lib.ctx_default_params)();
            if params_ptr.is_null() {
                return Err("Chargement du modèle Whisper impossible : paramètres indisponibles.".into());
            }
            let mut params = std::ptr::read(params_ptr);
            (lib.free_ctx_params)(params_ptr);
            params.use_gpu = use_gpu;
            params.flash_attn = false;
            params.dtw_token_timestamps = false;
            params.gpu_device = 0;
            (lib.init)(path_c.as_ptr(), params)
        };
        if ctx.is_null() {
            return Err(if use_gpu {
                "Chargement du modèle Whisper CUDA impossible (pilote NVIDIA ou pack CUDA ?).".into()
            } else {
                "Chargement du modèle Whisper impossible.".into()
            });
        }
        *loaded = Some(Loaded { size: size.to_string(), use_gpu, handle: ContextHandle { lib, ctx } });
        *self.loaded_name.lock().unwrap() = Some(size.to_string());
        Ok(())
    }

    /// Transcribe mono 16 kHz audio. `language` is a whisper language code, or None for auto-detection.
    pub fn transcribe(&self, size: &str, device: &str, audio: &[f32], language: Option<&str>) -> Result<Transcript, String> {
        if audio.is_empty() {
            return Err("Reconnaissance vocale impossible : aucun échantillon audio.".into());
        }
        let use_gpu = device == "cuda";
        if use_gpu {
            self.ensure_gpu_loaded(size)?;
        } else {
            self.ensure_loaded(size)?;
        }
        let loaded = self.loaded.lock().unwrap();
        let current = loaded.as_ref().ok_or_else(|| "Modèle Whisper non chargé.".to_string())?;
        let lib = current.handle.lib.clone();
        let ctx = current.handle.ctx;
        let threads = (std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4) as i32 - 2).clamp(2, 8);

        let fixed = language.filter(|value| !value.is_empty() && *value != "auto");
        let (code, probability) = match fixed {
            Some(value) => (value.to_string(), 1.0f32),
            None => {
                let max_id = unsafe { (lib.lang_max_id)() };
                let count = (max_id + 1).max(1) as usize;
                let mut probs = vec![0.0f32; count];
                let mel_ok = unsafe { (lib.pcm_to_mel)(ctx, audio.as_ptr(), audio.len() as c_int, threads) == 0 };
                let detected = if mel_ok {
                    unsafe { (lib.lang_auto_detect)(ctx, 0, threads, probs.as_mut_ptr()) }
                } else {
                    -1
                };
                if detected >= 0 {
                    let (best_id, best_probability) = probs
                        .iter()
                        .enumerate()
                        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                        .map(|(index, value)| (index as i32, *value))
                        .unwrap_or((detected, 0.0));
                    let name = unsafe { (lib.lang_str)(best_id) };
                    let name = if name.is_null() { "en".to_string() } else { cstr_to_string(name) };
                    (name, best_probability)
                } else {
                    ("en".to_string(), 0.0)
                }
            }
        };

        let params = unsafe {
            let ptr = (lib.full_default_params)(0);
            if ptr.is_null() {
                return Err("Reconnaissance vocale impossible : paramètres indisponibles.".into());
            }
            let value = std::ptr::read(ptr);
            (lib.free_params)(ptr);
            value
        };
        let mut params = params;
        let lang_c = CString::new(code.as_str()).unwrap_or_default();
        params.strategy = 0;
        params.n_threads = threads;
        params.translate = false;
        params.no_context = true;
        params.single_segment = false;
        params.print_special = false;
        params.print_progress = false;
        params.print_realtime = false;
        params.print_timestamps = false;
        params.suppress_blank = true;
        params.temperature = 0.0;
        params.temperature_inc = 0.0;
        params.language = lang_c.as_ptr();
        params.detect_language = false;
        params.greedy.best_of = 1;

        let status = unsafe { (lib.full)(ctx, params, audio.as_ptr(), audio.len() as c_int) };
        if status != 0 {
            return Err(format!("Reconnaissance vocale impossible : échec de whisper.cpp ({status})."));
        }

        let mut segments = Vec::new();
        let count = unsafe { (lib.n_segments)(ctx) };
        for index in 0..count {
            let text = cstr_to_string(unsafe { (lib.segment_text)(ctx, index) }).trim().to_string();
            if text.is_empty() {
                continue;
            }
            let no_speech = unsafe { (lib.segment_no_speech)(ctx, index) };
            let tokens = unsafe { (lib.n_tokens)(ctx, index) };
            let mut log_sum = 0.0f32;
            let mut log_count = 0usize;
            for token_index in 0..tokens {
                let probability = unsafe { (lib.token_p)(ctx, index, token_index) };
                if probability > 0.0 {
                    log_sum += probability.ln();
                    log_count += 1;
                }
            }
            let avg_logprob = if log_count > 0 { log_sum / log_count as f32 } else { 0.0 };
            segments.push((text, avg_logprob, no_speech));
        }

        Ok(Transcript { text: reliable_text(&segments), language: code, language_probability: probability })
    }
}

const HALLUCINATION_PHRASES: &[&str] = &[
    "amara.org",
    "amara org",
    "sous titres realises par la communaute",
    "sous titre realises par la communaute",
    "sous titres par la communaute",
    "subtitles directed by the community",
    "subtitles created by the community",
    "subtitles by the community",
    "subtitles by amara",
    "subtitulos realizados por la comunidad",
    "subtitulos por la comunidad",
    "untertitel von der community",
    "untertitel erstellt von der community",
    "sottotitoli realizzati dalla community",
    "legendas pela comunidade",
    "legendas realizadas pela comunidade",
];

fn plain(text: &str) -> String {
    let mut folded = String::new();
    for ch in text.to_lowercase().chars() {
        let replacement = match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'ß' => 's',
            other => other,
        };
        if replacement.is_ascii_alphanumeric() || replacement == '.' {
            folded.push(replacement);
        } else if replacement.is_whitespace() || replacement == '-' || replacement == '_' {
            folded.push(' ');
        }
    }
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn is_hallucination(text: &str) -> bool {
    let value = plain(text);
    if value.is_empty() {
        return false;
    }
    if HALLUCINATION_PHRASES.iter().any(|phrase| value.contains(phrase)) {
        return true;
    }
    value.contains("amara")
        && ["communaute", "community", "comunidad", "comunidade"].iter().any(|word| value.contains(word))
}

pub fn clean_text(text: &str) -> String {
    let mut words: Vec<String> = text.split_whitespace().map(str::to_string).collect();
    let key = |slice: &[String]| -> Vec<String> {
        slice
            .iter()
            .map(|word| word.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>())
            .collect()
    };
    for width in 1..=12usize {
        let mut result: Vec<String> = Vec::new();
        let mut index = 0usize;
        while index < words.len() {
            let phrase: Vec<String> = words[index..words.len().min(index + width)].to_vec();
            if phrase.len() == width {
                let phrase_key = key(&phrase);
                let mut repeats = 1usize;
                while index + repeats * width < words.len() {
                    let next_end = (index + (repeats + 1) * width).min(words.len());
                    let next = &words[index + repeats * width..next_end];
                    if key(next) == phrase_key {
                        repeats += 1;
                    } else {
                        break;
                    }
                }
                let minimum = if width == 1 { 5 } else { 3 };
                if repeats >= minimum {
                    result.extend(phrase);
                    index += width * repeats;
                    continue;
                }
            }
            result.push(words[index].clone());
            index += 1;
        }
        words = result;
    }
    words.join(" ")
}

/// Conservative segment filter ported from the Python engine (`recognition.reliable_text`).
pub fn reliable_text(segments: &[(String, f32, f32)]) -> String {
    let mut accepted: Vec<&str> = Vec::new();
    for (text, avg_logprob, no_speech) in segments {
        if *avg_logprob < -1.2 || (*no_speech > 0.6 && *avg_logprob < -0.7) {
            continue;
        }
        let text = text.trim();
        if text.is_empty() || is_hallucination(text) || !text.chars().any(|c| c.is_alphanumeric()) {
            continue;
        }
        accepted.push(text);
    }
    clean_text(&accepted.join(" "))
}
