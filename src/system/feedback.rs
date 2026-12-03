use crate::models::{FeedbackCategory, SystemInfo};
use crate::system::run_cmd;

const GITHUB_NEW_ISSUE_URL: &str = "https://github.com/the-duckling-group/ducklingOS/issues/new";

pub fn build_diagnostics_bundle(
    info: &SystemInfo,
    category: FeedbackCategory,
    title: &str,
    description: &str,
    include_logs: bool,
) -> String {
    let mut out = format!(
        "### Kategorie\n{}\n\n### Titel\n{}\n\n### Beschreibung\n{}\n\n### System-Informationen\n- OS: {} ({} / {})\n- Kernel: {}\n- CPU: {}\n- RAM: {} / {}\n",
        category,
        title.trim(),
        description.trim(),
        info.os_name,
        info.version,
        info.codename,
        info.kernel,
        info.cpu,
        info.ram_used,
        info.ram_total
    );

    if include_logs {
        out.push_str("\n### Logs\nLetzte System-Logs via `journalctl -p 3 -n 25` bitte bei Bedarf anfügen.\n");
    }

    out
}

pub fn build_github_issue_url(
    info: &SystemInfo,
    category: FeedbackCategory,
    title: &str,
    description: &str,
    include_logs: bool,
) -> String {
    let body = build_diagnostics_bundle(info, category, title, description, include_logs);
    format!(
        "{}?title={}&labels={}&body={}",
        GITHUB_NEW_ISSUE_URL,
        urlencoding::encode(title.trim()),
        urlencoding::encode(category.label_param()),
        urlencoding::encode(&body)
    )
}

pub async fn open_github_issue(url: String) -> Result<String, String> {
    run_cmd("xdg-open", &[&url]).await?;
    Ok("GitHub-Issue im Browser geöffnet".to_string())
}
