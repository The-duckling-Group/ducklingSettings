use crate::models::{
    AiBackendKind, AiConfig, AiDownloadProgress, AiHardwareInfo, AiModelInfo, AiOverview,
    AiRuntimeInfo, AiServiceStatus,
};
use crate::system::run_cmd;
use serde_json::Value;
use std::path::Path;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;

const SOCKET_PATH: &str = "/run/ducklingai/ducklingai.sock";
const DEFAULT_TOKEN_PATH: &str = "/run/ducklingai/auth.token";
const DEFAULT_FALLBACK_ADDR: &str = "127.0.0.1:41937";
const CONFIG_PATH: &str = "/etc/ducklingai/config.toml";
const SERVICE_NAME: &str = "ducklingai-services.service";

pub async fn load_overview() -> AiOverview {
    let config = load_config().await;
    let systemd_active = run_cmd("systemctl", &["is-active", SERVICE_NAME])
        .await
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "inactive".to_string());

    let status_res = api_request("GET", "/v1/status", false, &config).await;
    let mut status = AiServiceStatus {
        running: false,
        systemd_active: systemd_active.clone(),
        ..Default::default()
    };

    let Ok(status_data) = status_res else {
        return AiOverview {
            status,
            hardware: None,
            model: None,
            progress: None,
            runtime: None,
            config,
        };
    };

    status.running = true;
    status.uptime_secs = status_data.get("uptime_secs").and_then(|v| v.as_u64());
    status.backend = status_data
        .get("backend")
        .or_else(|| status_data.get("active_backend"))
        .and_then(|v| v.as_str())
        .map(String::from);
    status.ipc_transport = status_data
        .get("ipc_transport")
        .or_else(|| status_data.get("transport"))
        .and_then(|v| v.as_str())
        .map(String::from);
    status.version = status_data
        .get("version")
        .and_then(|v| v.as_str())
        .map(String::from);

    let (hw_res, model_res, runtime_res) = tokio::join!(
        api_request("GET", "/v1/hardware", false, &config),
        fetch_default_model(&config),
        api_request("GET", "/v1/runtime", false, &config),
    );

    let hardware = hw_res.ok().map(|v| parse_hardware(&v));
    let model = model_res.ok();
    let runtime = runtime_res.ok().map(|v| parse_runtime(&v));

    let progress = if matches!(
        model.as_ref().map(|m| m.status.as_str()),
        Some("downloading" | "verifying")
    ) {
        api_request("GET", "/v1/models/max-1-small/progress", false, &config)
            .await
            .ok()
            .map(|v| parse_progress(&v))
    } else {
        None
    };

    AiOverview {
        status,
        hardware,
        model,
        progress,
        runtime,
        config,
    }
}

pub async fn poll_progress(config: AiConfig) -> Result<(AiModelInfo, Option<AiDownloadProgress>), String> {
    let model = fetch_default_model(&config).await?;
    let progress = if matches!(model.status.as_str(), "downloading" | "verifying") {
        api_request("GET", "/v1/models/max-1-small/progress", false, &config)
            .await
            .ok()
            .map(|v| parse_progress(&v))
    } else {
        None
    };
    Ok((model, progress))
}

pub async fn control_service(action: &'static str) -> Result<String, String> {
    run_cmd("pkexec", &["systemctl", action, SERVICE_NAME]).await?;
    let msg = match action {
        "start" => "ducklingai-services gestartet",
        "stop" => "ducklingai-services gestoppt",
        "restart" => "ducklingai-services neu gestartet",
        _ => "Service-Aktion ausgeführt",
    };
    Ok(msg.to_string())
}

pub async fn install_model(config: AiConfig) -> Result<String, String> {
    api_request("POST", "/v1/models/max-1-small/install", true, &config).await?;
    Ok("Modell-Download für Max-1-Small gestartet".to_string())
}

pub async fn cancel_install(config: AiConfig) -> Result<String, String> {
    api_request("POST", "/v1/models/max-1-small/install/cancel", false, &config).await?;
    Ok("Modell-Download abgebrochen".to_string())
}

