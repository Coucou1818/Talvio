//! Native Telegram TinyASR integration (pure-Rust CPU engine).
//!
//! Runs quantized INT4 Zipformer2 / Zapformer models from `TelegramMessenger/TinyASR`
//! directly in-process via the vendored `tinyasr` crate (Apache-2.0, zero native
//! build dependencies).

pub use crate::tinyasr_catalog::*;

use crate::managers::language;
use crate::managers::transcription::TranscriptionCancelled;
use crate::settings::{AppSettings, ChineseScript};
use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use log::{debug, info, warn};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use transcribe_cpp::CancelToken;

/// Whether all files needed to run `model_id` are present under `<models_dir>/tinyasr/`.
pub fn is_model_installed(models_dir: &Path, model_id: &str) -> bool {
    let dir = tinyasr_dir(models_dir);
    if !dir.join(ASSET_VAD.filename).is_file() {
        return false;
    }
    let Some(packs) = required_packs(model_id) else {
        return false;
    };
    let needs_lid = is_auto_zh_en(model_id)
        || packs.iter().any(|pack| pack.supports_language_detection);
    if needs_lid && !dir.join(ASSET_LID.filename).is_file() {
        return false;
    }
    if is_auto_zh_en(model_id) && !models_dir.join(TINYASR_AUTO_ZH_EN_FILENAME).is_file() {
        return false;
    }
    packs
        .iter()
        .all(|pack| dir.join(pack.tzf_filename).is_file())
}

/// Write the small marker file for `tinyasr-auto-zh-en` once its packs and
/// helpers are installed.
pub fn write_auto_zh_en_marker(models_dir: &Path) -> Result<()> {
    let dir = tinyasr_dir(models_dir);
    fs::create_dir_all(&dir)?;
    let marker = models_dir.join(TINYASR_AUTO_ZH_EN_FILENAME);
    fs::write(&marker, b"tinyasr-auto-zh-en:v1\nzh.tzf\nen-ru-uk.tzf\n")?;
    Ok(())
}

/// Atomically replace `dest` with `src`, working reliably on Windows where
/// `fs::rename` fails if `dest` already exists.
pub fn replace_file(src: &Path, dest: &Path) -> std::io::Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(src, dest)
}

/// Decompress a downloaded `.gz` file into `dest` atomically (or move as-is if
/// not gzip-encoded), then remove `gz_path`.
pub fn gunzip_to_file(gz_path: &Path, dest: &Path) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut magic = [0u8; 2];
    {
        let mut f = File::open(gz_path)
            .with_context(|| format!("Failed to open downloaded file {}", gz_path.display()))?;
        let _ = f.read(&mut magic)?;
    }

    if magic == [0x1f, 0x8b] {
        let tmp = dest.with_extension("unpacking");
        let unpack_result: Result<()> = (|| {
            let src = BufReader::new(File::open(gz_path)?);
            let mut decoder = GzDecoder::new(src);
            let out_file = File::create(&tmp)?;
            let mut writer = BufWriter::with_capacity(256 * 1024, out_file);
            std::io::copy(&mut decoder, &mut writer)?;
            writer.flush()?;
            Ok(())
        })();
        if let Err(err) = unpack_result {
            let _ = fs::remove_file(&tmp);
            return Err(err.context(format!(
                "Failed to decompress TinyASR archive {}",
                gz_path.display()
            )));
        }
        replace_file(&tmp, dest)?;
        let _ = fs::remove_file(gz_path);
    } else {
        replace_file(gz_path, dest)?;
    }

    Ok(())
}

