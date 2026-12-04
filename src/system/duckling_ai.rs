use crate::models::{DucklingAiBarState, DucklingBarModelState, DucklingBarServiceHealth};
use crate::system::{run_cmd, run_first_available};
use serde_json::Value;
use std::path::PathBuf;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::process::Command;

const DEFAULT_SERVICES_URL: &str = "http://127.0.0.1:11435";
const DEFAULT_PORT: u16 = 11435;
const USER_SERVICE_NAME: &str = "ducklingai-services";
const SETUP_SHORTCUT_SCRIPT: &str = "/usr/lib/ducklingai-bar/setup-shortcut.sh";

/// Parse and validate that the configured URL is strictly loopback-only.
pub fn resolve_loopback_addr(raw_url: Option<&str>) -> Result<(String, String), String> {
    let url = raw_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_SERVICES_URL);

    let without_scheme = url
        .strip_prefix("http://")
        .ok_or_else(|| "Nur lokales HTTP (http://) auf Loopback ist erlaubt".to_string())?;
    let host_port = without_scheme.split('/').next().unwrap_or("");

    let (host, port) = if let Some(rest) = host_port.strip_prefix('[') {
        let (h, p) = rest
            .split_once(']')
            .ok_or_else(|| "Ungültige IPv6-Loopback-Adresse".to_string())?;
        let port = p
            .strip_prefix(':')
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(DEFAULT_PORT);
        (h, port)
    } else if let Some((h, p)) = host_port.rsplit_once(':') {
        let port = p
            .parse::<u16>()
            .map_err(|_| "Ungültiger Port in DUCKLINGAI_SERVICES_URL".to_string())?;
        (h, port)
    } else {
        (host_port, DEFAULT_PORT)
    };

    let is_loopback = matches!(host, "127.0.0.1" | "localhost" | "::1");
    if !is_loopback {
        return Err(format!(
            "Sicherheitsblock: '{}' ist kein Loopback-Host (nur 127.0.0.1, localhost, ::1 erlaubt)",
            host
        ));
    }

    let connect_addr = if host == "::1" {
        format!("[::1]:{}", port)
    } else {
        format!("{}:{}", host, port)
    };

    Ok((url.trim_end_matches('/').to_string(), connect_addr))
}

pub async fn load_state() -> DucklingAiBarState {
    let env_url = std::env::var("DUCKLINGAI_SERVICES_URL").ok();
    let (service_url, connect_addr) = match resolve_loopback_addr(env_url.as_deref()) {
        Ok(pair) => pair,
        Err(err) => {
            return DucklingAiBarState {
                service_url: env_url.unwrap_or_else(|| DEFAULT_SERVICES_URL.to_string()),
                health: DucklingBarServiceHealth::Error(err),
                systemd_user_active: "unknown".to_string(),
                autostart_enabled: is_autostart_enabled().await,
                shortcut_status: check_shortcut_status().await,
                ..Default::default()
            };
        }
    };

    let systemd_user_active = run_cmd("systemctl", &["--user", "is-active", USER_SERVICE_NAME])
        .await
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "inactive".to_string());

    let token = read_user_auth_token().await;
    let health_res = match loopback_request(&connect_addr, "GET", "/health", None, token.as_deref()).await {
        Ok(v) => Ok(v),
        Err(_) => loopback_request(&connect_addr, "GET", "/v1/health", None, token.as_deref()).await,
    };

    let (health, resource_hint) = match health_res {
        Ok(v) => (DucklingBarServiceHealth::Active, extract_resource_hint(&v)),
        Err(e) => {
            if systemd_user_active == "failed" {
                (DucklingBarServiceHealth::Error(e), None)
            } else {
                (DucklingBarServiceHealth::Offline, None)
            }
        }
    };

    let model_state = if health == DucklingBarServiceHealth::Active {
        fetch_max1_state(&connect_addr, token.as_deref()).await
    } else {
        DucklingBarModelState::NotInstalled
    };

    DucklingAiBarState {
        service_url,
        health,
        systemd_user_active,
        resource_hint,
        model_state,
        autostart_enabled: is_autostart_enabled().await,
        shortcut_status: check_shortcut_status().await,
    }
}

