// sync_engine.rs - Core synchronization engine

use crate::types::{TrackInfo, LyricsData, SyncState, OffsetAnchor, TrackOffsetData, Result};
use crate::cache::CacheManager;
use crate::lyrics::LyricsClient;
use crate::config::AppConfig;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn, debug};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Debug)]
pub struct SyncEngine {
    cache: Arc<CacheManager>,
    lyrics_client: Arc<LyricsClient>,
    state: Arc<RwLock<SyncEngineState>>,
    user_lock_until: Arc<RwLock<Option<Instant>>>,
    app_handle: Option<AppHandle>,
}

#[derive(Debug, Clone)]
struct SyncEngineState {
    current_track: Option<TrackInfo>,
    lyrics: Option<LyricsData>,
    current_block_index: i32,
    global_offset: i32,
    is_paused: bool,
    user_has_scrolled: bool,
    last_progress_update: Option<Instant>,
}

impl Default for SyncEngineState {
    fn default() -> Self {
        Self {
            current_track: None,
            lyrics: None,
            current_block_index: -1,
            global_offset: 0,
            is_paused: false,
            user_has_scrolled: false,
            last_progress_update: None,
        }
    }
}

impl SyncEngine {
    pub fn new() -> Self {
        let config = AppConfig::load().unwrap_or_default();
        let cache = Arc::new(CacheManager::new(&config).expect("Failed to create cache manager"));
        let lyrics_client = Arc::new(LyricsClient::new(&config));

        Self {
            cache,
            lyrics_client,
            state: Arc::new(RwLock::new(SyncEngineState::default())),
            user_lock_until: Arc::new(RwLock::new(None)),
            app_handle: None,
        }
    }

    pub fn with_app_handle(mut self, app_handle: AppHandle) -> Self {
        self.app_handle = Some(app_handle);
        self
    }

    fn emit_event<T: serde::Serialize + Clone>(&self, event: &str, payload: T) {
        emit_app_event(self.app_handle.as_ref(), event, payload);
    }

    pub async fn initialize(&self) -> Result<()> {
        info!("Initializing sync engine...");
        self.cache.init().await?;
        match self.cache.import_legacy_translations().await {
            Ok(0) => {}
            Ok(n) => info!("{} tradução(ões) existente(s) aproveitada(s) do cache de letras", n),
            Err(e) => warn!("Não foi possível importar traduções antigas: {}", e),
        }
        Ok(())
    }

    pub async fn update_track(&self, track: TrackInfo) -> Result<()> {
        let mut state = self.state.write().await;

        // Check if this is a new track
        let is_new_track = state.current_track.as_ref()
            .map(|current| current.id != track.id)
            .unwrap_or(true);

        if is_new_track {
            info!("New track detected: {} - {}", track.artist, track.name);

            // Reset state for new track
            state.current_track = Some(track.clone());
            state.lyrics = None;
            state.current_block_index = -1;
            state.user_has_scrolled = false;
            state.is_paused = !track.is_playing;

            // Load cached offset for this track
            if let Some(offset_data) = self.cache.get_track_offset(&track.artist, &track.name).await {
                state.global_offset = offset_data.global_offset;
                debug!("Loaded cached offset: {}ms", offset_data.global_offset);
            } else {
                state.global_offset = 0;
            }

            // Emit track change event
            self.emit_event("track_changed", &track);

            drop(state); // Release the write lock

            // Fetch lyrics in background so the caller does not wait on the network
            self.spawn_fetch_lyrics(track.id.clone(), track.artist.clone(), track.name.clone());
        } else {
            // Update existing track info (progress, play state, etc.)
            state.current_track = Some(track.clone());
            state.is_paused = !track.is_playing;
            info!("🎮 Updated is_paused: {} (is_playing: {})", state.is_paused, track.is_playing);
        }

        Ok(())
    }

