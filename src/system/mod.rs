pub mod ai;
pub mod bluetooth;
pub mod display_audio;
pub mod duckling_ai;
pub mod feedback;
pub mod input;
pub mod network;
pub mod system_update;
pub mod users;
pub mod wallpapers;

use tokio::process::Command;

/// Execute a system command asynchronously and return stdout on success or a clean error message.
pub async fn run_cmd(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .await
        .map_err(|e| format!("Tool '{}' nicht verfügbar oder konnte nicht gestartet werden: {}", program, e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        Err(format!(
            "'{} {}' fehlgeschlagen ({}): {}",
            program,
            args.join(" "),
            output.status,
            if detail.is_empty() {
                "Unbekannter Fehler".to_string()
            } else {
                detail
            }
        ))
    }
}

/// Try running the first available command from a candidate list.
pub async fn run_first_available(candidates: &[(&str, &[&str])]) -> Result<String, String> {
    let mut last_err = String::from("Kein passendes System-Tool gefunden.");
    for (prog, args) in candidates {
        match run_cmd(prog, args).await {
            Ok(out) => return Ok(out),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}