/// Delete files belonging to a TinyASR model, then remove shared helpers
/// (`silero_vad.onnx`, `tinylid.bin`, `tinypar.tpar`) when no `.tzf` pack
/// remains on disk. Returns whether anything was deleted.
pub fn delete_model_files(models_dir: &Path, model_id: &str) -> Result<bool> {
    let dir = tinyasr_dir(models_dir);
    let mut deleted = false;

    if is_auto_zh_en(model_id) {
        let marker = models_dir.join(TINYASR_AUTO_ZH_EN_FILENAME);
        if marker.exists() {
            fs::remove_file(&marker)?;
            deleted = true;
        }
        if let Some(packs) = required_packs(model_id) {
            for pack in packs {
                let path = dir.join(pack.tzf_filename);
                if path.exists() {
                    fs::remove_file(&path)?;
                    deleted = true;
                }
                let partial = dir.join(format!("{}.partial", pack.tzf_filename));
                if partial.exists() {
                    let _ = fs::remove_file(&partial);
                    deleted = true;
                }
            }
        }
    } else if let Some(pack) = pack_for_id(model_id) {
        let path = dir.join(pack.tzf_filename);
        if path.exists() {
            fs::remove_file(&path)?;
            deleted = true;
        }
        let partial = dir.join(format!("{}.partial", pack.tzf_filename));
        if partial.exists() {
            let _ = fs::remove_file(&partial);
            deleted = true;
        }
        // If this pack was part of the ZH+EN bundle, remove the bundle marker too
        // so it no longer appears half-installed.
        if pack.id == "tinyasr-zh" || pack.id == "tinyasr-en-ru-uk" {
            let marker = models_dir.join(TINYASR_AUTO_ZH_EN_FILENAME);
            if marker.exists() {
                let _ = fs::remove_file(&marker);
            }
        }
    }

    cleanup_unused_helpers(models_dir);
    Ok(deleted)
}

/// Remove shared VAD/LID/TinyPar helper files once no `.tzf` pack remains.
pub fn cleanup_unused_helpers(models_dir: &Path) {
    let dir = tinyasr_dir(models_dir);
    if !dir.is_dir() {
        return;
    }
    let has_any_tzf = fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .any(|e| {
            e.path()
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("tzf"))
        });
    if has_any_tzf {
        return;
    }
    for asset in SHARED_ASSETS {
        let _ = fs::remove_file(dir.join(asset.filename));
        let _ = fs::remove_file(dir.join(format!("{}.partial", asset.filename)));
    }
    let _ = fs::remove_file(models_dir.join(TINYASR_AUTO_ZH_EN_FILENAME));
    let _ = fs::remove_dir(&dir);
}

