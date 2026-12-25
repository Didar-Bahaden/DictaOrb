//! downloader.rs — Streaming async downloader, local scanner, and Hugging Face GGML model search.

use crossbeam_channel::Sender;
use futures_util::StreamExt;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::types::{AppEvent, ModelSpec};

const USER_AGENT: &str = "DictaOrb/0.1.0 (https://github.com/Didar-Bahaden/dictaorb)";
const MIN_VALID_MODEL_BYTES: u64 = 10_000_000;

#[derive(Deserialize)]
struct HfTreeItem {
    path: String,
    #[serde(default)]
    size: u64,
    #[serde(rename = "type", default)]
    item_type: String,
}

#[derive(Deserialize)]
struct HfModelEntry {
    id: String,
    #[serde(default)]
    siblings: Vec<HfSibling>,
}

#[derive(Deserialize)]
struct HfSibling {
    rfilename: String,
}

pub struct Downloader;

impl Downloader {
    /// Checks whether a model file is present and valid (> 10 MB) in `models_dir`.
    pub fn is_model_present(models_dir: &Path, filename: &str) -> bool {
        let path = models_dir.join(filename);
        if !path.exists() {
            return false;
        }
        fs::metadata(&path)
            .map(|m| m.len() > MIN_VALID_MODEL_BYTES)
            .unwrap_or(false)
    }

    /// Returns the absolute path of a model file in `models_dir`.
    pub fn get_model_path(models_dir: &Path, filename: &str) -> PathBuf {
        models_dir.join(filename)
    }

    /// Deletes a downloaded model (and any leftover `.part` file) from `models_dir`.
    pub fn delete_model(models_dir: &Path, filename: &str) -> Result<(), String> {
        let target = models_dir.join(filename);
        let part = models_dir.join(format!("{filename}.part"));
        if part.exists() {
            let _ = fs::remove_file(&part);
        }
        if target.exists() {
            fs::remove_file(&target).map_err(|e| format!("Failed to delete {filename}: {e}"))?;
        }
        Ok(())
    }

    /// Discovers any `.bin` models already saved in `models_dir` that are not in the curated list.
    pub fn scan_custom_local_models(
        models_dir: &Path,
        known_filenames: &HashSet<String>,
    ) -> Vec<ModelSpec> {
        let mut custom = Vec::new();
        let Ok(entries) = fs::read_dir(models_dir) else {
            return custom;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.ends_with(".bin") || known_filenames.contains(name) {
                continue;
            }
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if size_bytes <= MIN_VALID_MODEL_BYTES {
                continue;
            }
            custom.push(ModelSpec {
                id: name.to_string(),
                title: format_model_title(name),
                filename: name.to_string(),
                download_url: String::new(),
                size_bytes,
                subtitle: "Local GGML model file in models folder.".to_string(),
                multilingual: !name.contains(".en"),
                is_custom: true,
            });
        }

        custom
    }