pub async fn control_user_service(action: &'static str) -> Result<String, String> {
    run_cmd("systemctl", &["--user", action, USER_SERVICE_NAME]).await?;
    Ok(match action {
        "start" => "ducklingAI Services gestartet".to_string(),
        "stop" => "ducklingAI Services gestoppt".to_string(),
        "restart" => "ducklingAI Services neu gestartet".to_string(),
        _ => "Service-Befehl ausgeführt".to_string(),
    })
}

pub async fn install_max1_small() -> Result<String, String> {
    let env_url = std::env::var("DUCKLINGAI_SERVICES_URL").ok();
    let (_, connect_addr) = resolve_loopback_addr(env_url.as_deref())?;
    let token = read_user_auth_token().await;
    let body = r#"{"model":"max-1-small"}"#;
    loopback_request(
        &connect_addr,
        "POST",
        "/v1/models/install",
        Some(body),
        token.as_deref(),
    )
    .await?;
    Ok("Installation von Max-1-Small gestartet".to_string())
}

pub async fn unload_or_remove_max1_small(remove: bool) -> Result<String, String> {
    let env_url = std::env::var("DUCKLINGAI_SERVICES_URL").ok();
    let (_, connect_addr) = resolve_loopback_addr(env_url.as_deref())?;
    let token = read_user_auth_token().await;
    if remove {
        loopback_request(
            &connect_addr,
            "DELETE",
            "/v1/models/max-1-small",
            None,
            token.as_deref(),
        )
        .await?;
        Ok("Max-1-Small entfernt".to_string())
    } else {
        loopback_request(
            &connect_addr,
            "POST",
            "/v1/models/max-1-small/unload",
            None,
            token.as_deref(),
        )
        .await?;
        Ok("Max-1-Small entladen".to_string())
    }
}

pub async fn set_autostart(enable: bool) -> Result<String, String> {
    let path = autostart_desktop_path()
        .ok_or_else(|| "Konnte Autostart-Verzeichnis nicht ermitteln".to_string())?;

    if enable {
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| format!("Autostart-Ordner konnte nicht erstellt werden: {}", e))?;
        }
        tokio::fs::write(&path, render_autostart_desktop())
            .await
            .map_err(|e| format!("Autostart-Datei konnte nicht geschrieben werden: {}", e))?;
        Ok("Autostart für ducklingAI Bar aktiviert".to_string())
    } else {
        if path.exists() {
            tokio::fs::remove_file(&path)
                .await
                .map_err(|e| format!("Autostart-Datei konnte nicht entfernt werden: {}", e))?;
        }
        Ok("Autostart für ducklingAI Bar deaktiviert".to_string())
    }
}

pub async fn repair_alt_space_shortcut() -> Result<String, String> {
    if std::path::Path::new(SETUP_SHORTCUT_SCRIPT).exists() {
        run_cmd("sh", &[SETUP_SHORTCUT_SCRIPT]).await?;
        return Ok("Shortcut Alt + Space über setup-shortcut.sh eingerichtet".to_string());
    }

    // Clear conflicting KRunner Alt+Space binding on KDE Plasma 6 and reload kglobalaccel
    let _ = run_first_available(&[
        (
            "kwriteconfig6",
            &[
                "--file",
                "kglobalshortcutsrc",
                "--group",
                "services",
                "--group",
                "org.kde.krunner.desktop",
                "--key",
                "_launch",
                "Search,Search,Search",
            ],
        ),
        (
            "kwriteconfig5",
            &[
                "--file",
                "kglobalshortcutsrc",
                "--group",
                "org.kde.krunner.desktop",
                "--key",
                "_launch",
                "Search,Search,Search",
            ],
        ),
    ])
    .await;

    let _ = run_first_available(&[
        (
            "kwriteconfig6",
            &[
                "--file",
                "kglobalshortcutsrc",
                "--group",
                "services",
                "--group",
                "ducklingai-bar.desktop",
                "--key",
                "_launch",
                "Alt+Space,Alt+Space,ducklingAI Bar öffnen",
            ],
        ),
        (
            "kwriteconfig5",
            &[
                "--file",
                "kglobalshortcutsrc",
                "--group",
                "ducklingai-bar.desktop",
                "--key",
                "_launch",
                "Alt+Space,Alt+Space,ducklingAI Bar öffnen",
            ],
        ),
    ])
    .await?;

    let _ = run_first_available(&[
        ("qdbus6", &["org.kde.KWin", "/KWin", "org.kde.KWin.reconfigure"]),
        ("qdbus", &["org.kde.KWin", "/KWin", "org.kde.KWin.reconfigure"]),
    ])
    .await;

    Ok("Shortcut Alt + Space für ducklingAI Bar konfiguriert".to_string())
}

