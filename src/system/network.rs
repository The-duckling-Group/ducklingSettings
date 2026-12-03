use crate::models::{NetworkStatus, SavedConnection, WifiNetwork};
use crate::system::run_cmd;

pub async fn load_network_status() -> Result<NetworkStatus, String> {
    let radio = run_cmd("nmcli", &["radio", "wifi"])
        .await
        .unwrap_or_else(|_| "disabled".to_string());
    let wifi_enabled = radio.trim().eq_ignore_ascii_case("enabled");

    let mut status = NetworkStatus {
        wifi_enabled,
        ..Default::default()
    };

    if wifi_enabled {
        if let Ok(out) = run_cmd(
            "nmcli",
            &[
                "-t",
                "-f",
                "IN-USE,SSID,SIGNAL,SECURITY",
                "device",
                "wifi",
                "list",
            ],
        )
        .await
        {
            let mut seen = std::collections::HashSet::new();
            for line in out.lines() {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 4 {
                    let in_use = parts[0].trim() == "*";
                    let ssid = parts[1].trim().to_string();
                    if ssid.is_empty() || !seen.insert(ssid.clone()) {
                        continue;
                    }
                    let signal = parts[2].trim().parse::<u8>().unwrap_or(0);
                    let security = if parts[3].trim().is_empty() {
                        "Offen".to_string()
                    } else {
                        parts[3].trim().to_string()
                    };
                    if in_use {
                        status.active_ssid = Some(ssid.clone());
                    }
                    status.networks.push(WifiNetwork {
                        ssid,
                        signal,
                        security,
                        in_use,
                    });
                }
            }
            status.networks.sort_by(|a, b| {
                b.in_use
                    .cmp(&a.in_use)
                    .then_with(|| b.signal.cmp(&a.signal))
            });
        }
    }

    if let Ok(ip_out) = run_cmd("nmcli", &["-t", "-f", "IP4.ADDRESS", "device", "show"]).await {
        for line in ip_out.lines() {
            if let Some(ip) = line.strip_prefix("IP4.ADDRESS[1]:") {
                let clean = ip.trim();
                if !clean.is_empty() && !clean.starts_with("127.") {
                    status.ip_address = Some(clean.to_string());
                    break;
                }
            }
        }
    }

    if let Ok(saved_out) =
        run_cmd("nmcli", &["-t", "-f", "NAME,TYPE,DEVICE", "connection", "show"]).await
    {
        for line in saved_out.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 3 {
                status.saved.push(SavedConnection {
                    name: parts[0].to_string(),
                    conn_type: parts[1].to_string(),
                    device: if parts[2].is_empty() {
                        "—".to_string()
                    } else {
                        parts[2].to_string()
                    },
                });
            }
        }
    }

    Ok(status)
}

pub async fn toggle_wifi(enable: bool) -> Result<String, String> {
    let state = if enable { "on" } else { "off" };
    run_cmd("nmcli", &["radio", "wifi", state]).await?;
    Ok(if enable {
        "WLAN aktiviert".to_string()
    } else {
        "WLAN deaktiviert".to_string()
    })
}

pub async fn rescan_wifi() -> Result<String, String> {
    run_cmd("nmcli", &["device", "wifi", "rescan"]).await?;
    Ok("WLAN-Scan abgeschlossen".to_string())
}

pub async fn connect_wifi(ssid: String, password: Option<String>) -> Result<String, String> {
    match password {
        Some(pw) if !pw.is_empty() => {
            run_cmd("nmcli", &["device", "wifi", "connect", &ssid, "password", &pw]).await?;
        }
        _ => {
            run_cmd("nmcli", &["device", "wifi", "connect", &ssid]).await?;
        }
    }
    Ok(format!("Mit '{}' verbunden", ssid))
}

pub async fn disconnect_wifi(ssid: String) -> Result<String, String> {
    run_cmd("nmcli", &["connection", "down", "id", &ssid]).await?;
    Ok(format!("Verbindung zu '{}' getrennt", ssid))
}

pub async fn delete_saved_connection(name: String) -> Result<String, String> {
    run_cmd("nmcli", &["connection", "delete", "id", &name]).await?;
    Ok(format!("Gespeichertes Profil '{}' entfernt", name))
}
