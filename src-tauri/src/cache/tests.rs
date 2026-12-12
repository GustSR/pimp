use super::*;
use crate::types::{LyricsBlock, LyricsQuality, Translation};

fn temp_dir(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("letraspip-test-{}-{}", name, nanos))
}

fn lyrics_with_translation(texts: &[&str]) -> LyricsData {
    LyricsData {
        blocks: texts
            .iter()
            .enumerate()
            .map(|(i, t)| LyricsBlock {
                start: i as u64 * 1000,
                end: i as u64 * 1000 + 1000,
                text: t.to_string(),
            })
            .collect(),
        source: "lrclib".to_string(),
        quality: LyricsQuality::High,
        confidence: 0.95,
        cached_at: Utc::now(),
        translation: Some(Translation {
            lang: "pt-BR".to_string(),
            lines: texts.iter().map(|t| format!("PT {}", t)).collect(),
        }),
    }
}

#[tokio::test]
async fn guarda_e_recupera_traducao_pelo_conteudo() {
    let dir = temp_dir("roundtrip");
    let cache = CacheManager::with_dir(dir.clone(), Duration::hours(24));
    let lines = vec!["PT a".to_string(), "PT b".to_string()];

    cache.store_translation("abc", &lines, "Artista - Música").await.unwrap();

    assert_eq!(cache.get_translation("abc").await, Some(lines));
    assert_eq!(cache.get_translation("inexistente").await, None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn importa_traducao_de_letra_expirada_sem_duplicar() {
    let dir = temp_dir("legacy");
    std::fs::create_dir_all(&dir).unwrap();
    let cache = CacheManager::with_dir(dir.clone(), Duration::hours(24));

    // Letra expirada há 30 horas, mas com tradução: deve ser aproveitada
    let texts = ["Hello", "World"];
    let expired = CachedLyrics {
        data: lyrics_with_translation(&texts),
        expires_at: Utc::now() - Duration::hours(30),
    };
    std::fs::write(dir.join("artista_musica.json"), serde_json::to_string(&expired).unwrap()).unwrap();

    // Letra sem tradução: não deve ser importada
    let sem_traducao = CachedLyrics {
        data: LyricsData {
            translation: None,
            ..lyrics_with_translation(&["x"])
        },
        expires_at: Utc::now(),
    };
    std::fs::write(dir.join("sem_traducao.json"), serde_json::to_string(&sem_traducao).unwrap()).unwrap();

    assert_eq!(cache.import_legacy_translations().await.unwrap(), 1);

    let owned: Vec<String> = texts.iter().map(|s| s.to_string()).collect();
    let key = crate::translation::content_key(&owned);
    assert_eq!(
        cache.get_translation(&key).await,
        Some(vec!["PT Hello".to_string(), "PT World".to_string()])
    );

    // Segunda importação não repete nada
    assert_eq!(cache.import_legacy_translations().await.unwrap(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn limpar_letras_nao_apaga_traducoes() {
    let dir = temp_dir("clear");
    let cache = CacheManager::with_dir(dir.clone(), Duration::hours(24));
    let lines = vec!["PT a".to_string()];
    cache.store_translation("abc", &lines, "Artista - Música").await.unwrap();

    cache.clear_lyrics_cache().await.unwrap();

    assert_eq!(cache.get_translation("abc").await, Some(lines));
    let _ = std::fs::remove_dir_all(&dir);
}
