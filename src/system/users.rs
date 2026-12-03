use crate::models::UserAccountInfo;
use crate::system::run_cmd;
use iced::widget::image as iced_image;
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

const SDDM_AUTOLOGIN_CONF: &str = "/etc/sddm.conf.d/ducklingos-autologin.conf";

pub async fn load_user_info() -> Result<UserAccountInfo, String> {
    let username = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "duckling".to_string());

    let hostname = run_cmd("hostname", &[])
        .await
        .map(|s| s.trim().to_string())
        .or_else(|_| std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_string()))
        .unwrap_or_else(|_| "ducklingOS".to_string());

    let avatar_path = dirs::home_dir()
        .map(|h| h.join(".face.icon"))
        .filter(|p| p.exists())
        .or_else(|| {
            let p = PathBuf::from(format!("/var/lib/AccountsService/icons/{}", username));
            p.exists().then_some(p)
        });

    let avatar_handle = avatar_path
        .as_ref()
        .and_then(|p| std::fs::read(p).ok())
        .map(iced_image::Handle::from_bytes);

    let autologin_enabled = tokio::fs::read_to_string(SDDM_AUTOLOGIN_CONF)
        .await
        .map(|content| content.contains(&format!("User={}", username)))
        .unwrap_or(false);

    Ok(UserAccountInfo {
        username,
        hostname,
        avatar_path,
        avatar_handle,
        autologin_enabled,
    })
}

pub async fn set_hostname(new_hostname: String) -> Result<String, String> {
    let clean = new_hostname.trim();
    if clean.is_empty() {
        return Err("Hostname darf nicht leer sein".to_string());
    }
    run_cmd("pkexec", &["hostnamectl", "set-hostname", clean]).await?;
    Ok(format!("Hostname auf '{}' geändert", clean))
}

pub async fn set_avatar(source_path: String) -> Result<String, String> {
    let clean = source_path.trim();
    let src = PathBuf::from(clean);
    if !src.exists() {
        return Err("Angegebene Bilddatei existiert nicht".to_string());
    }
    let home = dirs::home_dir().ok_or_else(|| "Home-Verzeichnis nicht gefunden".to_string())?;
    let dest = home.join(".face.icon");
    tokio::fs::copy(&src, &dest)
        .await
        .map_err(|e| format!("Profilbild konnte nicht kopiert werden: {}", e))?;
    Ok("Profilbild aktualisiert".to_string())
}

pub async fn change_password(username: String, new_password: String) -> Result<String, String> {
    if new_password.len() < 4 {
        return Err("Passwort muss mindestens 4 Zeichen lang sein".to_string());
    }

    let mut child = Command::new("pkexec")
        .arg("chpasswd")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("pkexec chpasswd konnte nicht gestartet werden: {}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
        let payload = format!("{}:{}\n", username, new_password);
        stdin
            .write_all(payload.as_bytes())
            .await
            .map_err(|e| format!("Konnte Passwort nicht übergeben: {}", e))?;
    }

    let output = child
        .wait_with_output()
        .await
        .map_err(|e| format!("Fehler bei Passwortänderung: {}", e))?;

    if output.status.success() {
        Ok("Passwort erfolgreich geändert".to_string())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            "Passwortänderung abgebrochen oder fehlgeschlagen".to_string()
        } else {
            err
        })
    }
}

pub async fn set_autologin(username: String, enable: bool) -> Result<String, String> {
    let content = if enable {
        format!("[Autologin]\nUser={}\nSession=plasma\n", username)
    } else {
        "[Autologin]\nUser=\nSession=\n".to_string()
    };

    let cmd = format!(
        "mkdir -p /etc/sddm.conf.d && printf '%s' '{}' > {}",
        content.replace('\'', "'\\''"),
        SDDM_AUTOLOGIN_CONF
    );

    run_cmd("pkexec", &["sh", "-c", &cmd]).await?;
    Ok(if enable {
        "SDDM Autologin aktiviert".to_string()
    } else {
        "SDDM Autologin deaktiviert".to_string()
    })
}
