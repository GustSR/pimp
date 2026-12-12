// cache.rs - Cache management for lyrics and offset data

use crate::types::{LyricsData, TrackOffsetData, Result, AppError};
use crate::config::AppConfig;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use chrono::{DateTime, Utc, Duration};
use lru::LruCache;
use std::num::NonZeroUsize;
use tokio::sync::RwLock;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedLyrics {
    data: LyricsData,
    expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredTranslation {
    lang: String,
    lines: Vec<String>,
    /// Só para conferência manual: "artista - título" da primeira vez que foi traduzida.
    title: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct CacheManager {
    memory_cache: RwLock<LruCache<String, CachedLyrics>>,
    offset_cache: RwLock<HashMap<String, TrackOffsetData>>,
    cache_dir: PathBuf,
    cache_duration: Duration,
}

impl CacheManager {
    pub fn new(config: &AppConfig) -> Result<Self> {
        let cache_dir = AppConfig::cache_dir()?;
        std::fs::create_dir_all(&cache_dir)?;

        let cache_duration = Duration::hours(config.lyrics.cache_duration_hours as i64);
        Ok(Self::with_dir(cache_dir, cache_duration))
    }

    fn with_dir(cache_dir: PathBuf, cache_duration: Duration) -> Self {
        // Memory cache for 50 recent lyrics
        let memory_cache = LruCache::new(NonZeroUsize::new(50).unwrap());

        Self {
            memory_cache: RwLock::new(memory_cache),
            offset_cache: RwLock::new(HashMap::new()),
            cache_dir,
            cache_duration,
        }
    }

    pub async fn init(&self) -> Result<()> {
        // Load offset cache from disk
        self.load_offset_cache().await?;
        Ok(())
    }

    // Lyrics cache methods
    pub async fn get_lyrics(&self, artist: &str, title: &str) -> Option<LyricsData> {
        let key = self.lyrics_cache_key(artist, title);

        // Check memory cache first
        {
            let mut cache = self.memory_cache.write().await;
            if let Some(cached) = cache.get(&key) {
                if cached.expires_at > Utc::now() {
                    return Some(cached.data.clone());
                } else {
                    // Remove expired entry
                    cache.pop(&key);
                }
            }
        }

        // Check disk cache
        if let Ok(cached) = self.load_lyrics_from_disk(&key).await {
            if cached.expires_at > Utc::now() {
                // Add back to memory cache
                let mut cache = self.memory_cache.write().await;
                cache.put(key, cached.clone());
                return Some(cached.data);
            }
        }

        None
    }

    pub async fn store_lyrics(&self, artist: &str, title: &str, lyrics: LyricsData) -> Result<()> {
        let key = self.lyrics_cache_key(artist, title);
        let expires_at = Utc::now() + self.cache_duration;

        let cached = CachedLyrics {
            data: lyrics,
            expires_at,
        };

        // Store in memory cache
        {
            let mut cache = self.memory_cache.write().await;
            cache.put(key.clone(), cached.clone());
        }

        // Store on disk
        self.save_lyrics_to_disk(&key, &cached).await?;

        Ok(())
    }

    // Offset cache methods
    pub async fn get_track_offset(&self, artist: &str, title: &str) -> Option<TrackOffsetData> {
        let key = self.track_key(artist, title);
        let cache = self.offset_cache.read().await;
        cache.get(&key).cloned()
    }

    pub async fn store_track_offset(&self, artist: &str, title: &str, offset_data: TrackOffsetData) -> Result<()> {
        let key = self.track_key(artist, title);

        {
            let mut cache = self.offset_cache.write().await;
            cache.insert(key, offset_data);
        }

        // Save to disk
        self.save_offset_cache().await?;

        Ok(())
    }
    pub async fn update_global_offset(&self, artist: &str, title: &str, offset: i32) -> Result<()> {
        let key = self.track_key(artist, title);

        {
            let mut cache = self.offset_cache.write().await;
            let entry = cache.entry(key.clone()).or_insert_with(|| TrackOffsetData {
                anchors: Vec::new(),
                global_offset: 0,
                track_id: key.clone(),
                last_modified: chrono::Utc::now(),
            });
            entry.global_offset = offset;
            entry.last_modified = chrono::Utc::now();
        }

        self.save_offset_cache().await?;
        Ok(())
    }

    // Private helper methods
    fn lyrics_cache_key(&self, artist: &str, title: &str) -> String {
        format!("{}_{}",
            artist.to_lowercase().replace(' ', "_"),
            title.to_lowercase().replace(' ', "_")
        )
    }

    fn track_key(&self, artist: &str, title: &str) -> String {
        format!("{} - {}", artist, title)
    }

    async fn load_lyrics_from_disk(&self, key: &str) -> Result<CachedLyrics> {
        let file_path = self.cache_dir.join(format!("{}.json", key));
        let content = tokio::fs::read_to_string(file_path).await?;
        let cached: CachedLyrics = serde_json::from_str(&content)?;
        Ok(cached)
    }

    async fn save_lyrics_to_disk(&self, key: &str, cached: &CachedLyrics) -> Result<()> {
        let file_path = self.cache_dir.join(format!("{}.json", key));
        let content = serde_json::to_string_pretty(cached)?;
        tokio::fs::write(file_path, content).await?;
        Ok(())
    }

    async fn load_offset_cache(&self) -> Result<()> {
        let file_path = self.cache_dir.join("offsets.json");

        if file_path.exists() {
            let content = tokio::fs::read_to_string(file_path).await?;
            let cache_data: HashMap<String, TrackOffsetData> = serde_json::from_str(&content)?;

            let mut cache = self.offset_cache.write().await;
            *cache = cache_data;
        }

        Ok(())
    }

    async fn save_offset_cache(&self) -> Result<()> {
        let file_path = self.cache_dir.join("offsets.json");

        let cache = self.offset_cache.read().await;
        let content = serde_json::to_string_pretty(&*cache)?;
        drop(cache);

        tokio::fs::write(file_path, content).await?;
        Ok(())
    }

    // Traduções guardadas pelo conteúdo da letra (pasta própria, sem prazo de validade).
    // Não são apagadas com a limpeza da letra: traduzir de novo custa tempo e cota.
    pub fn translations_dir(&self) -> PathBuf {
        self.cache_dir.join("traducoes")
    }

    pub async fn get_translation(&self, key: &str) -> Option<Vec<String>> {
        let path = self.translations_dir().join(format!("{}.json", key));
        let content = tokio::fs::read_to_string(path).await.ok()?;
        let stored: StoredTranslation = serde_json::from_str(&content).ok()?;
        if stored.lines.is_empty() {
            return None;
        }
        Some(stored.lines)
    }

    pub async fn store_translation(&self, key: &str, lines: &[String], title: &str) -> Result<()> {
        let dir = self.translations_dir();
        tokio::fs::create_dir_all(&dir).await?;
        let stored = StoredTranslation {
            lang: "pt-BR".to_string(),
            lines: lines.to_vec(),
            title: title.to_string(),
            created_at: Utc::now(),
        };
        let content = serde_json::to_string_pretty(&stored)?;
        tokio::fs::write(dir.join(format!("{}.json", key)), content).await?;
        Ok(())
    }

    /// Aproveita as traduções que já estão nos arquivos de letra, inclusive os expirados.
    /// Assim, o que já foi traduzido antes desta versão não é traduzido de novo.
    pub async fn import_legacy_translations(&self) -> Result<usize> {
        if !self.cache_dir.exists() {
            return Ok(0);
        }
        let mut imported = 0;
        let mut entries = tokio::fs::read_dir(&self.cache_dir).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
            if stem == "offsets" {
                continue;
            }
            let Ok(content) = tokio::fs::read_to_string(&path).await else { continue };
            let Ok(cached) = serde_json::from_str::<CachedLyrics>(&content) else { continue };
            let Some(translation) = cached.data.translation.as_ref() else { continue };
            if cached.data.blocks.is_empty() || translation.lines.len() != cached.data.blocks.len() {
                continue;
            }
            let texts: Vec<String> = cached.data.blocks.iter().map(|b| b.text.clone()).collect();
            let key = crate::translation::content_key(&texts);
            if self.get_translation(&key).await.is_none() {
                self.store_translation(&key, &translation.lines, &stem).await?;
                imported += 1;
            }
        }
        Ok(imported)
    }

    pub async fn clear_lyrics_cache(&self) -> Result<()> {
        // Clear memory cache
        {
            let mut cache = self.memory_cache.write().await;
            cache.clear();
        }

        // Clear disk cache
        let cache_dir = &self.cache_dir;
        if cache_dir.exists() {
            let mut entries = tokio::fs::read_dir(cache_dir).await?;
            while let Some(entry) = entries.next_entry().await? {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("json")
                    && path.file_stem().and_then(|s| s.to_str()) != Some("offsets") {
                    tokio::fs::remove_file(path).await?;
                }
            }
        }

        Ok(())
    }
}