pub async fn remove_model(config: AiConfig) -> Result<String, String> {
    api_request("DELETE", "/v1/models/max-1-small", true, &config).await?;
    Ok("Modell Max-1-Small entfernt".to_string())
}

pub async fn load_model(config: AiConfig) -> Result<String, String> {
    api_request("POST", "/v1/models/max-1-small/load", true, &config).await?;
    Ok("Modell Max-1-Small geladen".to_string())
}

pub async fn unload_model(config: AiConfig) -> Result<String, String> {
    api_request("POST", "/v1/models/max-1-small/unload", true, &config).await?;
    Ok("Modell entladen".to_string())
}

pub async fn load_config() -> AiConfig {
    let Ok(raw) = tokio::fs::read_to_string(CONFIG_PATH).await else {
        return AiConfig::default();
    };
    parse_config_toml(&raw)
}

pub async fn save_and_reload_config(cfg: AiConfig) -> Result<String, String> {
    let existing = tokio::fs::read_to_string(CONFIG_PATH)
        .await
        .unwrap_or_default();
    let updated_toml = update_config_toml(&existing, &cfg)?;

    let tmp_path = "/tmp/ducklingai-config.toml.tmp";
    tokio::fs::write(tmp_path, updated_toml.as_bytes())
        .await
        .map_err(|e| format!("Temporäre Config konnte nicht geschrieben werden: {}", e))?;

    let cmd = format!(
        "mkdir -p /etc/ducklingai && mv {} {} && chmod 644 {} && ducklingai-services --validate-config && systemctl restart {}",
        tmp_path, CONFIG_PATH, CONFIG_PATH, SERVICE_NAME
    );

    run_cmd("pkexec", &["sh", "-c", &cmd]).await?;
    Ok("Konfiguration gespeichert, validiert und Service neu gestartet".to_string())
}

async fn fetch_default_model(config: &AiConfig) -> Result<AiModelInfo, String> {
    if let Ok(v) = api_request("GET", "/v1/models/max-1-small", false, config).await {
        return Ok(parse_model(&v));
    }
    let list = api_request("GET", "/v1/models", false, config).await?;
    if let Some(arr) = list
        .get("models")
        .and_then(|v| v.as_array())
        .or_else(|| list.as_array())
    {
        if let Some(found) = arr.iter().find(|m| {
            m.get("id")
                .and_then(|id| id.as_str())
                .map(|id| id == "max-1-small")
                .unwrap_or(false)
        }) {
            return Ok(parse_model(found));
        }
        if let Some(first) = arr.first() {
            return Ok(parse_model(first));
        }
    }
    Ok(AiModelInfo {
        name: "Max-1-Small".to_string(),
        status: "not_installed".to_string(),
        ..Default::default()
    })
}

async fn api_request(
    method: &str,
    path: &str,
    confirm: bool,
    config: &AiConfig,
) -> Result<Value, String> {
    let token = read_auth_token(&config.auth_token_path).await;
    let raw_req = build_http_request(method, path, token.as_deref(), confirm);

    let raw_resp = match send_over_uds(&raw_req).await {
        Ok(resp) => resp,
        Err(uds_err) => {
            let fallback_addr = config
                .http_fallback_url
                .as_deref()
                .map(|u| u.trim_start_matches("http://").trim_end_matches('/'))
                .unwrap_or(DEFAULT_FALLBACK_ADDR);
            send_over_tcp(fallback_addr, &raw_req)
                .await
                .map_err(|tcp_err| {
                    format!(
                        "ducklingai-services nicht erreichbar ({} / {})",
                        uds_err, tcp_err
                    )
                })?
        }
    };

    let (status_code, body) = parse_http_response(&raw_resp)?;
    parse_api_envelope(status_code, &body)
}