pub async fn open_duckling_ai_bar() -> Result<String, String> {
    Command::new("ducklingai-bar")
        .arg("--show")
        .spawn()
        .map_err(|e| format!("ducklingai-bar konnte nicht gestartet werden: {}", e))?;
    Ok("ducklingAI Bar geöffnet".to_string())
}

fn autostart_desktop_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("autostart").join("ducklingai-bar.desktop"))
}

pub fn render_autostart_desktop() -> &'static str {
    "[Desktop Entry]\nType=Application\nName=ducklingAI Bar\nComment=Lokale KI-Schnellleiste (Alt + Space)\nExec=ducklingai-bar --daemon\nIcon=duckling\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
}

async fn is_autostart_enabled() -> bool {
    let Some(path) = autostart_desktop_path() else {
        return false;
    };
    let Ok(content) = tokio::fs::read_to_string(path).await else {
        return false;
    };
    !content.contains("Hidden=true") && !content.contains("X-GNOME-Autostart-enabled=false")
}

async fn check_shortcut_status() -> String {
    let Some(cfg) = dirs::config_dir() else {
        return "Unbekannt".to_string();
    };
    let shortcuts = cfg.join("kglobalshortcutsrc");
    let Ok(content) = tokio::fs::read_to_string(shortcuts).await else {
        return "Nicht konfiguriert".to_string();
    };
    if content.contains("ducklingai-bar") && content.contains("Alt+Space") {
        "Alt + Space aktiv".to_string()
    } else if content.contains("krunner") && content.contains("Alt+Space") {
        "Konflikt mit KRunner (Alt+Space)".to_string()
    } else {
        "Nicht zugewiesen".to_string()
    }
}

