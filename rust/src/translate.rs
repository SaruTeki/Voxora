//! Local translation with Argos Translate models, entirely in Rust:
//! CTranslate2 (ct2rs) for the translation model and SentencePiece for the tokens.
//! Model packages are downloaded from the Argos index and extracted in `<data>/models/argos`.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ct2rs::{BatchType, Config, Tokenizer, TranslationOptions, Translator};
use sentencepiece::SentencePieceProcessor;
use serde_json::Value;
use sha2::{Digest, Sha256};

const PACKAGE_INDEX: &str = "https://raw.githubusercontent.com/argosopentech/argospm-index/main/index.json";
const ES_EN_URL: &str = "https://argos-net.com/v1/translate-es_en-1_0.argosmodel";

static CANCEL: AtomicBool = AtomicBool::new(false);

/// Cancel an in-progress Argos model download.
pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

pub enum ArgosEvent {
    Status(String),
    Bytes(u64, u64),
}

struct ArgosTokenizer {
    encoder: SentencePieceProcessor,
    decoder: SentencePieceProcessor,
}

impl Tokenizer for ArgosTokenizer {
    fn encode(&self, input: &str) -> anyhow::Result<Vec<String>> {
        let pieces = self.encoder.encode(input)?;
        Ok(pieces.iter().map(|piece| piece.piece.to_string()).collect())
    }

    fn decode(&self, tokens: Vec<String>) -> anyhow::Result<String> {
        let decoded = self.decoder.decode_pieces(&tokens)?;
        Ok(decoded.replace('▁', " ").replace('_', " "))
    }
}

struct ArgosModel {
    translator: Translator<ArgosTokenizer>,
    target_prefix: String,
}

struct PackageInfo {
    links: Vec<String>,
}

pub struct ArgosClient {
    data_dir: PathBuf,
    models: HashMap<(String, String), ArgosModel>,
}