/// Join a slice of `tinyasr::Word` into plain text, honoring `Word.join` (for
/// CJK characters, Khmer syllables, and attached punctuation) and `tinypar`
/// paragraph breaks (`\n`, `\n\n`).
pub fn append_words(out: &mut String, words: &[tinyasr::Word]) {
    for w in words {
        if w.text == "\n" || w.text == "\n\n" {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push_str(&w.text);
            }
            continue;
        }
        if !out.is_empty() && !out.ends_with([' ', '\n']) && !w.join {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
}

pub fn join_words(words: &[tinyasr::Word]) -> String {
    let mut out = String::new();
    append_words(&mut out, words);
    out
}

/// Join tentative live words (`open` + `tail`) with an optional leading space
/// when `committed` already has content and the first tentative word does not
/// carry `join: true`.
pub fn format_live_tentative(
    committed: &str,
    open: &[tinyasr::Word],
    tail: &[tinyasr::Word],
) -> String {
    let mut combined: Vec<tinyasr::Word> = Vec::with_capacity(open.len() + tail.len());
    combined.extend_from_slice(open);
    combined.extend_from_slice(tail);
    if combined.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    if !committed.is_empty()
        && !committed.ends_with([' ', '\n'])
        && !combined[0].join
        && combined[0].text != "\n"
        && combined[0].text != "\n\n"
    {
        out.push(' ');
    }
    append_words(&mut out, &combined);
    out
}

/// One loaded `.tzf` pack in memory.
pub struct LoadedPack {
    pub id: String,
    pub models: Arc<tinyasr::Models>,
    pub langs: Vec<String>,
}

/// Snapshot of a loaded TinyASR model (single pack or ZH+EN dual bundle),
/// cheaply cloneable via `Arc` so inference never holds the manager state lock.
pub struct ActiveTinyAsr {
    pub model_id: String,
    pub packs: Vec<LoadedPack>,
    pub lid: Option<Arc<tinyasr::lid::Model>>,
    pub ui_languages: Vec<String>,
    pub supports_language_detection: bool,
    infer_lock: Arc<Mutex<()>>,
}

/// Metadata produced by a TinyASR decode so [`crate::managers::transcription`]
/// can apply identical post-processing (filler removal, custom-word gating,
/// Chinese script preference) to transcribe.cpp.
#[derive(Clone, Debug)]
pub struct TinyAsrDecodeFacts {
    pub words_biased: bool,
    pub effective_language: String,
    pub languages: Vec<String>,
}

impl ActiveTinyAsr {
    /// Map a Talvio language code (`zh-Hans`, `zh-Hant`, `no`, `nn`, `en`, ...)
    /// or TinyLID code (`zh`, `en`, `kmr`, `ckb`, ...) onto `(pack_idx, model_lang_code)`.
    pub fn resolve_pack_and_lang(
        &self,
        lang: &str,
        chinese_script: ChineseScript,
    ) -> Option<(usize, String)> {
        let trimmed = lang.trim();
        if trimmed.is_empty() {
            return None;
        }
        let normalized = match trimmed {
            "nn" => "no-Nynorsk",
            "nb" | "no" => "no-Bokmål",
            "kmr" => "ku-Kurmanji",
            "ckb" => "ku-Sorani",
            "zh" => match chinese_script {
                ChineseScript::Traditional => "zh-Hant",
                ChineseScript::Auto | ChineseScript::Simplified => "zh-Hans",
            },
            other => other,
        };

        let eq_code = |a: &str, b: &str| {
            a.len() == b.len()
                && a.bytes().zip(b.bytes()).all(|(x, y)| {
                    x.eq_ignore_ascii_case(&y)
                        || (matches!(x, b'-' | b'_') && matches!(y, b'-' | b'_'))
                })
        };

        // 1. Exact match (case / separator insensitive).
        for (idx, pack) in self.packs.iter().enumerate() {
            if let Some(found) = pack.langs.iter().find(|c| eq_code(c, normalized)) {
                return Some((idx, found.clone()));
            }
        }
        // 2. Match by base language subtag (e.g. `uz` -> `uz-Latn`, `ar` -> `ar`).
        let base = language::base_language(normalized);
        for (idx, pack) in self.packs.iter().enumerate() {
            if let Some(found) = pack
                .langs
                .iter()
                .find(|c| language::base_language(c) == base)
            {
                return Some((idx, found.clone()));
            }
        }
        None
    }

    /// Build the candidate list passed to `tinylid::Model::detect`.
    fn lid_candidates(&self) -> Vec<String> {
        if is_auto_zh_en(&self.model_id) {
            return vec!["zh".to_string(), "en".to_string()];
        }
        let mut out = Vec::new();
        for pack in &self.packs {
            for code in &pack.langs {
                // Keep distinct Kurdish variants (`ku-Kurmanji`, `ku-Sorani`) and
                // Norwegian variants (`no-Bokmål`, `no-Nynorsk`); fold pure script
                // variants to base so tinylid scores spoken languages cleanly.
                let candidate = if code.eq_ignore_ascii_case("no-Nynorsk") {
                    "nn".to_string()
                } else if code.starts_with("ku-") {
                    code.clone()
                } else {
                    language::base_language(code)
                };
                if !candidate.is_empty() && !out.iter().any(|c| c == &candidate) {
                    out.push(candidate);
                }
            }
        }
        out
    }

    /// Fallback `(pack_idx, model_lang, effective_app_lang)` when detection
    /// cannot determine the language (e.g. very short/quiet clip).
    fn fallback_pack_and_lang(&self, settings: &AppSettings) -> (usize, String, String) {
        if is_auto_zh_en(&self.model_id) {
            let zh_code = match settings.chinese_script {
                ChineseScript::Traditional => "zh-Hant",
                ChineseScript::Auto | ChineseScript::Simplified => "zh-Hans",
            };
            if let Some((idx, code)) = self.resolve_pack_and_lang(zh_code, settings.chinese_script)
            {
                return (idx, code.clone(), code);
            }
        }
        let code = self
            .packs
            .first()
            .and_then(|p| p.langs.first())
            .cloned()
            .unwrap_or_else(|| "en".to_string());
        let app_lang = language::app_language_code(&code);
        (0, code, app_lang)
    }

    /// Choose `(pack_idx, tinyasr_lang_code, effective_app_lang)` for an audio
    /// buffer, honoring explicit user selection first and falling back to
    /// TinyLID when in `auto` mode.
    pub fn choose_pack_and_lang(
        &self,
        audio: &[f32],
        settings: &AppSettings,
    ) -> (usize, String, String) {
        let effective = language::effective_language(
            &settings.selected_language,
            &self.ui_languages,
            self.supports_language_detection,
        );
        if effective != language::AUTO {
            if let Some((idx, code)) =
                self.resolve_pack_and_lang(&effective, settings.chinese_script)
            {
                return (idx, code, effective);
            }
        }

        if let Some(lid) = &self.lid {
            let candidates = self.lid_candidates();
            let refs: Vec<&str> = candidates.iter().map(|s| s.as_str()).collect();
            if let Some((detected, prob)) = lid.detect(audio, &refs) {
                debug!(
                    "TinyLID detected '{}' (p={:.2}) for model '{}'",
                    detected, prob, self.model_id
                );
                if let Some((idx, code)) =
                    self.resolve_pack_and_lang(&detected, settings.chinese_script)
                {
                    let app_lang = if language::base_language(&code) == "zh" {
                        code.clone()
                    } else {
                        language::app_language_code(&code)
                    };
                    return (idx, code, app_lang);
                }
            }
        }

        self.fallback_pack_and_lang(settings)
    }

    /// Whether the language is already fixed before audio arrives (so live
    /// streaming can start immediately on frame 0 without waiting for LID).
    pub fn fixed_pack_and_lang(&self, settings: &AppSettings) -> Option<(usize, String, String)> {
        let effective = language::effective_language(
            &settings.selected_language,
            &self.ui_languages,
            self.supports_language_detection,
        );
        if effective == language::AUTO && self.lid.is_some() && self.supports_language_detection {
            return None;
        }
        if let Some((idx, code)) = self.resolve_pack_and_lang(&effective, settings.chinese_script) {
            return Some((idx, code, effective));
        }
        Some(self.fallback_pack_and_lang(settings))
    }

    /// Transcribe a finished recording in full-context batch mode using
    /// `tinyasr::Transcription`, respecting `cancel` between decoded pieces.
    pub fn transcribe_batch(
        &self,
        audio: &[f32],
        settings: &AppSettings,
        hints: &[String],
        cancel: Option<&CancelToken>,
    ) -> Result<(String, TinyAsrDecodeFacts)> {
        if cancel.is_some_and(CancelToken::is_cancelled) {
            return Err(anyhow::Error::new(TranscriptionCancelled));
        }
        let _guard = self.infer_lock.lock().unwrap_or_else(|e| e.into_inner());
        if cancel.is_some_and(CancelToken::is_cancelled) {
            return Err(anyhow::Error::new(TranscriptionCancelled));
        }

        let (pack_idx, tiny_lang, effective_lang) = self.choose_pack_and_lang(audio, settings);
        self.transcribe_batch_locked(pack_idx, &tiny_lang, &effective_lang, audio, hints, cancel)
    }

    /// Internal batch decode on a pre-selected pack when the caller already
    /// holds [`Self::lock_inference`] (used by short-utterance live-stream
    /// finalization).
    pub fn transcribe_batch_unlocked(
        &self,
        pack_idx: usize,
        tiny_lang: &str,
        effective_lang: &str,
        audio: &[f32],
        hints: &[String],
        cancel: Option<&CancelToken>,
    ) -> Result<(String, TinyAsrDecodeFacts)> {
        self.transcribe_batch_locked(pack_idx, tiny_lang, effective_lang, audio, hints, cancel)
    }

    fn transcribe_batch_locked(
        &self,
        pack_idx: usize,
        tiny_lang: &str,
        effective_lang: &str,
        audio: &[f32],
        hints: &[String],
        cancel: Option<&CancelToken>,
    ) -> Result<(String, TinyAsrDecodeFacts)> {
        let pack = self
            .packs
            .get(pack_idx)
            .ok_or_else(|| anyhow::anyhow!("Invalid TinyASR pack index {}", pack_idx))?;

        let mut tr = tinyasr::Transcription::new(&pack.models, tiny_lang, tinyasr::DEFAULT_BEAM)
            .map_err(|e| anyhow::anyhow!("TinyASR transcription init failed: {}", e))?;

        let phrase_refs: Vec<&str> = hints
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        let words_biased = !phrase_refs.is_empty();
        if words_biased {
            tr.set_context_phrases(&phrase_refs, tinyasr::DEFAULT_CONTEXT_SCORE);
        }

        tr.push(audio);
        tr.finish();

        let mut all_words: Vec<tinyasr::Word> = Vec::new();
        for piece in tr {
            if cancel.is_some_and(CancelToken::is_cancelled) {
                return Err(anyhow::Error::new(TranscriptionCancelled));
            }
            all_words.extend(piece);
        }

        let text = join_words(&all_words);
        let facts = TinyAsrDecodeFacts {
            words_biased,
            effective_language: effective_lang.to_string(),
            languages: self.ui_languages.clone(),
        };
        Ok((text, facts))
    }

    /// Acquire the inference mutex for the duration of a live streaming worker.
    pub fn lock_inference(&self) -> std::sync::MutexGuard<'_, ()> {
        self.infer_lock.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Thread-safe runtime holder owned by [`crate::managers::transcription::TranscriptionManager`].
#[derive(Clone, Default)]
pub struct TinyAsrRuntime {
    state: Arc<Mutex<Option<Arc<ActiveTinyAsr>>>>,
    infer_lock: Arc<Mutex<()>>,
}

impl TinyAsrRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_loaded(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_some()
    }

    pub fn active(&self) -> Option<Arc<ActiveTinyAsr>> {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn unload(&self) {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(prev) = guard.take() {
            debug!("Unloaded TinyASR model '{}'", prev.model_id);
        }
    }

    /// Load a TinyASR model (single pack or ZH+EN auto bundle) from `<models_dir>/tinyasr/`.
    pub fn load(&self, model_id: &str, models_dir: &Path) -> Result<Arc<ActiveTinyAsr>> {
        let dir = tinyasr_dir(models_dir);
        let vad_path = dir.join(ASSET_VAD.filename);
        if !vad_path.is_file() {
            return Err(anyhow::anyhow!(
                "TinyASR VAD file missing ({}); please re-download the model.",
                vad_path.display()
            ));
        }

        let required = required_packs(model_id)
            .ok_or_else(|| anyhow::anyhow!("Unknown TinyASR model id: {}", model_id))?;

        let para_path = dir.join(ASSET_PARA.filename);
        let has_para = para_path.is_file();

        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(1, 4);

        let mut packs = Vec::with_capacity(required.len());
        for spec in &required {
            let tzf_path = dir.join(spec.tzf_filename);
            if !tzf_path.is_file() {
                return Err(anyhow::anyhow!(
                    "TinyASR pack file missing ({}); please re-download the model.",
                    tzf_path.display()
                ));
            }
            let mut models = tinyasr::Models::load_file(&tzf_path, &vad_path).map_err(|e| {
                anyhow::anyhow!("Failed to load TinyASR pack {}: {}", spec.tzf_filename, e)
            })?;
            models.set_threads(threads);
            if has_para {
                if let Err(e) = models.set_para_file(Some(&para_path)) {
                    warn!("Failed to attach TinyPar formatting model: {}", e);
                }
            }
            let langs: Vec<String> = models.langs().into_iter().map(str::to_string).collect();
            packs.push(LoadedPack {
                id: spec.id.to_string(),
                models: Arc::new(models),
                langs,
            });
        }

        let supports_lid = is_auto_zh_en(model_id)
            || required.iter().any(|pack| pack.supports_language_detection);

        let lid = if supports_lid {
            let lid_path = dir.join(ASSET_LID.filename);
            if lid_path.is_file() {
                let mut lid_model = tinyasr::lid::Model::from_file(&lid_path)
                    .map_err(|e| anyhow::anyhow!("Failed to load TinyLID model: {}", e))?;
                let vad_bytes = fs::read(&vad_path)?;
                if let Err(e) = lid_model.set_vad(&vad_bytes) {
                    warn!("Failed to attach Silero VAD to TinyLID: {}", e);
                }
                lid_model.set_threads(threads);
                Some(Arc::new(lid_model))
            } else {
                warn!(
                    "TinyLID file missing at {}; auto language detection disabled for {}",
                    lid_path.display(),
                    model_id
                );
                None
            }
        } else {
            None
        };

        let ui_languages = if is_auto_zh_en(model_id) {
            vec![
                "zh-Hans".to_string(),
                "zh-Hant".to_string(),
                "en".to_string(),
            ]
        } else {
            required[0]
                .ui_languages
                .iter()
                .map(|s| (*s).to_string())
                .collect()
        };

        let active = Arc::new(ActiveTinyAsr {
            model_id: model_id.to_string(),
            packs,
            lid,
            ui_languages,
            supports_language_detection: supports_lid,
            infer_lock: Arc::clone(&self.infer_lock),
        });

        info!(
            "Loaded TinyASR model '{}' (packs={}, threads={}, lid={}, para={})",
            model_id,
            active.packs.len(),
            threads,
            active.lid.is_some(),
            has_para,
        );

        *self.state.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::clone(&active));
        Ok(active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::managers::model::EngineType;

    #[test]
    fn catalog_contains_auto_bundle_and_all_38_packs() {
        let catalog = catalog_models();
        assert_eq!(catalog.len(), 39);
        assert_eq!(catalog[0].id, TINYASR_AUTO_ZH_EN_ID);
        assert!(catalog[0].is_recommended);
        assert!(catalog[0].supports_streaming);
        assert!(catalog[0].supports_language_detection);
        for item in &catalog {
            assert_eq!(item.engine_type, EngineType::TinyAsr);
            assert!(item.supports_streaming);
            assert!(!item.supported_languages.is_empty());
        }
    }

    #[test]
    fn join_words_respects_join_flag_and_paragraphs() {
        let w = |text: &str, join: bool| tinyasr::Word {
            text: text.to_string(),
            start: 0.0,
            end: 0.1,
            join,
        };
        let words = vec![
            w("你", false),
            w("好", true),
            w("，", true),
            w("Hello", false),
            w("world!", false),
            w("\n\n", true),
            w("Next", false),
        ];
        assert_eq!(join_words(&words), "你好， Hello world!\n\nNext");
    }

    #[test]
    fn tentative_spacing_preserves_word_boundaries() {
        let w = |text: &str, join: bool| tinyasr::Word {
            text: text.to_string(),
            start: 0.0,
            end: 0.1,
            join,
        };
        assert_eq!(
            format_live_tentative("Hello", &[w("world", false)], &[]),
            " world"
        );
        assert_eq!(
            format_live_tentative("你好", &[w("吗", true)], &[]),
            "吗"
        );
    }
}