    /// Searches Hugging Face for compatible Whisper GGML `.bin` models (or inspects a direct `.bin` URL).
    pub fn search_ggml_models_async(query: String, sender: Sender<AppEvent>) {
        std::thread::spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    let _ = sender.send(AppEvent::SearchFailed(format!("Runtime error: {e}")));
                    return;
                }
            };

            rt.block_on(async move {
                match Self::search_worker(&query).await {
                    Ok(results) => {
                        let _ = sender.send(AppEvent::SearchCompleted(results));
                    }
                    Err(e) => {
                        let _ = sender.send(AppEvent::SearchFailed(e));
                    }
                }
            });
        });
    }

    async fn search_worker(raw_query: &str) -> Result<Vec<ModelSpec>, String> {
        let query = raw_query.trim();
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?;

        // Direct HTTPS `.bin` URL handling
        if query.starts_with("http://") {
            return Err("Only HTTPS URLs are supported for model downloads.".to_string());
        }
        if query.starts_with("https://") {
            let clean_url = query.split('?').next().unwrap_or(query);
            let raw_name = clean_url
                .rsplit('/')
                .next()
                .filter(|s| s.ends_with(".bin"))
                .ok_or_else(|| "URL must point directly to a .bin GGML model file.".to_string())?;
            let filename = sanitize_model_filename(raw_name)?;

            let resp = client
                .head(query)
                .send()
                .await
                .map_err(|e| format!("Failed to reach URL: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("URL returned status {}", resp.status()));
            }
            let size_bytes = resp.content_length().unwrap_or(0);

            return Ok(vec![ModelSpec {
                id: filename.clone(),
                title: format_model_title(&filename),
                filename: filename.clone(),
                download_url: query.to_string(),
                size_bytes,
                subtitle: "Direct GGML .bin URL import.".to_string(),
                multilingual: !filename.contains(".en"),
                is_custom: true,
            }]);
        }

        let needle = query.to_lowercase();
        let mut results = Vec::new();
        let mut seen = HashSet::new();

        // 1. Official `ggerganov/whisper.cpp` tree (exact sizes + verified GGML weights)
        let tree_url = "https://huggingface.co/api/models/ggerganov/whisper.cpp/tree/main";
        if let Ok(resp) = client.get(tree_url).send().await {
            if resp.status().is_success() {
                if let Ok(body) = resp.text().await {
                    if let Ok(items) = serde_json::from_str::<Vec<HfTreeItem>>(&body) {
                        for item in items {
                            if item.item_type != "file"
                                || !item.path.ends_with(".bin")
                                || item.path.starts_with("for-tests-")
                                || item.size < MIN_VALID_MODEL_BYTES
                            {
                                continue;
                            }
                            if needle.is_empty() || item.path.to_lowercase().contains(&needle) {
                                seen.insert(item.path.clone());
                                results.push(ModelSpec {
                                    id: item.path.clone(),
                                    title: format_model_title(&item.path),
                                    filename: item.path.clone(),
                                    download_url: format!(
                                        "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
                                        item.path
                                    ),
                                    size_bytes: item.size,
                                    subtitle: "Official ggerganov/whisper.cpp GGML weight."
                                        .to_string(),
                                    multilingual: !item.path.contains(".en"),
                                    is_custom: true,
                                });
                            }
                        }
                    }
                }
            }
        }

        // 2. Community Whisper GGML repos when a keyword is entered
        if !needle.is_empty() {
            let encoded = encode_query(&format!("{query} whisper ggml"));
            let search_url =
                format!("https://huggingface.co/api/models?search={encoded}&limit=10&full=true");
            if let Ok(resp) = client.get(&search_url).send().await {
                if resp.status().is_success() {
                    if let Ok(body) = resp.text().await {
                        if let Ok(models) = serde_json::from_str::<Vec<HfModelEntry>>(&body) {
                            for repo in models {
                                for sib in repo.siblings {
                                    let raw_fname = sib.rfilename;
                                    if !raw_fname.ends_with(".bin")
                                        || raw_fname.contains('/')
                                        || raw_fname.contains('\\')
                                        || raw_fname.starts_with("for-tests-")
                                        || (!raw_fname.contains("ggml")
                                            && !repo.id.to_lowercase().contains("whisper"))
                                    {
                                        continue;
                                    }
                                    let Ok(fname) = sanitize_model_filename(&raw_fname) else {
                                        continue;
                                    };
                                    let unique_key = format!("{}/{}", repo.id, fname);
                                    if seen.contains(&fname) || seen.contains(&unique_key) {
                                        continue;
                                    }
                                    seen.insert(unique_key.clone());
                                    results.push(ModelSpec {
                                        id: unique_key,
                                        title: format_model_title(&fname),
                                        filename: fname.clone(),
                                        download_url: format!(
                                            "https://huggingface.co/{}/resolve/main/{}",
                                            repo.id, fname
                                        ),
                                        size_bytes: 0,
                                        subtitle: format!("Community repo: {}", repo.id),
                                        multilingual: !fname.contains(".en"),
                                        is_custom: true,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        results.truncate(24);
        Ok(results)
    }

    /// Spawns an async background task to download `spec` with live progress updates.
    pub fn download_model_async(models_dir: PathBuf, spec: ModelSpec, sender: Sender<AppEvent>) {
        std::thread::spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    let _ = sender.send(AppEvent::DownloadFailed {
                        model_id: spec.id.clone(),
                        error: format!("Failed to create async runtime: {e}"),
                    });
                    return;
                }
            };

            rt.block_on(async move {
                if let Err(e) = Self::download_worker(&models_dir, &spec, &sender).await {
                    let _ = sender.send(AppEvent::DownloadFailed {
                        model_id: spec.id.clone(),
                        error: e,
                    });
                }
            });
        });
    }

    async fn download_worker(
        models_dir: &Path,
        spec: &ModelSpec,
        sender: &Sender<AppEvent>,
    ) -> Result<(), String> {
        if !spec.download_url.starts_with("https://") {
            return Err("Refusing to download model over an insecure non-HTTPS URL.".to_string());
        }
        let safe_filename = sanitize_model_filename(&spec.filename)?;

        if !models_dir.exists() {
            fs::create_dir_all(models_dir)
                .map_err(|e| format!("Failed to create models directory: {e}"))?;
        }

        let target_path = models_dir.join(&safe_filename);
        let part_path = models_dir.join(format!("{safe_filename}.part"));

        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .build()
            .map_err(|e| format!("Failed to create HTTP client: {e}"))?;

        let response = client
            .get(&spec.download_url)
            .send()
            .await
            .map_err(|e| format!("Failed to connect to Hugging Face: {e}"))?;

        if !response.status().is_success() {
            return Err(format!("Server returned status: {}", response.status()));
        }

        let total_bytes = response.content_length().unwrap_or(spec.size_bytes);
        let mut file = File::create(&part_path)
            .map_err(|e| format!("Failed to create temporary file: {e}"))?;

        let mut downloaded_bytes: u64 = 0;
        let mut stream = response.bytes_stream();
        let mut last_reported_bytes: u64 = 0;

        while let Some(chunk_result) = stream.next().await {
            let chunk = match chunk_result {
                Ok(chunk) => chunk,
                Err(e) => {
                    drop(file);
                    let _ = fs::remove_file(&part_path);
                    return Err(format!("Download stream error: {e}"));
                }
            };
            if let Err(e) = file.write_all(&chunk) {
                drop(file);
                let _ = fs::remove_file(&part_path);
                return Err(format!("Failed to write to file: {e}"));
            }

            downloaded_bytes += chunk.len() as u64;

            if downloaded_bytes.saturating_sub(last_reported_bytes) > 262_144
                || downloaded_bytes == total_bytes
            {
                last_reported_bytes = downloaded_bytes;
                let _ = sender.send(AppEvent::DownloadProgress {
                    model_id: spec.id.clone(),
                    downloaded: downloaded_bytes,
                    total: total_bytes,
                });
            }
        }

        if let Err(e) = file.flush() {
            drop(file);
            let _ = fs::remove_file(&part_path);
            return Err(format!("Failed to flush file: {e}"));
        }
        drop(file);

        if downloaded_bytes < MIN_VALID_MODEL_BYTES {
            let _ = fs::remove_file(&part_path);
            return Err("Downloaded file is too small to be a valid GGML model.".to_string());
        }

        if target_path.exists() {
            let _ = fs::remove_file(&target_path);
        }
        fs::rename(&part_path, &target_path)
            .map_err(|e| format!("Failed to save final model file: {e}"))?;

        let _ = sender.send(AppEvent::DownloadFinished(spec.id.clone()));
        Ok(())
    }
}

/// Validates and strips any unsafe characters from a remote GGML `.bin` filename.
pub fn sanitize_model_filename(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed
            .bytes()
            .any(|b| b < 0x20 || matches!(b, b'<' | b'>' | b'"' | b'|' | b'?' | b'*'))
    {
        return Err(format!("Unsafe model filename rejected: {trimmed}"));
    }
    if !trimmed.ends_with(".bin") {
        return Err("Model filename must end with .bin.".to_string());
    }
    Ok(trimmed.to_string())
}

fn format_model_title(filename: &str) -> String {
    filename
        .trim_start_matches("ggml-")
        .trim_end_matches(".bin")
        .replace('-', " ")
}

fn encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(byte as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_accepts_valid_ggml_filename() {
        assert_eq!(
            sanitize_model_filename("ggml-large-v3-turbo-q5_0.bin").unwrap(),
            "ggml-large-v3-turbo-q5_0.bin"
        );
    }

    #[test]
    fn sanitize_rejects_traversal_and_invalid_windows_chars() {
        assert!(sanitize_model_filename("../evil.bin").is_err());
        assert!(sanitize_model_filename("sub/dir.bin").is_err());
        assert!(sanitize_model_filename("sub\\dir.bin").is_err());
        assert!(sanitize_model_filename("C:model.bin").is_err());
        assert!(sanitize_model_filename("model?v=1.bin").is_err());
        assert!(sanitize_model_filename("model.exe").is_err());
    }

    #[test]
    fn format_model_title_cleans_prefix_and_extension() {
        assert_eq!(format_model_title("ggml-base.en.bin"), "base.en");
        assert_eq!(
            format_model_title("ggml-large-v3-turbo.bin"),
            "large v3 turbo"
        );
    }
}
