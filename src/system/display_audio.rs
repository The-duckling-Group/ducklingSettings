use crate::models::{AudioDevice, AudioState, DisplayMode, DisplayOutput};
use crate::system::{run_cmd, run_first_available};
use serde_json::Value;

pub async fn load_displays() -> Result<Vec<DisplayOutput>, String> {
    let raw = run_cmd("kscreen-doctor", &["-j"]).await?;
    let json: Value =
        serde_json::from_str(&raw).map_err(|e| format!("Ungültige kscreen-doctor-Ausgabe: {}", e))?;

    let mut outputs = Vec::new();
    let Some(arr) = json.get("outputs").and_then(|v| v.as_array()) else {
        return Ok(outputs);
    };

    for item in arr {
        let id = item.get("id").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Display")
            .to_string();
        let enabled = item.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
        let scale = item.get("scale").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
        let current_mode_id = item
            .get("currentModeId")
            .and_then(|v| v.as_str())
            .map(String::from)
            .or_else(|| {
                item.get("currentModeId")
                    .and_then(|v| v.as_u64())
                    .map(|n| n.to_string())
            });

        let mut modes = Vec::new();
        if let Some(mode_arr) = item.get("modes").and_then(|v| v.as_array()) {
            for m in mode_arr {
                let mode_id = m
                    .get("id")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| m.get("id").and_then(|v| v.as_u64()).map(|n| n.to_string()))
                    .unwrap_or_default();
                let size = m.get("size");
                let width = size
                    .and_then(|s| s.get("width"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                let height = size
                    .and_then(|s| s.get("height"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                let refresh_hz = m
                    .get("refreshRate")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(60.0) as f32;
                let label = if width > 0 && height > 0 {
                    format!("{}x{}", width, height)
                } else {
                    m.get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unbekannt")
                        .to_string()
                };
                let current = current_mode_id.as_deref() == Some(mode_id.as_str());
                modes.push(DisplayMode {
                    id: mode_id,
                    label,
                    width,
                    height,
                    refresh_hz,
                    current,
                });
            }
        }

        modes.sort_by(|a, b| {
            b.width
                .cmp(&a.width)
                .then_with(|| b.height.cmp(&a.height))
                .then_with(|| {
                    b.refresh_hz
                        .partial_cmp(&a.refresh_hz)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
        });

        outputs.push(DisplayOutput {
            id,
            name,
            enabled,
            scale,
            modes,
        });
    }

    Ok(outputs)
}

pub async fn set_display_mode(output_name: String, mode_id: String) -> Result<String, String> {
    let arg = format!("output.{}.mode.{}", output_name, mode_id);
    run_cmd("kscreen-doctor", &[&arg]).await?;
    Ok(format!("Auflösung für {} aktualisiert", output_name))
}

pub async fn set_display_scale(output_name: String, scale: f32) -> Result<String, String> {
    let arg = format!("output.{}.scale.{:.2}", output_name, scale);
    run_cmd("kscreen-doctor", &[&arg]).await?;
    Ok(format!("Skalierung für {} auf {:.0}% gesetzt", output_name, scale * 100.0))
}

pub async fn load_audio_state() -> Result<AudioState, String> {
    let mut state = AudioState {
        sink_volume: 50,
        source_volume: 50,
        ..Default::default()
    };

    if let Ok((vol, muted)) = read_wpctl_volume("@DEFAULT_AUDIO_SINK@").await {
        state.sink_volume = vol;
        state.sink_muted = muted;
    }
    if let Ok((vol, muted)) = read_wpctl_volume("@DEFAULT_AUDIO_SOURCE@").await {
        state.source_volume = vol;
        state.source_muted = muted;
    }

    if let Ok(status_out) = run_cmd("wpctl", &["status"]).await {
        parse_wpctl_status(&status_out, &mut state);
    } else if let Ok(sinks_out) = run_cmd("pactl", &["list", "short", "sinks"]).await {
        state.sinks = parse_pactl_short(&sinks_out);
        if let Ok(sources_out) = run_cmd("pactl", &["list", "short", "sources"]).await {
            state.sources = parse_pactl_short(&sources_out);
        }
    } else {
        return Err("Weder wpctl noch pactl verfügbar".to_string());
    }

    Ok(state)
}

async fn read_wpctl_volume(target: &str) -> Result<(u8, bool), String> {
    let out = run_cmd("wpctl", &["get-volume", target]).await?;
    let muted = out.contains("[MUTED]");
    let vol_f = out
        .split_whitespace()
        .nth(1)
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(0.5);
    Ok(((vol_f * 100.0).round().clamp(0.0, 150.0) as u8, muted))
}

fn parse_wpctl_status(raw: &str, state: &mut AudioState) {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum SectionKind {
        None,
        Sinks,
        Sources,
    }

    let mut current = SectionKind::None;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.contains("Sinks:") {
            current = SectionKind::Sinks;
            continue;
        }
        if trimmed.contains("Sources:") {
            current = SectionKind::Sources;
            continue;
        }
        if trimmed.contains("Sink endpoints:")
            || trimmed.contains("Source endpoints:")
            || trimmed.contains("Streams:")
            || trimmed.starts_with("Video")
            || trimmed.starts_with("Settings")
        {
            current = SectionKind::None;
            continue;
        }

        if current == SectionKind::None {
            continue;
        }

        let cleaned = trimmed.trim_start_matches(['│', '├', '└', '─', ' ']);
        let is_default = cleaned.starts_with('*');
        let cleaned = cleaned.trim_start_matches('*').trim();

        if let Some((id_part, rest)) = cleaned.split_once('.') {
            let id = id_part.trim();
            if id.chars().all(|c| c.is_ascii_digit()) && !id.is_empty() {
                let name = rest
                    .split('[')
                    .next()
                    .unwrap_or(rest)
                    .trim()
                    .to_string();
                let dev = AudioDevice {
                    id: id.to_string(),
                    name,
                    is_default,
                };
                match current {
                    SectionKind::Sinks => state.sinks.push(dev),
                    SectionKind::Sources => state.sources.push(dev),
                    SectionKind::None => {}
                }
            }
        }
    }
}

fn parse_pactl_short(raw: &str) -> Vec<AudioDevice> {
    raw.lines()
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            let id = cols.next()?;
            let name = cols.next()?;
            Some(AudioDevice {
                id: id.to_string(),
                name: name.to_string(),
                is_default: false,
            })
        })
        .collect()
}

pub async fn set_volume(target: &'static str, percent: u8) -> Result<(), String> {
    let val = format!("{:.2}", (percent as f32) / 100.0);
    run_first_available(&[
        ("wpctl", &["set-volume", target, &val]),
        (
            "pactl",
            &[
                if target.contains("SOURCE") {
                    "set-source-volume"
                } else {
                    "set-sink-volume"
                },
                if target.contains("SOURCE") {
                    "@DEFAULT_SOURCE@"
                } else {
                    "@DEFAULT_SINK@"
                },
                &format!("{}%", percent),
            ],
        ),
    ])
    .await
    .map(|_| ())
}

pub async fn toggle_mute(target: &'static str) -> Result<(), String> {
    run_first_available(&[
        ("wpctl", &["set-mute", target, "toggle"]),
        (
            "pactl",
            &[
                if target.contains("SOURCE") {
                    "set-source-mute"
                } else {
                    "set-sink-mute"
                },
                if target.contains("SOURCE") {
                    "@DEFAULT_SOURCE@"
                } else {
                    "@DEFAULT_SINK@"
                },
                "toggle",
            ],
        ),
    ])
    .await
    .map(|_| ())
}

pub async fn set_default_audio_device(id: String) -> Result<String, String> {
    run_cmd("wpctl", &["set-default", &id]).await?;
    Ok("Standard-Audiogerät gewechselt".to_string())
}
