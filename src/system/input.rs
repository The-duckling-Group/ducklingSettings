use crate::models::InputSettings;
use crate::system::{run_cmd, run_first_available};

pub async fn load_input_settings() -> Result<InputSettings, String> {
    let mut settings = InputSettings {
        layouts: vec!["de".to_string()],
        model: "pc105".to_string(),
        variant: String::new(),
        pointer_speed: 0.0,
        natural_scrolling: false,
    };

    if let Ok(out) = run_cmd("localectl", &["status"]).await {
        for line in out.lines() {
            let trimmed = line.trim();
            if let Some(val) = trimmed.strip_prefix("X11 Layout:") {
                let list: Vec<String> = val
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                if !list.is_empty() {
                    settings.layouts = list;
                }
            } else if let Some(val) = trimmed.strip_prefix("X11 Model:") {
                let v = val.trim();
                if !v.is_empty() {
                    settings.model = v.to_string();
                }
            } else if let Some(val) = trimmed.strip_prefix("X11 Variant:") {
                settings.variant = val.trim().to_string();
            }
        }
    }

    if let Some(cfg_dir) = dirs::config_dir() {
        let kxkbrc = cfg_dir.join("kxkbrc");
        if let Ok(content) = tokio::fs::read_to_string(kxkbrc).await {
            for line in content.lines() {
                if let Some(val) = line.strip_prefix("LayoutList=") {
                    let list: Vec<String> = val
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                    if !list.is_empty() {
                        settings.layouts = list;
                    }
                } else if let Some(val) = line.strip_prefix("Model=") {
                    if !val.trim().is_empty() {
                        settings.model = val.trim().to_string();
                    }
                } else if let Some(val) = line.strip_prefix("VariantList=") {
                    settings.variant = val.trim().to_string();
                }
            }
        }

        let kcminputrc = cfg_dir.join("kcminputrc");
        if let Ok(content) = tokio::fs::read_to_string(kcminputrc).await {
            for line in content.lines() {
                if let Some(val) = line.strip_prefix("PointerAcceleration=") {
                    if let Ok(parsed) = val.trim().parse::<f32>() {
                        settings.pointer_speed = parsed.clamp(-1.0, 1.0);
                    }
                } else if let Some(val) = line.strip_prefix("NaturalScroll=") {
                    settings.natural_scrolling = val.trim().eq_ignore_ascii_case("true");
                }
            }
        }
    }

    Ok(settings)
}

pub async fn apply_keyboard_settings(settings: InputSettings) -> Result<String, String> {
    let layout_str = if settings.layouts.is_empty() {
        "de".to_string()
    } else {
        settings.layouts.join(",")
    };
    let model_str = if settings.model.trim().is_empty() {
        "pc105".to_string()
    } else {
        settings.model.trim().to_string()
    };
    let variant_str = settings.variant.trim().to_string();

    let _ = run_first_available(&[
        (
            "kwriteconfig6",
            &[
                "--file",
                "kxkbrc",
                "--group",
                "Layout",
                "--key",
                "LayoutList",
                &layout_str,
            ],
        ),
        (
            "kwriteconfig5",
            &[
                "--file",
                "kxkbrc",
                "--group",
                "Layout",
                "--key",
                "LayoutList",
                &layout_str,
            ],
        ),
    ])
    .await;

    let _ = run_first_available(&[
        (
            "kwriteconfig6",
            &[
                "--file",
                "kxkbrc",
                "--group",
                "Layout",
                "--key",
                "Model",
                &model_str,
            ],
        ),
        (
            "kwriteconfig5",
            &[
                "--file",
                "kxkbrc",
                "--group",
                "Layout",
                "--key",
                "Model",
                &model_str,
            ],
        ),
    ])
    .await;

    let _ = run_first_available(&[
        (
            "kwriteconfig6",
            &[
                "--file",
                "kxkbrc",
                "--group",
                "Layout",
                "--key",
                "VariantList",
                &variant_str,
            ],
        ),
        (
            "kwriteconfig5",
            &[
                "--file",
                "kxkbrc",
                "--group",
                "Layout",
                "--key",
                "VariantList",
                &variant_str,
            ],
        ),
    ])
    .await;

    let _ = run_first_available(&[
        (
            "qdbus6",
            &["org.kde.keyboard", "/Layouts", "org.kde.KeyboardLayouts.reloadConfig"],
        ),
        (
            "qdbus",
            &["org.kde.keyboard", "/Layouts", "org.kde.KeyboardLayouts.reloadConfig"],
        ),
    ])
    .await;

    let _ = run_cmd(
        "localectl",
        &[
            "set-x11-keymap",
            &layout_str,
            &model_str,
            &variant_str,
        ],
    )
    .await;

    Ok(format!("Tastaturlayout ({}) übernommen", layout_str))
}

pub async fn apply_pointer_settings(
    pointer_speed: f32,
    natural_scrolling: bool,
) -> Result<String, String> {
    let speed_str = format!("{:.2}", pointer_speed);
    let nat_str = if natural_scrolling { "true" } else { "false" };

    for group in ["Mouse", "Libinput"] {
        let _ = run_first_available(&[
            (
                "kwriteconfig6",
                &[
                    "--file",
                    "kcminputrc",
                    "--group",
                    group,
                    "--key",
                    "PointerAcceleration",
                    &speed_str,
                ],
            ),
            (
                "kwriteconfig5",
                &[
                    "--file",
                    "kcminputrc",
                    "--group",
                    group,
                    "--key",
                    "PointerAcceleration",
                    &speed_str,
                ],
            ),
        ])
        .await;

        let _ = run_first_available(&[
            (
                "kwriteconfig6",
                &[
                    "--file",
                    "kcminputrc",
                    "--group",
                    group,
                    "--key",
                    "NaturalScroll",
                    nat_str,
                ],
            ),
            (
                "kwriteconfig5",
                &[
                    "--file",
                    "kcminputrc",
                    "--group",
                    group,
                    "--key",
                    "NaturalScroll",
                    nat_str,
                ],
            ),
        ])
        .await;
    }

    let _ = run_first_available(&[
        (
            "qdbus6",
            &["org.kde.KWin", "/KWin", "org.kde.KWin.reconfigure"],
        ),
        (
            "qdbus",
            &["org.kde.KWin", "/KWin", "org.kde.KWin.reconfigure"],
        ),
    ])
    .await;

    Ok("Maus- & Touchpad-Einstellungen gespeichert".to_string())
}