async fn read_user_auth_token() -> Option<String> {
    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
        let p = PathBuf::from(runtime_dir).join("ducklingai/auth.token");
        if let Ok(tok) = tokio::fs::read_to_string(p).await {
            let trimmed = tok.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    if let Some(data_dir) = dirs::data_local_dir() {
        let p = data_dir.join("ducklingai/auth.token");
        if let Ok(tok) = tokio::fs::read_to_string(p).await {
            let trimmed = tok.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

async fn fetch_max1_state(connect_addr: &str, token: Option<&str>) -> DucklingBarModelState {
    if let Ok(v) = loopback_request(connect_addr, "GET", "/v1/models/max-1-small", None, token).await {
        return parse_model_state(&v);
    }
    if let Ok(list) = loopback_request(connect_addr, "GET", "/v1/models", None, token).await {
        if let Some(arr) = list
            .get("models")
            .and_then(|v| v.as_array())
            .or_else(|| list.as_array())
        {
            if let Some(found) = arr.iter().find(|m| {
                m.get("id")
                    .or_else(|| m.get("name"))
                    .and_then(|s| s.as_str())
                    .map(|s| s.eq_ignore_ascii_case("max-1-small"))
                    .unwrap_or(false)
            }) {
                return parse_model_state(found);
            }
        }
    }
    DucklingBarModelState::NotInstalled
}

pub fn parse_model_state(v: &Value) -> DucklingBarModelState {
    let status = v
        .get("status")
        .and_then(|s| s.as_str())
        .unwrap_or("not_installed")
        .to_ascii_lowercase();

    match status.as_str() {
        "installed" | "ready" | "loaded" => DucklingBarModelState::Ready,
        "downloading" | "installing" | "verifying" | "loading" => {
            let pct = v
                .get("progress_percent")
                .or_else(|| v.get("percent"))
                .and_then(|n| n.as_f64())
                .map(|p| p.round().clamp(0.0, 100.0) as u8);
            DucklingBarModelState::Installing {
                progress_percent: pct,
                detail: status,
            }
        }
        _ => DucklingBarModelState::NotInstalled,
    }
}

fn extract_resource_hint(v: &Value) -> Option<String> {
    if let Some(hint) = v.get("resource_hint").and_then(|s| s.as_str()) {
        return Some(hint.to_string());
    }
    let ram = v
        .get("available_ram_mb")
        .or_else(|| v.get("memory_limit_mb"))
        .and_then(|n| n.as_u64());
    let threads = v.get("threads").and_then(|n| n.as_u64());
    match (ram, threads) {
        (Some(r), Some(t)) => Some(format!("{} MB RAM · {} Threads", r, t)),
        (Some(r), None) => Some(format!("{} MB RAM verfügbar", r)),
        (None, Some(t)) => Some(format!("{} Threads", t)),
        (None, None) => None,
    }
}

async fn loopback_request(
    addr: &str,
    method: &str,
    path: &str,
    body: Option<&str>,
    token: Option<&str>,
) -> Result<Value, String> {
    let payload = body.unwrap_or("");
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAccept: application/json\r\n"
    );
    if let Some(tok) = token {
        req.push_str(&format!("Authorization: Bearer {}\r\n", tok));
    }
    if !payload.is_empty() {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            payload.len(),
            payload
        ));
    } else {
        req.push_str("Content-Length: 0\r\n\r\n");
    }

    let mut stream = TcpStream::connect(addr)
        .await
        .map_err(|e| format!("Lokaler Service nicht erreichbar: {}", e))?;
    stream
        .write_all(req.as_bytes())
        .await
        .map_err(|e| format!("Anfrage fehlgeschlagen: {}", e))?;

    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .await
        .map_err(|e| format!("Antwort konnte nicht gelesen werden: {}", e))?;

    let raw = String::from_utf8_lossy(&buf);
    let (head, resp_body) = raw
        .split_once("\r\n\r\n")
        .or_else(|| raw.split_once("\n\n"))
        .ok_or_else(|| "Ungültige HTTP-Antwort".to_string())?;

    let code = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);

    if !(200..300).contains(&code) {
        return Err(format!("Service-Fehler (HTTP {})", code));
    }

    if resp_body.trim().is_empty() {
        return Ok(Value::Null);
    }

    serde_json::from_str(resp_body)
        .map_err(|e| format!("Ungültiges JSON vom Service: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_loopback_hosts_only() {
        assert!(resolve_loopback_addr(None).is_ok());
        assert!(resolve_loopback_addr(Some("http://127.0.0.1:11435")).is_ok());
        assert!(resolve_loopback_addr(Some("http://localhost:11435")).is_ok());
        assert!(resolve_loopback_addr(Some("http://[::1]:11435")).is_ok());

        assert!(resolve_loopback_addr(Some("https://127.0.0.1:11435")).is_err());
        assert!(resolve_loopback_addr(Some("http://api.openai.com")).is_err());
        assert!(resolve_loopback_addr(Some("http://192.168.1.50:11435")).is_err());
    }

    #[test]
    fn parses_model_states() {
        let ready = serde_json::json!({"status": "ready"});
        assert_eq!(parse_model_state(&ready), DucklingBarModelState::Ready);

        let installing = serde_json::json!({"status": "downloading", "progress_percent": 42.4});
        assert_eq!(
            parse_model_state(&installing),
            DucklingBarModelState::Installing {
                progress_percent: Some(42),
                detail: "downloading".to_string()
            }
        );

        let missing = serde_json::json!({"status": "not_installed"});
        assert_eq!(parse_model_state(&missing), DucklingBarModelState::NotInstalled);
    }

    #[test]
    fn renders_autostart_desktop_entry() {
        let entry = render_autostart_desktop();
        assert!(entry.contains("Exec=ducklingai-bar --daemon"));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
    }
}
