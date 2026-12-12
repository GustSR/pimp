// translation.rs - Tradução das linhas da letra por um provedor compatível com a API da OpenAI.
//
// Só o texto das linhas é enviado (com índice implícito pela ordem). Nunca título, artista ou IDs.

use crate::config::TranslationConfig;
use crate::types::{AppError, Result};
use serde_json::json;
use std::time::Duration;

/// Cliente HTTP para provedores de IA. Envia User-Agent: alguns (ex.: CliRelay atrás do Cloudflare)
/// bloqueiam requisições sem ele (erro 1010).
pub fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent("LetrasPIP/0.1")
        .timeout(Duration::from_secs(60))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

/// Linhas por requisição: mantém a resposta curta e fácil de validar.
const CHUNK: usize = 60;
const MAX_OUTPUT_TOKENS: u32 = 8192;
const TARGET_LANG: &str = "português do Brasil";

const SYSTEM_PROMPT: &str = "Você traduz letras de músicas para português do Brasil. \
Receba um array JSON de strings (uma por linha da letra) e responda somente com um array JSON de strings, \
com o mesmo número de itens e na mesma ordem. Linha vazia ou instrumental vira string vazia. \
Não escreva nenhum texto fora do array.";

fn config_error(msg: impl Into<String>) -> AppError {
    AppError::Config(msg.into())
}

/// Traduz as linhas, em blocos. Falha se o provedor não responder no formato esperado.
pub async fn translate_lines(client: &reqwest::Client, cfg: &TranslationConfig, lines: &[String]) -> Result<Vec<String>> {
    if !cfg.is_configured() {
        return Err(config_error("Configure a IA antes de traduzir"));
    }
    let mut out = Vec::with_capacity(lines.len());
    for chunk in lines.chunks(CHUNK) {
        out.extend(translate_chunk(client, cfg, chunk).await?);
    }
    Ok(out)
}

/// Lista os modelos do provedor (GET {endpoint}/models, padrão OpenAI). Ordenados e sem repetição.
pub async fn list_models(client: &reqwest::Client, base_url: &str, api_key: &str) -> Result<Vec<String>> {
    let url = format!("{}/models", base_url.trim().trim_end_matches('/'));
    let mut request = client.get(&url).timeout(Duration::from_secs(30));
    if !api_key.trim().is_empty() {
        request = request.bearer_auth(api_key.trim());
    }
    let response = request
        .send()
        .await
        .map_err(|e| config_error(format!("Falha de rede ao buscar modelos: {}", e)))?;
    let status = response.status();
    if !status.is_success() {
        return Err(config_error(format!("Provedor de IA respondeu {}", status.as_u16())));
    }
    let value: serde_json::Value = response
        .json()
        .await
        .map_err(|e| config_error(format!("Lista de modelos inválida: {}", e)))?;
    let mut ids: Vec<String> = value["data"]
        .as_array()
        .ok_or_else(|| config_error("Lista de modelos sem o campo data"))?
        .iter()
        .filter_map(|m| m["id"].as_str().map(|s| s.to_string()))
        .collect();
    ids.sort();
    ids.dedup();
    Ok(ids)
}

async fn translate_chunk(client: &reqwest::Client, cfg: &TranslationConfig, chunk: &[String]) -> Result<Vec<String>> {
    let url = format!("{}/chat/completions", cfg.base_url.trim_end_matches('/'));
    let input = serde_json::to_string(chunk).map_err(|e| config_error(e.to_string()))?;
    let body = json!({
        "model": cfg.model,
        // Modelos de raciocínio gastam o limite pensando; sem limite alto a resposta sai vazia
        "max_tokens": MAX_OUTPUT_TOKENS,
        "temperature": 0.2,
        "messages": [
            { "role": "system", "content": format!("{} Idioma de destino: {}.", SYSTEM_PROMPT, TARGET_LANG) },
            { "role": "user", "content": input }
        ]
    });

    let response = client
        .post(&url)
        .bearer_auth(cfg.api_key.trim())
        .json(&body)
        .timeout(Duration::from_secs(60))
        .send()
        .await
        .map_err(|e| config_error(format!("Falha de rede na tradução: {}", e)))?;

    let status = response.status();
    if !status.is_success() {
        // Só o código: o corpo pode ecoar a chave ou o texto enviado
        return Err(config_error(format!("Provedor de IA respondeu {}", status.as_u16())));
    }

    let value: serde_json::Value = response
        .json()
        .await
        .map_err(|e| config_error(format!("Resposta inválida do provedor: {}", e)))?;
    if value["choices"][0]["finish_reason"].as_str() == Some("length") {
        return Err(config_error("A resposta da IA foi cortada (limite de tokens). Tente um modelo mais simples."));
    }
    let content = value["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| config_error("Resposta do provedor sem texto"))?;

    parse_lines(content, chunk.len())
}

/// Extrai o array JSON da resposta e confere o tamanho.
pub fn parse_lines(content: &str, expected: usize) -> Result<Vec<String>> {
    let start = content.find('[').ok_or_else(|| config_error("Tradução sem array JSON"))?;
    let end = content.rfind(']').ok_or_else(|| config_error("Tradução sem array JSON"))?;
    if end < start {
        return Err(config_error("Tradução sem array JSON"));
    }
    let lines: Vec<String> = serde_json::from_str(&content[start..=end])
        .map_err(|e| config_error(format!("Tradução fora do formato: {}", e)))?;
    if lines.len() != expected {
        return Err(config_error(format!(
            "Tradução com {} linhas, esperado {}",
            lines.len(),
            expected
        )));
    }
    Ok(lines)
}

/// Chave da tradução pelo conteúdo da letra, não pelo título.
/// Mesmo texto, mesma tradução: "Iris", "Iris (Recently Played)" e uma versão remasterizada
/// compartilham a chave, e a tradução sobrevive mesmo quando a letra expira e é buscada de novo.
pub fn content_key(lines: &[String]) -> String {
    let mut text = String::from("pt-BR\n");
    for line in lines {
        let normalized = line.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        text.push_str(&normalized);
        text.push('\n');
    }
    format!("{:016x}", fnv1a64(text.as_bytes()))
}

/// FNV-1a 64 bits: hash estável entre execuções, sem dependência extra.
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::{content_key, parse_lines};

    #[test]
    fn chave_ignora_espacos_e_caixa() {
        let a = content_key(&["Oi  mundo".to_string(), "Tchau".to_string()]);
        let b = content_key(&["oi mundo ".to_string(), "  TCHAU".to_string()]);
        assert_eq!(a, b);
    }

    #[test]
    fn chave_muda_com_o_texto_ou_a_ordem() {
        let base = content_key(&["um".to_string(), "dois".to_string()]);
        assert_ne!(base, content_key(&["um".to_string(), "três".to_string()]));
        assert_ne!(base, content_key(&["dois".to_string(), "um".to_string()]));
    }

    #[test]
    fn aceita_array_puro() {
        let v = parse_lines(r#"["oi", "tchau"]"#, 2).unwrap();
        assert_eq!(v, vec!["oi", "tchau"]);
    }

    #[test]
    fn aceita_array_com_texto_em_volta() {
        let v = parse_lines("Aqui está:\n[\"a\", \"\"]\n", 2).unwrap();
        assert_eq!(v, vec!["a", ""]);
    }

    #[test]
    fn recusa_numero_de_linhas_diferente() {
        assert!(parse_lines(r#"["só uma"]"#, 2).is_err());
    }

    #[test]
    fn recusa_resposta_sem_array() {
        assert!(parse_lines("desculpe, não consigo", 1).is_err());
    }
}