    pub async fn update_progress(&self, progress_ms: u64) -> Result<()> {
        // Check if user lock is active
        {
            let user_lock = self.user_lock_until.read().await;
            if let Some(lock_until) = *user_lock {
                if Instant::now() < lock_until {
                    debug!("Ignoring progress update due to active user lock");
                    return Ok(());
                }
            }
        }

        let mut state = self.state.write().await;

        if let Some(ref lyrics) = state.lyrics {
            if !lyrics.blocks.is_empty() {
                // Apply offset
                let adjusted_progress = (progress_ms as i64 + state.global_offset as i64).max(0) as u64;

                // Find current block
                let new_block_index = self.find_current_block_index(&lyrics.blocks, adjusted_progress);

                if new_block_index != state.current_block_index {
                    debug!("Block changed: {} -> {} (offset: {}ms, progress: {}ms)",
                        state.current_block_index, new_block_index, state.global_offset, progress_ms);
                    state.current_block_index = new_block_index;

                    // Reset scroll state when block changes naturally
                    if !state.user_has_scrolled {
                        // Auto-scroll to current block
                    }
                }
            }
        }

        state.last_progress_update = Some(Instant::now());

        Ok(())
    }

    pub async fn adjust_offset(&mut self, delta: i32) -> Result<i32> {
        info!("Adjusting offset by {}ms", delta);

        let mut state = self.state.write().await;

        if let Some(ref track) = state.current_track {
            let artist = track.artist.clone();
            let name = track.name.clone();
            let new_offset = state.global_offset + delta;
            state.global_offset = new_offset;

            // Set user lock for 5 seconds to prevent automatic updates
            {
                let mut user_lock = self.user_lock_until.write().await;
                *user_lock = Some(Instant::now() + Duration::from_secs(5));
            }

            // Save to cache
            let offset_data = TrackOffsetData {
                anchors: Vec::new(), // TODO: Implement anchor points
                global_offset: new_offset,
                track_id: format!("{}:{}", artist, name),
                last_modified: chrono::Utc::now(),
            };

            self.cache.store_track_offset(&artist, &name, offset_data).await?;

            info!("Offset adjusted to {}ms for {} - {}", new_offset, artist, name);

            // Force immediate recalculation
            if let Some(ref track) = state.current_track {
                if let Some(ref lyrics) = state.lyrics {
                    let adjusted_progress = (track.progress_ms as i64 + new_offset as i64).max(0) as u64;
                    let new_block_index = self.find_current_block_index(&lyrics.blocks, adjusted_progress);
                    state.current_block_index = new_block_index;
                }
            }

            Ok(new_offset)
        } else {
            warn!("No current track for offset adjustment");
            Ok(0)
        }
    }

    pub async fn reset_offset(&mut self) -> Result<i32> {
        info!("Resetting offset to 0");

        let mut state = self.state.write().await;

        if let Some(ref track) = state.current_track {
            let artist = track.artist.clone();
            let name = track.name.clone();
            let progress_ms = track.progress_ms;
            state.global_offset = 0;

            // Clear cached offset
            let offset_data = TrackOffsetData {
                anchors: Vec::new(),
                global_offset: 0,
                track_id: format!("{}:{}", artist, name),
                last_modified: chrono::Utc::now(),
            };

            self.cache.store_track_offset(&artist, &name, offset_data).await?;

            // Force immediate recalculation
            if let Some(ref lyrics) = state.lyrics {
                let new_block_index = self.find_current_block_index(&lyrics.blocks, progress_ms);
                state.current_block_index = new_block_index;
            }

            info!("Offset reset for {} - {}", artist, name);
            Ok(0)
        } else {
            Ok(0)
        }
    }

