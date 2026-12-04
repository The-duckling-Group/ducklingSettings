use crate::models::{InstalledVersions, SystemInfo};
use crate::system::{run_cmd, run_first_available};

const INSTALLED_VERSIONS_PATH: &str = "/var/lib/ducklingos/installed-versions.json";

pub async fn load_system_info() -> Result<SystemInfo, String> {
    let mut info = SystemInfo {
        os_name: "ducklingOS".to_string(),
        version: "Rolling".to_string(),
        codename: "Obsidian".to_string(),
        last_updated: "Unbekannt".to_string(),
        kernel: "Unbekannt".to_string(),
        cpu: "Unbekannt".to_string(),
        ram_total: "Unbekannt".to_string(),
        ram_used: "Unbekannt".to_string(),
    };

    if let Ok(raw) = tokio::fs::read_to_string(INSTALLED_VERSIONS_PATH).await {
        if let Ok(parsed) = serde_json::from_str::<InstalledVersions>(&raw) {
            if let Some(name) = parsed.os_name {
                info.os_name = name;
            }
            if let Some(ver) = parsed.version {
                info.version = ver;
            }
            if let Some(code) = parsed.codename {
                info.codename = code;
            }
            if let Some(ts) = parsed.last_updated {
                info.last_updated = ts;
            }
        }
    } else if let Ok(os_release) = tokio::fs::read_to_string("/etc/os-release").await {
        for line in os_release.lines() {
            if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
                info.os_name = val.trim_matches('"').to_string();
            } else if let Some(val) = line.strip_prefix("VERSION_ID=") {
                info.version = val.trim_matches('"').to_string();
            } else if let Some(val) = line.strip_prefix("VERSION_CODENAME=") {
                info.codename = val.trim_matches('"').to_string();
            }
        }
    }

    if let Ok(kernel) = run_cmd("uname", &["-r"]).await {
        info.kernel = kernel.trim().to_string();
    }

    if let Ok(cpuinfo) = tokio::fs::read_to_string("/proc/cpuinfo").await {
        for line in cpuinfo.lines() {
            if let Some(model) = line.strip_prefix("model name") {
                if let Some((_, val)) = model.split_once(':') {
                    info.cpu = val.trim().to_string();
                    break;
                }
            }
        }
    }

    if let Ok(meminfo) = tokio::fs::read_to_string("/proc/meminfo").await {
        let mut total_kb: u64 = 0;
        let mut avail_kb: u64 = 0;
        for line in meminfo.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                total_kb = rest
                    .split_whitespace()
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0);
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                avail_kb = rest
                    .split_whitespace()
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0);
            }
        }
        if total_kb > 0 {
            let total_gb = total_kb as f64 / 1_048_576.0;
            let used_gb = total_kb.saturating_sub(avail_kb) as f64 / 1_048_576.0;
            info.ram_total = format!("{:.1} GiB", total_gb);
            info.ram_used = format!("{:.1} GiB", used_gb);
        }
    }

    Ok(info)
}

pub async fn run_system_update() -> Result<String, String> {
    let shell_cmd = "trap 'exit 0' INT TERM; ducklingos update";
    run_first_available(&[
        ("konsole", &["--nofork", "-e", "sh", "-c", shell_cmd]),
        ("kitty", &["sh", "-c", shell_cmd]),
        ("alacritty", &["-e", "sh", "-c", shell_cmd]),
        ("foot", &["sh", "-c", shell_cmd]),
        ("xterm", &["-e", "sh", "-c", shell_cmd]),
    ])
    .await
}