impl ArgosClient {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            models: HashMap::new(),
        }
    }

    fn model_dir(&self, source: &str, target: &str) -> Result<PathBuf, String> {
        let root = self.data_dir.join("models").join("argos");
        let entries = std::fs::read_dir(&root).map_err(|_| format!("Modèle {source} → {target} absent."))?;
        let mut best: Option<(Vec<u64>, PathBuf)> = None;
        for entry in entries.flatten() {
            let folder = entry.path();
            let Ok(text) = std::fs::read_to_string(folder.join("metadata.json")) else { continue };
            let Ok(value) = serde_json::from_str::<Value>(&text) else { continue };
            let from = value.get("from_code").and_then(Value::as_str).unwrap_or("");
            let to = value.get("to_code").and_then(Value::as_str).unwrap_or("");
            if from != source || to != target {
                continue;
            }
            let key = version_key(value.get("package_version").and_then(Value::as_str).unwrap_or(""));
            let replace = match &best {
                Some((current, _)) => key > *current,
                None => true,
            };
            if replace {
                best = Some((key, folder));
            }
        }
        best.map(|(_, path)| path).ok_or_else(|| format!("Modèle {source} → {target} absent."))
    }

    fn ensure_model(&mut self, source: &str, target: &str) -> Result<(), String> {
        let key = (source.to_string(), target.to_string());
        if self.models.contains_key(&key) {
            return Ok(());
        }
        let folder = self.model_dir(source, target)?;
        let target_prefix = std::fs::read_to_string(folder.join("metadata.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|value| value.get("target_prefix").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_default();
        let sp_model = folder.join("sentencepiece.model");
        if !sp_model.is_file() {
            return Err(format!("Modèle {source} → {target} : tokenizer SentencePiece absent."));
        }
        let model_dir = folder.join("model");
        if !model_dir.join("model.bin").is_file() {
            return Err(format!("Modèle {source} → {target} : fichier CTranslate2 absent."));
        }
        let encoder = SentencePieceProcessor::open(&sp_model).map_err(|error| format!("Tokenizer {source} → {target} : {error}"))?;
        let decoder = SentencePieceProcessor::open(&sp_model).map_err(|error| format!("Tokenizer {source} → {target} : {error}"))?;
        let config = Config {
            num_threads_per_replica: 4,
            ..Config::default()
        };
        let translator = Translator::with_tokenizer(&model_dir, ArgosTokenizer { encoder, decoder }, &config)
            .map_err(|error| format!("Chargement du modèle {source} → {target} impossible : {error}"))?;
        self.models.insert(key, ArgosModel { translator, target_prefix });
        Ok(())
    }

    /// Translate `text` from `source` to `target` (ISO codes used by Argos, e.g. "de", "fr").
    /// Follows the installed route, which usually pivots through English (de → en → fr).
    pub fn translate(&mut self, text: &str, source: &str, target: &str) -> Result<String, String> {
        if source == target {
            return Ok(text.to_string());
        }
        let pairs = installed_pairs(&self.data_dir);
        let route = translation_route(source, target, &pairs)
            .ok_or_else(|| format!("Modèle {source} → {target} absent."))?;
        let mut current = text.to_string();
        for (from, to) in route {
            self.ensure_model(&from, &to)?;
            let model = self.models.get(&(from, to)).ok_or_else(|| "Modèle absent.".to_string())?;
            let mut paragraphs = Vec::new();
            for paragraph in current.split('\n') {
                if paragraph.trim().is_empty() {
                    paragraphs.push(String::new());
                    continue;
                }
                paragraphs.push(translate_paragraph(model, paragraph)?);
            }
            current = paragraphs.join("\n");
        }
        Ok(current.trim_start_matches('\n').to_string())
    }

    /// Download and install the Argos packages needed for each `(source, target)` pair.
    pub fn install(&mut self, pairs: Vec<(String, String)>, on_event: &mut dyn FnMut(ArgosEvent)) -> Result<(), String> {
        CANCEL.store(false, Ordering::SeqCst);
        let installed = installed_pairs(&self.data_dir);
        // Only ask the Argos index when the installed packages cannot cover the request.
        let needs_lookup = pairs.iter().any(|(source, target)| {
            !source.is_empty() && !target.is_empty() && translation_route(source, target, &installed).is_none()
        });
        let index = if needs_lookup { Some(load_package_index()?) } else { None };
        let mut edges: HashSet<(String, String)> = installed.clone();
        if let Some(index) = &index {
            for pair in index.keys() {
                edges.insert(pair.clone());
            }
        }
        let mut needed: Vec<(String, String)> = Vec::new();
        for (source, target) in &pairs {
            if source.is_empty() || target.is_empty() {
                continue;
            }
            let Some(route) = translation_route(source, target, &edges) else {
                return Err(format!("Aucun modèle de traduction disponible : {source} → {target}"));
            };
            for edge in route {
                if !needed.contains(&edge) {
                    needed.push(edge);
                }
            }
        }
        needed.sort();
        let downloads = self.data_dir.join("models").join("downloads");
        std::fs::create_dir_all(&downloads).map_err(|error| error.to_string())?;
        for (a, b) in needed {
            if installed.contains(&(a.clone(), b.clone())) {
                continue;
            }
            if CANCEL.load(Ordering::SeqCst) {
                return Err("Téléchargement annulé.".into());
            }
            let Some(info) = index.as_ref().and_then(|packages| packages.get(&(a.clone(), b.clone()))) else {
                return Err(format!("Aucun modèle de traduction disponible : {a} → {b}"));
            };
            let url = if a == "es" && b == "en" {
                ES_EN_URL.to_string()
            } else {
                info.links.first().cloned().ok_or_else(|| format!("Aucun modèle de traduction disponible : {a} → {b}"))?
            };
            on_event(ArgosEvent::Status(format!("Téléchargement du modèle {a} → {b}…")));
            let archive = downloads.join(format!("{}.argosmodel", short_hash(&url)));
            if !archive.is_file() || std::fs::metadata(&archive).map(|meta| meta.len() < 1024).unwrap_or(true) {
                if let Err(error) = download_file(&url, &archive, on_event) {
                    return Err(error);
                }
            }
            if CANCEL.load(Ordering::SeqCst) {
                return Err("Téléchargement annulé.".into());
            }
            on_event(ArgosEvent::Status(format!("Installation du modèle {a} → {b}…")));
            if let Err(error) = install_archive(&archive, &self.data_dir) {
                let _ = std::fs::remove_file(&archive);
                return Err(error);
            }
            let _ = std::fs::remove_file(&archive);
        }
        Ok(())
    }

    /// Load translation models in advance. Fixed sources fail when a model is missing; auto sources ignore gaps.
    pub fn warm(&mut self, sources: &[String], target: &str, strict: bool) -> Result<(), String> {
        for source in sources {
            match self.translate("Bonjour.", source, target) {
                Ok(_) => {}
                Err(error) => {
                    if strict {
                        return Err(error);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn shutdown(&mut self) {
        self.models.clear();
    }
}

impl Drop for ArgosClient {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn version_key(version: &str) -> Vec<u64> {
    version
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

fn short_hash(url: &str) -> String {
    let digest = Sha256::digest(url.as_bytes());
    let mut text = String::with_capacity(64);
    for byte in digest {
        text.push_str(&format!("{byte:02x}"));
    }
    text.truncate(16);
    text
}

fn load_package_index() -> Result<HashMap<(String, String), PackageInfo>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .build();
    let response = agent
        .get(PACKAGE_INDEX)
        .set("User-Agent", "Voxora-Rust")
        .call()
        .map_err(|error| format!("Index Argos indisponible : {error}"))?;
    let text = response.into_string().map_err(|error| format!("Index Argos illisible : {error}"))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| format!("Index Argos invalide : {error}"))?;
    let mut packages = HashMap::new();
    for item in value.as_array().into_iter().flatten() {
        if item.get("type").and_then(Value::as_str).unwrap_or("translate") != "translate" {
            continue;
        }
        let Some(from) = item.get("from_code").and_then(Value::as_str) else { continue };
        let Some(to) = item.get("to_code").and_then(Value::as_str) else { continue };
        let links: Vec<String> = item
            .get("links")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        if links.is_empty() {
            continue;
        }
        packages.insert((from.to_string(), to.to_string()), PackageInfo { links });
    }
    Ok(packages)
}

fn download_file(url: &str, target: &Path, on_event: &mut dyn FnMut(ArgosEvent)) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let partial = target.with_extension("part");
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .timeout_write(Duration::from_secs(30))
        .build();
    // Keep the partial file between runs so a paused or interrupted download resumes.
    let offset = std::fs::metadata(&partial).map(|meta| meta.len()).unwrap_or(0);
    let request = agent
        .get(url)
        .set("User-Agent", "Voxora-Rust-Prototype")
        .set("Accept-Encoding", "identity");
    let request = if offset > 0 {
        request.set("Range", &format!("bytes={offset}-"))
    } else {
        request
    };
    let response = match request.call() {
        Ok(response) => response,
        Err(ureq::Error::Status(416, _)) => {
            let _ = std::fs::remove_file(&partial);
            return Err("Téléchargement incohérent. Relancez pour reprendre.".into());
        }
        Err(error) => return Err(format!("Téléchargement impossible : {error}")),
    };
    let status = response.status();
    let (start, total): (u64, u64) = if status == 206 {
        let range = response.header("Content-Range").unwrap_or("").to_string();
        let total = range.rsplit('/').next().and_then(|value| value.parse::<u64>().ok()).unwrap_or(0);
        let start = range
            .strip_prefix("bytes ")
            .and_then(|rest| rest.split('-').next())
            .and_then(|value| value.parse::<u64>().ok());
        match start {
            Some(start) if start == offset && total > 0 => (start, total),
            _ => return Err("Téléchargement invalide (plage HTTP inattendue).".into()),
        }
    } else if status == 200 {
        (0, response.header("Content-Length").and_then(|value| value.parse().ok()).unwrap_or(0))
    } else {
        return Err(format!("Téléchargement impossible : HTTP {status}"));
    };
    let mut reader = response.into_reader();
    let mut file = if start > 0 {
        std::fs::OpenOptions::new().append(true).open(&partial).map_err(|error| error.to_string())?
    } else {
        std::fs::File::create(&partial).map_err(|error| error.to_string())?
    };
    let mut buffer = vec![0u8; 256 * 1024];
    let mut done = start;
    on_event(ArgosEvent::Bytes(done, total));
    let result: Result<(), String> = (|| {
        loop {
            if CANCEL.load(Ordering::SeqCst) {
                return Err("Téléchargement annulé.".into());
            }
            let read = reader.read(&mut buffer).map_err(|error| format!("Téléchargement interrompu : {error}"))?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read]).map_err(|error| format!("Écriture impossible : {error}"))?;
            done += read as u64;
            on_event(ArgosEvent::Bytes(done, total));
            if CANCEL.load(Ordering::SeqCst) {
                return Err("Téléchargement annulé.".into());
            }
        }
        file.flush().map_err(|error| error.to_string())?;
        if total > 0 && done != total {
            return Err("Téléchargement incomplet. Relancez pour reprendre.".into());
        }
        Ok(())
    })();
    drop(file);
    if let Err(error) = result {
        return Err(error);
    }
    let _ = std::fs::remove_file(target);
    std::fs::rename(&partial, target).map_err(|error| error.to_string())?;
    Ok(())
}

fn install_archive(archive: &Path, data_dir: &Path) -> Result<(), String> {
    let file = std::fs::File::open(archive).map_err(|error| format!("Modèle Argos illisible : {error}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| "Not a valid Argos Model (must be a zip archive)".to_string())?;
    let root = data_dir.join("models").join("argos");
    std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    for index in 0..zip.len() {
        if CANCEL.load(Ordering::SeqCst) {
            return Err("Installation annulée.".into());
        }
        let mut entry = zip.by_index(index).map_err(|error| format!("Modèle Argos invalide : {error}"))?;
        let Some(enclosed) = entry.enclosed_name().map(|path| path.to_path_buf()) else { continue };
        let safe = enclosed.components().all(|component| matches!(component, Component::Normal(_)));
        if !safe || enclosed.as_os_str().is_empty() {
            continue;
        }
        let destination = root.join(&enclosed);
        if entry.is_dir() {
            std::fs::create_dir_all(&destination).map_err(|error| error.to_string())?;
            continue;
        }
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let mut output = std::fs::File::create(&destination).map_err(|error| error.to_string())?;
        std::io::copy(&mut entry, &mut output).map_err(|error| format!("Extraction du modèle impossible : {error}"))?;
    }
    Ok(())
}

// ---------- Sentence splitting (pure Rust, punctuation based) ----------

fn is_terminator(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…' | '。' | '！' | '？')
}

fn is_cjk_terminator(c: char) -> bool {
    matches!(c, '。' | '！' | '？')
}

fn is_closer(c: char) -> bool {
    matches!(c, '"' | '\'' | '»' | ')' | ']' | '}' | '”' | '’' | '」' | '』')
}

fn is_abbreviation(prefix: &[char], at_end: bool) -> bool {
    let mut end = prefix.len();
    while end > 0 && prefix[end - 1].is_whitespace() {
        end -= 1;
    }
    let mut start = end;
    while start > 0 && (prefix[start - 1].is_alphanumeric() || matches!(prefix[start - 1], '\'' | '’')) {
        start -= 1;
    }
    if start == end {
        return false;
    }
    let word: String = prefix[start..end].iter().collect::<String>().to_lowercase();
    let known = [
        "m", "mme", "mm", "mlle", "dr", "pr", "me", "mr", "mrs", "ms", "st", "ste", "etc", "ex",
        "cf", "env", "av", "bd", "vs", "p", "pp", "fig", "no", "vol", "chap", "ch", "ed", "eds",
        "janv", "févr", "fevr", "avr", "juil", "sept", "oct", "nov", "déc", "dec", "approx",
        "min", "max", "réf", "ref", "tél", "tel", "art", "mgr", "sgt", "capt", "gén", "gen",
        "e.g", "i.e", "a.m", "p.m",
    ];
    if known.contains(&word.as_str()) {
        return true;
    }
    // Single-letter initials ("J. K. Rowling") are not sentence ends when more text follows.
    let letters: Vec<char> = word.chars().collect();
    if letters.len() == 1 && letters[0].is_alphabetic() && !at_end {
        return true;
    }
    // Word that is a single capital letter followed by another capitalised word.
    if letters.len() == 1 && letters[0].is_alphabetic() {
        return true;
    }
    false
}

fn split_sentences(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut sentences = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if is_terminator(c) {
            if c == '.' && i + 1 < chars.len() && (chars[i + 1] == '.' || chars[i + 1].is_ascii_digit() && i > 0 && chars[i - 1].is_ascii_digit()) {
                i += 1;
                continue;
            }
            let mut end = i + 1;
            while end < chars.len() && is_closer(chars[end]) {
                end += 1;
            }
            let at_end = end >= chars.len();
            let next = if at_end { ' ' } else { chars[end] };
            let prev = if i > 0 { chars[i - 1] } else { ' ' };
            let boundary = is_cjk_terminator(c) || at_end || next.is_whitespace();
            let mut skip = false;
            if c == '.' {
                if prev.is_ascii_digit() && next.is_ascii_digit() {
                    skip = true;
                } else if is_abbreviation(&chars[start..i], at_end) {
                    skip = true;
                } else if i >= 2 && chars[i - 1] == '.' && chars[i - 2] == '.' {
                    // ellipsis: keep as one boundary
                }
            }
            if c == '…' && end < chars.len() && chars[end] == '…' {
                i += 1;
                continue;
            }
            if boundary && !skip {
                let sentence: String = chars[start..end].iter().collect();
                let trimmed = sentence.trim();
                if !trimmed.is_empty() {
                    sentences.push(trimmed.to_string());
                }
                start = end;
                while start < chars.len() && chars[start].is_whitespace() {
                    start += 1;
                }
                i = start;
                continue;
            }
        }
        i += 1;
    }
    if start < chars.len() {
        let sentence: String = chars[start..].iter().collect();
        let trimmed = sentence.trim();
        if !trimmed.is_empty() {
            sentences.push(trimmed.to_string());
        }
    }
    sentences
}

fn translate_paragraph(model: &ArgosModel, paragraph: &str) -> Result<String, String> {
    let sentences = split_sentences(paragraph);
    if sentences.is_empty() {
        return Ok(String::new());
    }
    let options = TranslationOptions::<String, String> {
        beam_size: 1,
        length_penalty: 0.2,
        replace_unknowns: true,
        return_scores: true,
        max_batch_size: 32,
        batch_type: BatchType::Tokens,
        ..Default::default()
    };
    let results = model
        .translator
        .translate_batch(&sentences, &options, None)
        .map_err(|error| format!("Traduction impossible : {error}"))?;
    let parts: Vec<String> = results
        .into_iter()
        .map(|(text, _score)| text.trim_start_matches(' ').to_string())
        .filter(|text| !text.is_empty())
        .collect();
    let mut value = parts.join(" ");
    if !model.target_prefix.is_empty() && value.starts_with(&model.target_prefix) {
        value = value[model.target_prefix.len()..].trim_start().to_string();
    }
    Ok(value)
}

/// Installed Argos packages found on disk (`models/argos/*/metadata.json`).
pub fn installed_pairs(data_dir: &Path) -> HashSet<(String, String)> {
    let mut pairs = HashSet::new();
    let Ok(entries) = std::fs::read_dir(data_dir.join("models").join("argos")) else {
        return pairs;
    };
    for entry in entries.flatten() {
        let path = entry.path().join("metadata.json");
        let Ok(text) = std::fs::read_to_string(path) else { continue };
        let Ok(value) = serde_json::from_str::<Value>(&text) else { continue };
        if let (Some(from), Some(to)) = (
            value.get("from_code").and_then(Value::as_str),
            value.get("to_code").and_then(Value::as_str),
        ) {
            pairs.insert((from.to_string(), to.to_string()));
        }
    }
    pairs
}

/// Shortest translation route through the installed (or available) packages.
pub fn translation_route(
    source: &str,
    target: &str,
    edges: &HashSet<(String, String)>,
) -> Option<Vec<(String, String)>> {
    if source == target {
        return Some(Vec::new());
    }
    let mut sorted: Vec<&(String, String)> = edges.iter().collect();
    sorted.sort();
    let mut pending: std::collections::VecDeque<(String, Vec<(String, String)>)> = std::collections::VecDeque::new();
    pending.push_back((source.to_string(), Vec::new()));
    let mut seen = HashSet::new();
    seen.insert(source.to_string());
    while let Some((node, route)) = pending.pop_front() {
        for (a, b) in &sorted {
            if a != &node || seen.contains(b) {
                continue;
            }
            let mut candidate = route.clone();
            candidate.push((a.clone(), b.clone()));
            if b == target {
                return Some(candidate);
            }
            seen.insert(b.clone());
            pending.push_back((b.clone(), candidate));
        }
    }
    None
}
