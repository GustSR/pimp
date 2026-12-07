mod spotify;
mod lyrics;
mod sync_engine;
mod cache;
mod config;
mod types;
mod translation;

use tauri::{Manager, State};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::config::AppConfig;
use crate::spotify::SpotifyClient;
use crate::sync_engine::SyncEngine;
use crate::types::{Result, LyricsData, SyncState, AppError};

#[tauri::command]
async fn get_current_track(state: State<'_, AppState>) -> Result<Option<crate::types::TrackInfo>> {
    info!("🎵 TAURI COMMAND: get_current_track called");
    
    let spotify_result = tokio::time::timeout(
        tokio::time::Duration::from_secs(5),
        state.spotify.lock()
    ).await;
    
    match spotify_result {
        Ok(mut spotify) => {
            info!("🎵 TAURI COMMAND: got spotify lock");
            let result = spotify.get_current_track().await;
            info!("🎵 TAURI COMMAND: spotify.get_current_track() returned: {:?}", result.is_ok());
            
            if let Ok(Some(track)) = &result {
                let mut sync_engine = state.sync_engine.lock().await;
                if let Err(e) = sync_engine.update_track(track.clone()).await {
                    info!("⚠️ Failed to update sync engine: {:?}", e);
                }
            }
            
            result
        }
        Err(_) => {
            info!("🎵 TAURI COMMAND: timeout waiting for spotify lock");
            Err(AppError::Config("Timeout waiting for Spotify lock".to_string()))
        }
    }
}

#[tauri::command]
async fn get_lyrics(artist: String, title: String, state: tauri::State<'_, AppState>) -> Result<Option<LyricsData>> {
    let mut sync_engine = state.sync_engine.lock().await;
    sync_engine.fetch_lyrics(&artist, &title).await
}

#[tauri::command]
async fn reset_offset(state: tauri::State<'_, AppState>) -> Result<i32> {
    let mut sync_engine = state.sync_engine.lock().await;
    sync_engine.reset_offset().await
}

#[tauri::command]
async fn get_sync_state(state: tauri::State<'_, AppState>) -> Result<SyncState> {
    let sync_engine = state.sync_engine.lock().await;
    Ok(sync_engine.get_state().await)
}

#[tauri::command]
async fn adjust_offset(track_id: String, offset_delta: i32, state: tauri::State<'_, AppState>) -> Result<i32> {
    info!("🎯 TAURI COMMAND: adjust_offset called - track: {}, delta: {}ms", track_id, offset_delta);

    // Único dono do ajuste: o sync_engine (estado + cache em disco + recálculo da linha).
    let mut sync_engine = state.sync_engine.lock().await;
    sync_engine.adjust_offset(offset_delta).await
}

#[tauri::command]
async fn force_refresh_token(state: tauri::State<'_, AppState>) -> Result<()> {
    info!("🔄 TAURI COMMAND: force_refresh_token called");
    
    let mut spotify = state.spotify.lock().await;
    spotify.refresh_token().await?;
    
    info!("✅ Token refreshed successfully");
    Ok(())
}



#[derive(Serialize)]
struct AppConfigView {
    client_id: String,
    redirect_uri: String,
    has_secret: bool,
    configured: bool,
}

#[derive(Serialize)]
struct AuthStatus {
    configured: bool,
    authenticated: bool,
    login_in_progress: bool,
}

fn config_error(e: impl std::fmt::Display) -> AppError {
    AppError::Config(e.to_string())
}

/// Roda o login do Spotify em segundo plano. Não segura o lock do cliente durante a espera
/// do navegador, então as outras consultas continuam respondendo.
fn start_login(state: &AppState) -> Result<()> {
    let cfg = AppConfig::load().map_err(config_error)?;
    if !cfg.is_configured() {
        return Err(AppError::Config("Client ID do Spotify não configurado".to_string()));
    }
    if state.login_in_progress.swap(true, Ordering::SeqCst) {
        info!("Login do Spotify já está em andamento");
        return Ok(());
    }

    let spotify = state.spotify.clone();
    let in_progress = state.login_in_progress.clone();
    let authenticated = state.authenticated.clone();
    tauri::async_runtime::spawn(async move {
        let mut client = SpotifyClient::new();
        let outcome = tokio::time::timeout(
            std::time::Duration::from_secs(300),
            client.initialize(),
        )
        .await;
        match outcome {
            Ok(Ok(())) => info!("Login do Spotify concluído"),
            Ok(Err(e)) => info!("Login do Spotify falhou: {}", e),
            Err(_) => info!("Login do Spotify expirou (5 min sem autorização)"),
        }
        authenticated.store(client.is_authenticated(), Ordering::SeqCst);
        *spotify.lock().await = client;
        in_progress.store(false, Ordering::SeqCst);
    });
    Ok(())
}

#[tauri::command]
async fn get_app_config() -> Result<AppConfigView> {
    let cfg = AppConfig::load().map_err(config_error)?;
    let secret = cfg.spotify.client_secret.trim();
    Ok(AppConfigView {
        client_id: if cfg.is_configured() { cfg.spotify.client_id.clone() } else { String::new() },
        redirect_uri: cfg.spotify.redirect_uri.clone(),
        has_secret: !secret.is_empty() && !secret.starts_with("your_"),
        configured: cfg.is_configured(),
    })
}