    pub async fn get_state(&self) -> SyncState {
        let mut state = self.state.write().await;
        info!("🔍 get_state called - is_paused: {}", state.is_paused);

        // Recalcula o bloco atual sempre que get_state é chamado
        if let (Some(ref track), Some(ref lyrics)) = (&state.current_track, &state.lyrics) {
            let adjusted_progress = (track.progress_ms as i64 + state.global_offset as i64).max(0) as u64;
            let new_block_index = self.find_current_block_index(&lyrics.blocks, adjusted_progress);
            state.current_block_index = new_block_index;
        }

        SyncState {
            current_track: state.current_track.clone(),
            lyrics: state.lyrics.clone(),
            current_block_index: state.current_block_index,
            global_offset: state.global_offset,
            is_paused: state.is_paused,
            user_has_scrolled: state.user_has_scrolled,
        }
    }

    pub async fn fetch_lyrics(&mut self, artist: &str, title: &str) -> Result<Option<LyricsData>> {
        // Se a faixa atual já tem letra no estado (buscada pelo back, possivelmente já traduzida),
        // não busca de novo: uma segunda busca sobrescreveria a tradução em andamento.
        {
            let state = self.state.read().await;
            if let (Some(track), Some(lyrics)) = (state.current_track.as_ref(), state.lyrics.as_ref()) {
                if track.artist == artist && track.name == title {
                    return Ok(Some(lyrics.clone()));
                }
            }
        }

        // Check cache first
        if let Some(mut cached_lyrics) = self.cache.get_lyrics(artist, title).await {
            info!("Lyrics found in cache for {} - {}", artist, title);
            attach_stored_translation(&self.cache, &mut cached_lyrics).await;

            // Update state with cached lyrics
            {
                let mut state = self.state.write().await;
                state.lyrics = Some(cached_lyrics.clone());
                state.current_block_index = -1;
            }

            return Ok(Some(cached_lyrics));
        }

        // Fetch from LRCLIB
        match self.lyrics_client.search_lyrics(artist, title).await {
            Ok(Some(mut lyrics)) => {
                attach_stored_translation(&self.cache, &mut lyrics).await;
                info!("Lyrics fetched from LRCLIB for {} - {} ({})", artist, title, lyrics.source);

                // Cache the lyrics
                if let Err(e) = self.cache.store_lyrics(artist, title, lyrics.clone()).await {
                    warn!("Failed to cache lyrics: {}", e);
                }

                // Update state
                {
                    let mut state = self.state.write().await;
                    state.lyrics = Some(lyrics.clone());
                    state.current_block_index = -1;
                }

                Ok(Some(lyrics))
            }
            Ok(None) => {
                warn!("No lyrics found for {} - {}", artist, title);
                Ok(None)
            }
            Err(e) => {
                warn!("Error fetching lyrics for {} - {}: {}", artist, title, e);
                Err(e)
            }
        }
    }

    fn spawn_fetch_lyrics(&self, track_id: String, artist: String, title: String) {
        let cache = self.cache.clone();
        let lyrics_client = self.lyrics_client.clone();
        let state = self.state.clone();
        let app_handle = self.app_handle.clone();
        let state_for_tr = self.state.clone();
        let cache_for_tr = self.cache.clone();
        let app_for_tr = self.app_handle.clone();

        tauri::async_runtime::spawn(async move {
            let lyrics = match lookup_lyrics(&cache, &lyrics_client, &artist, &title).await {
                Ok(Some(lyrics)) => lyrics,
                Ok(None) => return,
                Err(e) => {
                    warn!("Error fetching lyrics for {} - {}: {}", artist, title, e);
                    return;
                }
            };

            let mut state = state.write().await;
            // Discard lyrics that arrived after the user already moved to another track
            if state.current_track.as_ref().map(|t| t.id.as_str()) != Some(track_id.as_str()) {
                debug!("Track changed before lyrics arrived, discarding lyrics for {} - {}", artist, title);
                return;
            }
            state.lyrics = Some(lyrics.clone());
            state.current_block_index = -1;
            drop(state);

            emit_app_event(app_handle.as_ref(), "lyrics_found", &lyrics);
            spawn_translation(state_for_tr, cache_for_tr, app_for_tr);
        });
    }