async fn read_auth_token(configured_path: &str) -> Option<String> {
    let path = if configured_path.trim().is_empty() {
        DEFAULT_TOKEN_PATH
    } else {
        configured_path.trim()
    };
    tokio::fs::read_to_string(path)
        .await
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn build_http_request(method: &str, path: &str, token: Option<&str>, confirm: bool) -> Vec<u8> {
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nX-Duckling-Client: ducklingos-settings\r\nAccept: application/json\r\n"
    );
    if let Some(tok) = token {
        req.push_str(&format!("Authorization: Bearer {}\r\n", tok));
    }
    if confirm {
        req.push_str("X-Duckling-Confirm: true\r\n");
    }
    req.push_str("Content-Length: 0\r\n\r\n");
    req.into_bytes()
}

#[cfg(unix)]
async fn send_over_uds(raw_req: &[u8]) -> Result<Vec<u8>, String> {
    if !Path::new(SOCKET_PATH).exists() {
        return Err("Unix-Socket nicht vorhanden".to_string());
    }
    let mut stream = tokio::net::UnixStream::connect(SOCKET_PATH)
        .await
        .map_err(|e| format!("UDS-Verbindung fehlgeschlagen: {}", e))?;
    exchange_http(&mut stream, raw_req).await
}

#[cfg(not(unix))]
async fn send_over_uds(_raw_req: &[u8]) -> Result<Vec<u8>, String> {
    let _ = Path::new(SOCKET_PATH);
    Err("Unix-Socket nur unter Linux verfügbar".to_string())
}

async fn send_over_tcp(addr: &str, raw_req: &[u8]) -> Result<Vec<u8>, String> {
    let mut stream = TcpStream::connect(addr)
        .await
        .map_err(|e| format!("TCP-Verbindung ({}) fehlgeschlagen: {}", addr, e))?;
    exchange_http(&mut stream, raw_req).await
}

async fn exchange_http<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    raw_req: &[u8],
) -> Result<Vec<u8>, String> {
    stream
        .write_all(raw_req)
        .await
        .map_err(|e| format!("Senden fehlgeschlagen: {}", e))?;
    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .await
        .map_err(|e| format!("Antwort lesen fehlgeschlagen: {}", e))?;
    Ok(buf)
}

fn parse_http_response(raw: &[u8]) -> Result<(u16, String), String> {
    let text = String::from_utf8_lossy(raw);
    let (head, body_raw) = text
        .split_once("\r\n\r\n")
        .or_else(|| text.split_once("\n\n"))
        .ok_or_else(|| "Ungültige HTTP-Antwort von ducklingai-services".to_string())?;

    let status_line = head.lines().next().unwrap_or("");
    let status_code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);

    let is_chunked = head
        .lines()
        .any(|l| l.to_ascii_lowercase().contains("transfer-encoding: chunked"));

    let body = if is_chunked {
        decode_chunked(body_raw)
    } else {
        body_raw.to_string()
    };

    Ok((status_code, body))
}

fn decode_chunked(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    while let Some((size_line, after_size)) = rest.split_once("\r\n") {
        let hex_len = size_line.split(';').next().unwrap_or("").trim();
        let Ok(len) = usize::from_str_radix(hex_len, 16) else {
            break;
        };
        if len == 0 || after_size.len() < len {
            break;
        }
        out.push_str(&after_size[..len]);
        rest = after_size[len..].trim_start_matches("\r\n");
    }
    if out.is_empty() {
        raw.to_string()
    } else {
        out
    }
}

fn parse_api_envelope(status_code: u16, body: &str) -> Result<Value, String> {
    let json: Value = serde_json::from_str(body)
        .map_err(|e| format!("Ungültige JSON-Antwort (HTTP {}): {}", status_code, e))?;

    if json.get("ok").and_then(|v| v.as_bool()) == Some(true) {
        return Ok(json.get("data").cloned().unwrap_or(Value::Null));
    }

    if let Some(err) = json.get("error") {
        let code = err
            .get("code")
            .and_then(|v| v.as_str())
            .unwrap_or("UNKNOWN_ERROR");
        let message = err
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("Unbekannter API-Fehler");
        return Err(format_api_error(code, message));
    }

    if (200..300).contains(&status_code) {
        Ok(json)
    } else {
        Err(format!("API-Fehler (HTTP {})", status_code))
    }
}