#[tauri::command]
async fn save_app_config(
    client_id: String,
    client_secret: Option<String>,
    redirect_uri: String,
    state: tauri::State<'_, AppState>,
) -> Result<()> {
    let new_id = client_id.trim().to_string();
    let redirect = redirect_uri.trim().to_string();

    if new_id.is_empty() {
        return Err(AppError::Config("Informe o Client ID".to_string()));
    }
    // Spotify aceita http só em loopback, com 127.0.0.1 (não localhost)
    if !redirect.starts_with("http://127.0.0.1:") && !redirect.starts_with("http://127.0.0.1/") {
        return Err(AppError::Config(
            "A URL de retorno precisa ser http://127.0.0.1:PORTA/callback".to_string(),
        ));
    }

    let mut cfg = AppConfig::load().map_err(config_error)?;

    // Token salvo pertence ao app antigo: apaga para forçar um novo login.
    if new_id != cfg.spotify.client_id {
        if let Ok(dir) = AppConfig::data_dir() {
            let _ = std::fs::remove_file(dir.join("spotify_token.json"));
        }
        state.authenticated.store(false, Ordering::SeqCst);
    }

    cfg.spotify.client_id = new_id;
    cfg.spotify.redirect_uri = redirect;
    if let Some(secret) = client_secret {
        let secret = secret.trim();
        if !secret.is_empty() {
            cfg.spotify.client_secret = secret.to_string();
        }
    }
    cfg.save().map_err(config_error)?;
    info!("Configuração do Spotify salva");

    start_login(&state)
}

const LYRICS_PRESETS: [&str; 4] = ["minimo", "pequeno", "medio", "grande"];

#[tauri::command]
async fn get_ui_preset() -> Result<String> {
    let cfg = AppConfig::load().map_err(config_error)?;
    Ok(cfg.ui.lyrics_preset)
}

#[tauri::command]
async fn set_ui_preset(preset: String) -> Result<()> {
    if !LYRICS_PRESETS.contains(&preset.as_str()) {
        return Err(AppError::Config(format!("Preset desconhecido: {}", preset)));
    }
    let mut cfg = AppConfig::load().map_err(config_error)?;
    cfg.ui.lyrics_preset = preset;
    cfg.save().map_err(config_error)?;
    Ok(())
}

#[derive(Serialize)]
struct TranslationView {
    enabled: bool,
    configured: bool,
    base_url: String,
    model: String,
    has_key: bool,
}

#[tauri::command]
async fn get_translation_config() -> Result<TranslationView> {
    let cfg = AppConfig::load().map_err(config_error)?.translation;
    Ok(TranslationView {
        enabled: cfg.enabled,
        configured: cfg.is_configured(),
        base_url: cfg.base_url.clone(),
        model: cfg.model.clone(),
        has_key: !cfg.api_key.trim().is_empty(),
    })
}

/// Salva endereço, modelo e (se informada) a chave. Campo vazio de chave mantém a chave atual.
#[tauri::command]
async fn save_translation_config(base_url: String, model: String, api_key: Option<String>) -> Result<()> {
    let base_url = base_url.trim().trim_end_matches('/').to_string();
    let model = model.trim().to_string();
    if !base_url.starts_with("https://") && !base_url.starts_with("http://") {
        return Err(AppError::Config("O endereço precisa começar com https:// (ou http:// para testes locais)".to_string()));
    }
    if model.is_empty() {
        return Err(AppError::Config("Informe o nome do modelo".to_string()));
    }

    let mut cfg = AppConfig::load().map_err(config_error)?;
    cfg.translation.base_url = base_url;
    cfg.translation.model = model;
    if let Some(key) = api_key {
        let key = key.trim();
        if !key.is_empty() {
            cfg.translation.api_key = key.to_string();
        }
    }
    // Sem IA configurada, a tradução não pode ficar ligada
    if !cfg.translation.is_configured() {
        cfg.translation.enabled = false;
    }
    cfg.save().map_err(config_error)?;
    Ok(())
}

/// Liga ou desliga a tradução. Ligar exige IA configurada.
#[tauri::command]
async fn set_translation_enabled(enabled: bool, state: tauri::State<'_, AppState>) -> Result<()> {
    let mut cfg = AppConfig::load().map_err(config_error)?;
    if enabled && !cfg.translation.is_configured() {
        return Err(AppError::Config("Configure a IA antes de ligar a tradução".to_string()));
    }
    cfg.translation.enabled = enabled;
    cfg.save().map_err(config_error)?;

    if enabled {
        let sync_engine = state.sync_engine.lock().await;
        sync_engine.start_translation();
    }
    Ok(())
}

/// Busca os modelos do endereço informado. Sem chave nova, usa a chave já salva.
#[tauri::command]
async fn list_ai_models(base_url: String, api_key: Option<String>) -> Result<Vec<String>> {
    let key = match api_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        Some(k) => k.to_string(),
        None => AppConfig::load().map_err(config_error)?.translation.api_key,
    };
    let client = translation::http_client();
    translation::list_models(&client, &base_url, &key).await
}