    fn find_current_block_index(&self, blocks: &[crate::types::LyricsBlock], progress_ms: u64) -> i32 {
        if blocks.is_empty() {
            return -1;
        }

        // If before first block, show first block
        if progress_ms < blocks[0].start {
            return 0;
        }

        // Find the current block
        for (i, block) in blocks.iter().enumerate() {
            if progress_ms >= block.start && progress_ms < block.end {
                return i as i32;
            }
        }

        // If after all blocks, show last block
        (blocks.len() - 1) as i32
    }

    /// Dispara a tradução da faixa atual (usado quando o usuário liga a opção no meio da música).
    pub fn start_translation(&self) {
        spawn_translation(self.state.clone(), self.cache.clone(), self.app_handle.clone());
    }

    pub async fn set_user_scrolled(&self, scrolled: bool) {
        let mut state = self.state.write().await;
        state.user_has_scrolled = scrolled;
    }

    // Public access to cache for clearing operations
    pub fn get_cache(&self) -> &Arc<CacheManager> {
        &self.cache
    }
}

/// Anexa a tradução guardada pelo conteúdo da letra, se houver. Não chama a IA.
async fn attach_stored_translation(cache: &CacheManager, lyrics: &mut LyricsData) {
    if lyrics.blocks.is_empty() {
        return;
    }
    let already = lyrics
        .translation
        .as_ref()
        .map(|t| t.lines.len() == lyrics.blocks.len())
        .unwrap_or(false);
    if already {
        return;
    }
    let texts: Vec<String> = lyrics.blocks.iter().map(|b| b.text.clone()).collect();
    let key = crate::translation::content_key(&texts);
    if let Some(lines) = cache.get_translation(&key).await {
        if lines.len() == lyrics.blocks.len() {
            lyrics.translation = Some(crate::types::Translation {
                lang: "pt-BR".to_string(),
                lines,
            });
        }
    }
}

