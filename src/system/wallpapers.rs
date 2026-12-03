use crate::models::{ColorSchemeMode, WallpaperEntry};
use crate::system::{run_cmd, run_first_available};
use iced::widget::image as iced_image;
use image::imageops::FilterType;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

const WALLPAPER_ROOT: &str = "/usr/share/wallpapers/ducklingOS";
const THUMB_WIDTH: u32 = 320;
const THUMB_HEIGHT: u32 = 180;

fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("ducklingos-settings")
        .join("wallpapers")
}

fn thumbnail_cache_path(source: &Path) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    source.hash(&mut hasher);
    if let Ok(meta) = std::fs::metadata(source) {
        if let Ok(modified) = meta.modified() {
            modified.hash(&mut hasher);
        }
    }
    let key = hasher.finish();
    cache_dir().join(format!("{:016x}.png", key))
}

fn load_or_create_thumbnail(source: &Path) -> Option<iced_image::Handle> {
    let cache_path = thumbnail_cache_path(source);
    if cache_path.exists() {
        if let Ok(bytes) = std::fs::read(&cache_path) {
            return Some(iced_image::Handle::from_bytes(bytes));
        }
    }

    let img = image::open(source).ok()?;
    let thumb = img.resize_to_fill(THUMB_WIDTH, THUMB_HEIGHT, FilterType::Triangle);

    if let Some(parent) = cache_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = thumb.save(&cache_path);

    let rgba = thumb.to_rgba8();
    Some(iced_image::Handle::from_rgba(
        rgba.width(),
        rgba.height(),
        rgba.into_raw(),
    ))
}

fn is_image_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp")
    )
}

pub async fn load_wallpapers() -> Result<Vec<WallpaperEntry>, String> {
    tokio::task::spawn_blocking(|| {
        let root = Path::new(WALLPAPER_ROOT);
        if !root.exists() {
            return Ok(Vec::new());
        }

        let mut entries = Vec::new();
        let pack_dirs = std::fs::read_dir(root)
            .map_err(|e| format!("Wallpaper-Verzeichnis nicht lesbar: {}", e))?;

        for pack_entry in pack_dirs.flatten() {
            let pack_path = pack_entry.path();
            if !pack_path.is_dir() {
                continue;
            }
            let pack_name = pack_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Standard")
                .to_string();

            if let Ok(files) = std::fs::read_dir(&pack_path) {
                for file_entry in files.flatten() {
                    let file_path = file_entry.path();
                    if file_path.is_file() && is_image_file(&file_path) {
                        let name = file_path
                            .file_stem()
                            .and_then(|n| n.to_str())
                            .unwrap_or("Wallpaper")
                            .to_string();
                        let thumbnail = load_or_create_thumbnail(&file_path);
                        entries.push(WallpaperEntry {
                            pack: pack_name.clone(),
                            name,
                            path: file_path,
                            thumbnail,
                        });
                    }
                }
            }
        }

        entries.sort_by(|a, b| a.pack.cmp(&b.pack).then_with(|| a.name.cmp(&b.name)));
        Ok(entries)
    })
    .await
    .map_err(|e| format!("Hintergrundaufgabe fehlgeschlagen: {}", e))?
}

pub async fn apply_wallpaper(path: PathBuf) -> Result<String, String> {
    let path_str = path.to_string_lossy().to_string();

    if run_cmd("plasma-apply-wallpaperimage", &[&path_str])
        .await
        .is_ok()
    {
        return Ok(format!("Wallpaper gesetzt: {}", path_str));
    }

    let script = format!(
        "var allDesktops = desktops(); for (var i = 0; i < allDesktops.length; i++) {{ var d = allDesktops[i]; d.wallpaperPlugin = 'org.kde.image'; d.currentConfigGroup = Array('Wallpaper', 'org.kde.image', 'General'); d.writeConfig('Image', 'file://{}'); }}",
        path_str.replace('\'', "\\'")
    );

    if run_first_available(&[
        (
            "qdbus6",
            &[
                "org.kde.plasmashell",
                "/PlasmaShell",
                "org.kde.PlasmaShell.evaluateScript",
                &script,
            ],
        ),
        (
            "qdbus",
            &[
                "org.kde.plasmashell",
                "/PlasmaShell",
                "org.kde.PlasmaShell.evaluateScript",
                &script,
            ],
        ),
    ])
    .await
    .is_ok()
    {
        return Ok(format!("Wallpaper via Plasma D-Bus gesetzt: {}", path_str));
    }

    update_plasma_appletsrc(&path_str)?;
    Ok(format!(
        "Wallpaper in plasma-org.kde.plasma.desktop-appletsrc hinterlegt: {}",
        path_str
    ))
}

fn update_plasma_appletsrc(path_str: &str) -> Result<(), String> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| "Benutzer-Konfigurationsverzeichnis nicht gefunden".to_string())?;
    let appletsrc = config_dir.join("plasma-org.kde.plasma.desktop-appletsrc");
    if !appletsrc.exists() {
        return Err("plasma-org.kde.plasma.desktop-appletsrc nicht gefunden".to_string());
    }

    let content = std::fs::read_to_string(&appletsrc)
        .map_err(|e| format!("Konnte appletsrc nicht lesen: {}", e))?;
    let mut updated = Vec::new();
    let mut replaced = false;

    for line in content.lines() {
        if line.starts_with("Image=") {
            updated.push(format!("Image=file://{}", path_str));
            replaced = true;
        } else {
            updated.push(line.to_string());
        }
    }

    if !replaced {
        updated.push(format!("Image=file://{}", path_str));
    }

    std::fs::write(&appletsrc, updated.join("\n"))
        .map_err(|e| format!("Konnte appletsrc nicht schreiben: {}", e))
}

pub async fn detect_color_scheme() -> ColorSchemeMode {
    let Some(config_dir) = dirs::config_dir() else {
        return ColorSchemeMode::Dark;
    };
    let kdeglobals = config_dir.join("kdeglobals");
    if let Ok(content) = tokio::fs::read_to_string(kdeglobals).await {
        if content.contains("MacTahoeLight") {
            return ColorSchemeMode::Light;
        }
    }
    ColorSchemeMode::Dark
}

pub async fn set_color_scheme(mode: ColorSchemeMode) -> Result<ColorSchemeMode, String> {
    let scheme = mode.kde_scheme_name();
    run_cmd("plasma-apply-colorscheme", &[scheme]).await?;
    Ok(mode)
}

pub async fn sync_wallpapers() -> Result<String, String> {
    run_cmd("ducklingos", &["update"]).await
}