fn format_api_error(code: &str, message: &str) -> String {
    match code {
        "INSUFFICIENT_MEMORY" => format!(
            "Nicht genügend freier Arbeitsspeicher (INSUFFICIENT_MEMORY): {}",
            message
        ),
        "MODEL_CORRUPTED" => format!(
            "Modell-Datei beschädigt (MODEL_CORRUPTED): {}",
            message
        ),
        "MODEL_INCOMPLETE" => format!(
            "Modell-Download unvollständig (MODEL_INCOMPLETE): {}",
            message
        ),
        "BACKEND_UNAVAILABLE" => format!(
            "KI-Backend nicht verfügbar (BACKEND_UNAVAILABLE): {}",
            message
        ),
        "UNAUTHORIZED" => format!(
            "Nicht autorisiert – Auth-Token prüfen (UNAUTHORIZED): {}",
            message
        ),
        _ => format!("{}: {}", code, message),
    }
}

fn parse_hardware(v: &Value) -> AiHardwareInfo {
    let assessment_obj = v.get("default_model_assessment");
    let assessment = assessment_obj
        .and_then(|a| a.get("status").or_else(|| a.get("level")).or_else(|| a.get("assessment")))
        .and_then(|s| s.as_str())
        .or_else(|| assessment_obj.and_then(|a| a.as_str()))
        .unwrap_or("unknown")
        .to_string();

    let warnings = assessment_obj
        .and_then(|a| a.get("warnings"))
        .or_else(|| v.get("warnings"))
        .and_then(|w| w.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    AiHardwareInfo {
        cpu: v
            .get("cpu")
            .or_else(|| v.get("cpu_model"))
            .and_then(|s| s.as_str())
            .unwrap_or("Unbekannt")
            .to_string(),
        cores: v
            .get("cores")
            .or_else(|| v.get("cpu_cores"))
            .and_then(|c| c.as_u64())
            .unwrap_or(0) as u32,
        total_ram_mb: v
            .get("total_ram_mb")
            .or_else(|| v.get("ram_total_mb"))
            .and_then(|r| r.as_u64())
            .unwrap_or(0),
        available_ram_mb: v
            .get("available_ram_mb")
            .or_else(|| v.get("ram_available_mb"))
            .and_then(|r| r.as_u64())
            .unwrap_or(0),
        recommended_threads: v
            .get("recommended_threads")
            .and_then(|t| t.as_u64())
            .unwrap_or(4) as u32,
        assessment,
        warnings,
    }
}

fn parse_model(v: &Value) -> AiModelInfo {
    AiModelInfo {
        name: v
            .get("name")
            .and_then(|s| s.as_str())
            .unwrap_or("Max-1-Small")
            .to_string(),
        status: v
            .get("status")
            .and_then(|s| s.as_str())
            .unwrap_or("not_installed")
            .to_string(),
        installed_version: v
            .get("installed_version")
            .and_then(|s| s.as_str())
            .map(String::from),
        available_version: v
            .get("available_version")
            .and_then(|s| s.as_str())
            .map(String::from),
        integrity_ok: v.get("integrity_ok").and_then(|b| b.as_bool()),
        integrity_issue: v
            .get("integrity_issue")
            .and_then(|s| s.as_str())
            .map(String::from),
        expected_bytes: v.get("expected_bytes").and_then(|n| n.as_u64()),
        downloaded_bytes: v.get("downloaded_bytes").and_then(|n| n.as_u64()),
    }
}

fn parse_progress(v: &Value) -> AiDownloadProgress {
    AiDownloadProgress {
        status: v
            .get("status")
            .and_then(|s| s.as_str())
            .unwrap_or("downloading")
            .to_string(),
        percent: v
            .get("percent")
            .or_else(|| v.get("progress_percent"))
            .and_then(|n| n.as_f64())
            .unwrap_or(0.0) as f32,
        downloaded_bytes: v
            .get("downloaded_bytes")
            .and_then(|n| n.as_u64())
            .unwrap_or(0),
        total_bytes: v
            .get("total_bytes")
            .or_else(|| v.get("expected_bytes"))
            .and_then(|n| n.as_u64())
            .unwrap_or(0),
        speed_mb_s: v
            .get("speed_mb_s")
            .and_then(|n| n.as_f64())
            .unwrap_or(0.0) as f32,
        eta_secs: v.get("eta_secs").and_then(|n| n.as_u64()),
    }
}

fn parse_runtime(v: &Value) -> AiRuntimeInfo {
    AiRuntimeInfo {
        state: v
            .get("state")
            .or_else(|| v.get("status"))
            .and_then(|s| s.as_str())
            .unwrap_or("unloaded")
            .to_string(),
        loaded_model: v
            .get("loaded_model")
            .and_then(|s| s.as_str())
            .map(String::from),
        active_requests: v
            .get("active_requests")
            .and_then(|n| n.as_u64())
            .unwrap_or(0),
        total_requests: v
            .get("total_requests")
            .and_then(|n| n.as_u64())
            .unwrap_or(0),
        seconds_until_idle_unload: v
            .get("seconds_until_idle_unload")
            .and_then(|n| n.as_u64()),
    }
}

pub fn parse_config_toml(raw: &str) -> AiConfig {
    let mut cfg = AiConfig::default();
    let Ok(doc) = raw.parse::<toml::Table>() else {
        return cfg;
    };

    if let Some(auth_path) = doc
        .get("ipc")
        .and_then(|t| t.get("auth_token_path"))
        .or_else(|| doc.get("auth_token_path"))
        .and_then(|v| v.as_str())
    {
        cfg.auth_token_path = auth_path.to_string();
    }

    if let Some(http_url) = doc
        .get("ipc")
        .and_then(|t| t.get("http_addr"))
        .and_then(|v| v.as_str())
    {
        cfg.http_fallback_url = Some(http_url.to_string());
    }

    if let Some(rt) = doc.get("runtime").and_then(|v| v.as_table()) {
        if let Some(v) = rt.get("idle_unload_secs").and_then(|v| v.as_integer()) {
            cfg.idle_unload_secs = v.to_string();
        }
        if let Some(v) = rt.get("reserve_system_ram_mb").and_then(|v| v.as_integer()) {
            cfg.reserve_system_ram_mb = v.to_string();
        }
    }

    if let Some(be) = doc.get("backend").and_then(|v| v.as_table()) {
        if let Some(k) = be.get("kind").and_then(|v| v.as_str()) {
            cfg.backend_kind = AiBackendKind::from_config_str(k);
        }
        if let Some(v) = be.get("llama_cpp_threads").and_then(|v| v.as_integer()) {
            cfg.llama_cpp_threads = v.to_string();
        }
        if let Some(v) = be.get("llama_cpp_gpu_layers").and_then(|v| v.as_integer()) {
            cfg.llama_cpp_gpu_layers = v.to_string();
        }
        if let Some(v) = be.get("llama_cpp_ctx_size").and_then(|v| v.as_integer()) {
            cfg.llama_cpp_ctx_size = v.to_string();
        }
    }

    cfg
}

pub fn update_config_toml(existing: &str, cfg: &AiConfig) -> Result<String, String> {
    let mut doc: toml::Table = if existing.trim().is_empty() {
        toml::Table::new()
    } else {
        existing
            .parse::<toml::Table>()
            .map_err(|e| format!("Bestehende config.toml ungültig: {}", e))?
    };

    let idle_unload = cfg
        .idle_unload_secs
        .trim()
        .parse::<i64>()
        .map_err(|_| "idle_unload_secs muss eine Zahl sein".to_string())?;
    let reserve_ram = cfg
        .reserve_system_ram_mb
        .trim()
        .parse::<i64>()
        .map_err(|_| "reserve_system_ram_mb muss eine Zahl sein".to_string())?;
    let threads = cfg
        .llama_cpp_threads
        .trim()
        .parse::<i64>()
        .map_err(|_| "llama_cpp_threads muss eine Zahl sein".to_string())?;
    let gpu_layers = cfg
        .llama_cpp_gpu_layers
        .trim()
        .parse::<i64>()
        .map_err(|_| "llama_cpp_gpu_layers muss eine Zahl sein".to_string())?;
    let ctx_size = cfg
        .llama_cpp_ctx_size
        .trim()
        .parse::<i64>()
        .map_err(|_| "llama_cpp_ctx_size muss eine Zahl sein".to_string())?;

    let rt = doc
        .entry("runtime")
        .or_insert_with(|| toml::Value::Table(toml::Table::new()))
        .as_table_mut()
        .ok_or_else(|| "[runtime] ist keine TOML-Tabelle".to_string())?;
    rt.insert("idle_unload_secs".into(), toml::Value::Integer(idle_unload));
    rt.insert(
        "reserve_system_ram_mb".into(),
        toml::Value::Integer(reserve_ram),
    );

    let be = doc
        .entry("backend")
        .or_insert_with(|| toml::Value::Table(toml::Table::new()))
        .as_table_mut()
        .ok_or_else(|| "[backend] ist keine TOML-Tabelle".to_string())?;
    be.insert(
        "kind".into(),
        toml::Value::String(cfg.backend_kind.as_config_str().to_string()),
    );
    be.insert("llama_cpp_threads".into(), toml::Value::Integer(threads));
    be.insert(
        "llama_cpp_gpu_layers".into(),
        toml::Value::Integer(gpu_layers),
    );
    be.insert("llama_cpp_ctx_size".into(), toml::Value::Integer(ctx_size));

    toml::to_string_pretty(&doc).map_err(|e| format!("TOML-Serialisierung fehlgeschlagen: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_success_and_error_envelopes() {
        let ok_raw = r#"{"ok": true, "data": {"uptime_secs": 42}}"#;
        let ok = parse_api_envelope(200, ok_raw).expect("expected ok");
        assert_eq!(ok["uptime_secs"], 42);

        let err_raw = r#"{"ok": false, "error": {"code": "INSUFFICIENT_MEMORY", "message": "need 3000 MB", "retryable": false}}"#;
        let err = parse_api_envelope(507, err_raw).expect_err("expected error");
        assert!(err.contains("INSUFFICIENT_MEMORY"));
        assert!(err.contains("need 3000 MB"));
    }

    #[test]
    fn parses_chunked_http_response() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1b\r\n{\"ok\":true,\"data\":{\"a\":1}}\r\n0\r\n\r\n";
        let (code, body) = parse_http_response(raw).expect("valid response");
        assert_eq!(code, 200);
        let data = parse_api_envelope(code, &body).expect("valid json");
        assert_eq!(data["a"], 1);
    }

    #[test]
    fn config_toml_round_trip_preserves_other_sections() {
        let initial = r#"
[ipc]
auth_token_path = "/custom/token"

[runtime]
idle_unload_secs = 120
reserve_system_ram_mb = 1024

[backend]
kind = "ollama"
llama_cpp_threads = 6
llama_cpp_gpu_layers = 0
llama_cpp_ctx_size = 2048
"#;
        let mut cfg = parse_config_toml(initial);
        assert_eq!(cfg.auth_token_path, "/custom/token");
        assert_eq!(cfg.backend_kind, AiBackendKind::Ollama);
        cfg.idle_unload_secs = "600".to_string();
        cfg.backend_kind = AiBackendKind::LlamaCpp;

        let updated = update_config_toml(initial, &cfg).expect("valid toml");
        let reparsed = parse_config_toml(&updated);
        assert_eq!(reparsed.auth_token_path, "/custom/token");
        assert_eq!(reparsed.idle_unload_secs, "600");
        assert_eq!(reparsed.backend_kind, AiBackendKind::LlamaCpp);
    }
}