// Cache first, then LRCLIB (stores the result in the cache)
async fn lookup_lyrics(cache: &CacheManager, lyrics_client: &LyricsClient, artist: &str, title: &str) -> Result<Option<LyricsData>> {
    if let Some(mut cached_lyrics) = cache.get_lyrics(artist, title).await {
        info!("Lyrics found in cache for {} - {}", artist, title);
        attach_stored_translation(cache, &mut cached_lyrics).await;
        return Ok(Some(cached_lyrics));
    }

    match lyrics_client.search_lyrics(artist, title).await {
        Ok(Some(mut lyrics)) => {
            attach_stored_translation(cache, &mut lyrics).await;
            info!("Lyrics fetched from LRCLIB for {} - {} ({})", artist, title, lyrics.source);

            if let Err(e) = cache.store_lyrics(artist, title, lyrics.clone()).await {
                warn!("Failed to cache lyrics: {}", e);
            }

            Ok(Some(lyrics))
        }
        Ok(None) => {
            warn!("No lyrics found for {} - {}", artist, title);
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

fn emit_app_event<T: serde::Serialize + Clone>(app_handle: Option<&AppHandle>, event: &str, payload: T) {
    if let Some(app) = app_handle {
        info!("🔔 Emitting event: {}", event);
        if let Err(e) = app.emit(event, payload) {
            warn!("❌ Failed to emit event '{}': {}", event, e);
        } else {
            info!("✅ Event '{}' emitted successfully", event);
        }
    } else {
        warn!("❌ No app handle available to emit event '{}'", event);
    }
}

/// Traduz a letra da faixa atual em segundo plano, se a IA estiver ligada e configurada.
/// A tradução vai junto da letra (estado e cache), então não é refeita nas próximas vezes.
pub fn spawn_translation(
    state: Arc<tokio::sync::RwLock<SyncEngineState>>,
    cache: Arc<CacheManager>,
    app_handle: Option<AppHandle>,
) {
    let cfg = match AppConfig::load() {
        Ok(c) => c.translation,
        Err(_) => return,
    };
    if !cfg.enabled || !cfg.is_configured() {
        return;
    }

    tauri::async_runtime::spawn(async move {
        let (track_id, artist, title, lines) = {
            let s = state.read().await;
            let (Some(track), Some(lyrics)) = (s.current_track.as_ref(), s.lyrics.as_ref()) else {
                return;
            };
            let already = lyrics
                .translation
                .as_ref()
                .map(|t| t.lines.len() == lyrics.blocks.len())
                .unwrap_or(false);
            if already {
                return;
            }
            (
                track.id.clone(),
                track.artist.clone(),
                track.name.clone(),
                lyrics.blocks.iter().map(|b| b.text.clone()).collect::<Vec<_>>(),
            )
        };

        emit_translation_status(app_handle.as_ref(), &track_id, "translating", None);

        // Mesmo texto já traduzido antes (qualquer título, versão ou data): reaproveita, sem chamar a IA
        let key = crate::translation::content_key(&lines);
        let translated = match cache.get_translation(&key).await.filter(|stored| stored.len() == lines.len()) {
            Some(stored) => {
                info!("Tradução reaproveitada do cache para {} - {}", artist, title);
                stored
            }
            None => {
                let client = crate::translation::http_client();
                // Tenta de novo com espera crescente: uma falha momentânea do provedor não deixa a música sem tradução
                const WAITS_SECS: [u64; 3] = [0, 3, 8];
                let mut result = None;
                let mut last_error = String::new();
                for (attempt, wait) in WAITS_SECS.iter().enumerate() {
                    if *wait > 0 {
                        tokio::time::sleep(Duration::from_secs(*wait)).await;
                    }
                    // Se a faixa mudou enquanto esperava, desiste
                    if state.read().await.current_track.as_ref().map(|t| t.id.as_str()) != Some(track_id.as_str()) {
                        return;
                    }
                    match crate::translation::translate_lines(&client, &cfg, &lines).await {
                        Ok(v) => {
                            result = Some(v);
                            break;
                        }
                        Err(e) => {
                            last_error = e.to_string();
                            warn!("Tradução tentativa {} falhou para {} - {}: {}", attempt + 1, artist, title, e);
                        }
                    }
                }
                match result {
                    Some(v) => {
                        if let Err(e) = cache.store_translation(&key, &v, &format!("{} - {}", artist, title)).await {
                            warn!("Falha ao guardar a tradução no cache: {}", e);
                        }
                        v
                    }
                    None => {
                        emit_translation_status(app_handle.as_ref(), &track_id, "failed", Some(last_error));
                        return;
                    }
                }
            }
        };

        let updated = {
            let mut s = state.write().await;
            // Só aplica se a faixa ainda for a mesma
            if s.current_track.as_ref().map(|t| t.id.as_str()) != Some(track_id.as_str()) {
                return;
            }
            let Some(lyrics) = s.lyrics.as_mut() else {
                return;
            };
            lyrics.translation = Some(crate::types::Translation {
                lang: "pt-BR".to_string(),
                lines: translated,
            });
            lyrics.clone()
        };

        if let Err(e) = cache.store_lyrics(&artist, &title, updated.clone()).await {
            warn!("Falha ao salvar tradução no cache: {}", e);
        }
        emit_app_event(app_handle.as_ref(), "lyrics_found", &updated);
        emit_translation_status(app_handle.as_ref(), &track_id, "done", None);
        info!("Letra traduzida para {} - {}", artist, title);
    });
}

/// Estado da tradução para a tela: "translating", "failed" (com motivo) ou "done".
fn emit_translation_status(app_handle: Option<&AppHandle>, track_id: &str, status: &str, message: Option<String>) {
    emit_app_event(
        app_handle,
        "translation_status",
        serde_json::json!({ "track_id": track_id, "status": status, "message": message }),
    );
}