/// Testa a IA com uma linha de exemplo. Devolve a tradução para mostrar na tela.
#[tauri::command]
async fn test_translation() -> Result<String> {
    let cfg = AppConfig::load().map_err(config_error)?.translation;
    let client = translation::http_client();
    let out = translation::translate_lines(&client, &cfg, &["Hello, how are you?".to_string()]).await?;
    out.into_iter().next().ok_or_else(|| AppError::Config("Resposta vazia".to_string()))
}

#[tauri::command]
async fn start_spotify_login(state: tauri::State<'_, AppState>) -> Result<()> {
    start_login(&state)
}

#[tauri::command]
async fn get_auth_status(state: tauri::State<'_, AppState>) -> Result<AuthStatus> {
    let cfg = AppConfig::load().map_err(config_error)?;
    Ok(AuthStatus {
        configured: cfg.is_configured(),
        authenticated: state.authenticated.load(Ordering::SeqCst),
        login_in_progress: state.login_in_progress.load(Ordering::SeqCst),
    })
}

// App State
#[derive(Clone)]
struct AppState {
    spotify: Arc<Mutex<SpotifyClient>>,
    sync_engine: Arc<Mutex<SyncEngine>>,
    authenticated: Arc<AtomicBool>,
    login_in_progress: Arc<AtomicBool>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt::init();
    info!("Starting LetrasPIP Tauri...");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::default().build())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let spotify_client = SpotifyClient::new();
            let sync_engine = SyncEngine::new().with_app_handle(app.handle().clone());

            let app_state = AppState {
                spotify: Arc::new(Mutex::new(spotify_client)),
                sync_engine: Arc::new(Mutex::new(sync_engine)),
                authenticated: Arc::new(AtomicBool::new(false)),
                login_in_progress: Arc::new(AtomicBool::new(false)),
            };

            app.manage(app_state.clone());

            // Carrega do disco os ajustes salvos (antes isso nunca rodava e os ajustes se perdiam).
            let sync_engine_clone = app_state.sync_engine.clone();
            tauri::async_runtime::spawn(async move {
                let sync_engine = sync_engine_clone.lock().await;
                if let Err(e) = sync_engine.initialize().await {
                    info!("Sync engine initialization failed: {}", e);
                } else {
                    info!("Sync engine initialized successfully");
                }
            });

            // Só tenta login se houver Client ID configurado (sem ele o navegador abria com o valor de exemplo)
            if let Err(e) = start_login(&app_state) {
                info!("Login do Spotify não iniciado: {}", e);
            }

            info!("LetrasPIP initialized successfully");
            
            // Abrir DevTools em modo debug
            #[cfg(debug_assertions)]
            {
                use tauri::Manager;
                if let Some(window) = app.get_webview_window("main") {
                    window.open_devtools();
                    info!("🔍 DevTools opened");
                }
            }
            
            // Configurar transparência do Windows com delay para garantir timing correto
            #[cfg(target_os = "windows")]
            {
                use tauri::Manager;
                let app_handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                    if let Some(window) = app_handle.get_webview_window("main") {
                        use windows::Win32::Foundation::{HWND, COLORREF, RECT};
                        use windows::Win32::Graphics::Dwm::DwmExtendFrameIntoClientArea;
                        use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
                        use windows::Win32::UI::Controls::MARGINS;
                        use windows::Win32::UI::WindowsAndMessaging::{
                            GetWindowLongPtrW, SetWindowLongPtrW, SetLayeredWindowAttributes, 
                            GetClientRect, GWL_EXSTYLE, LWA_COLORKEY, LWA_ALPHA, 
                            WS_EX_LAYERED, WS_EX_COMPOSITED,
                        };
                        unsafe {
                            let hwnd = HWND(window.hwnd().unwrap().0 as _);
                            let mut rect = RECT::default();
                            let _ = GetClientRect(hwnd, &mut rect);
                            let hrgn = CreateRectRgn(0, 0, rect.right, rect.bottom);
                            let _ = SetWindowRgn(hwnd, hrgn, true);
                            let mut ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
                            ex_style |= WS_EX_LAYERED.0 | WS_EX_COMPOSITED.0;
                            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style as isize);
                            let margins = MARGINS {
                                cxLeftWidth: -1,
                                cxRightWidth: -1,
                                cyTopHeight: -1,
                                cyBottomHeight: -1,
                            };
                            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins as *const _);
                            let transparent_color = COLORREF(0x00000000);
                            let _ = SetLayeredWindowAttributes(
                                hwnd,
                                transparent_color,
                                255,
                                LWA_COLORKEY | LWA_ALPHA,
                            );
                        }
                    }
                });
            }
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_current_track,
            get_lyrics,
            adjust_offset,
            reset_offset,
            get_sync_state,
            force_refresh_token,
            get_app_config,
            save_app_config,
            start_spotify_login,
            get_auth_status,
            get_ui_preset,
            set_ui_preset,
            get_translation_config,
            save_translation_config,
            set_translation_enabled,
            test_translation,
            list_ai_models
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
