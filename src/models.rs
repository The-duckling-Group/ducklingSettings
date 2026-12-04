use iced::widget::image as iced_image;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Wallpapers,
    Network,
    Bluetooth,
    DisplayAudio,
    Input,
    Users,
    Ai,
    SystemUpdate,
    Feedback,
}

impl Section {
    pub const ALL: [Section; 9] = [
        Section::Wallpapers,
        Section::Network,
        Section::Bluetooth,
        Section::DisplayAudio,
        Section::Input,
        Section::Users,
        Section::Ai,
        Section::SystemUpdate,
        Section::Feedback,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Section::Wallpapers => "Wallpapers & Design",
            Section::Network => "WLAN & Netzwerk",
            Section::Bluetooth => "Bluetooth",
            Section::DisplayAudio => "Display & Audio",
            Section::Input => "Tastatur & Eingabe",
            Section::Users => "Benutzer & Konto",
            Section::Ai => "AI",
            Section::SystemUpdate => "System & Updates",
            Section::Feedback => "Feedback",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiSubSection {
    #[default]
    General,
    DucklingAiBar,
}

impl AiSubSection {
    pub const ALL: [AiSubSection; 2] = [AiSubSection::General, AiSubSection::DucklingAiBar];

    pub fn label(self) -> &'static str {
        match self {
            AiSubSection::General => "General",
            AiSubSection::DucklingAiBar => "ducklingAI Bar",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WallpaperEntry {
    pub pack: String,
    pub name: String,
    pub path: PathBuf,
    pub thumbnail: Option<iced_image::Handle>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSchemeMode {
    Dark,
    Light,
}

impl ColorSchemeMode {
    pub fn kde_scheme_name(self) -> &'static str {
        match self {
            ColorSchemeMode::Dark => "MacTahoeDark",
            ColorSchemeMode::Light => "MacTahoeLight",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: u8,
    pub security: String,
    pub in_use: bool,
}

#[derive(Debug, Clone)]
pub struct SavedConnection {
    pub name: String,
    pub conn_type: String,
    pub device: String,
}

#[derive(Debug, Clone, Default)]
pub struct NetworkStatus {
    pub wifi_enabled: bool,
    pub active_ssid: Option<String>,
    pub ip_address: Option<String>,
    pub networks: Vec<WifiNetwork>,
    pub saved: Vec<SavedConnection>,
}

#[derive(Debug, Clone)]
pub struct BluetoothDevice {
    pub mac: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothState {
    pub powered: bool,
    pub scanning: bool,
    pub devices: Vec<BluetoothDevice>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DisplayMode {
    pub id: String,
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: f32,
    pub current: bool,
}

impl fmt::Display for DisplayMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({:.0} Hz)", self.label, self.refresh_hz)
    }
}

#[derive(Debug, Clone)]
pub struct DisplayOutput {
    pub name: String,
    pub enabled: bool,
    pub scale: f32,
    pub modes: Vec<DisplayMode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

impl fmt::Display for AudioDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_default {
            write!(f, "{} (Aktiv)", self.name)
        } else {
            write!(f, "{}", self.name)
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AudioState {
    pub sink_volume: u8,
    pub sink_muted: bool,
    pub source_volume: u8,
    pub source_muted: bool,
    pub sinks: Vec<AudioDevice>,
    pub sources: Vec<AudioDevice>,
}

#[derive(Debug, Clone, Default)]
pub struct InputSettings {
    pub layouts: Vec<String>,
    pub model: String,
    pub variant: String,
    pub pointer_speed: f32,
    pub natural_scrolling: bool,
}

#[derive(Debug, Clone, Default)]
pub struct UserAccountInfo {
    pub username: String,
    pub hostname: String,
    pub avatar_path: Option<PathBuf>,
    pub avatar_handle: Option<iced_image::Handle>,
    pub autologin_enabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstalledVersions {
    #[serde(default)]
    pub os_name: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub codename: Option<String>,
    #[serde(default)]
    pub last_updated: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SystemInfo {
    pub os_name: String,
    pub version: String,
    pub codename: String,
    pub last_updated: String,
    pub kernel: String,
    pub cpu: String,
    pub ram_total: String,
    pub ram_used: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackCategory {
    BugReport,
    FeatureRequest,
    ThemeWallpaper,
}

impl FeedbackCategory {
    pub const ALL: [FeedbackCategory; 3] = [
        FeedbackCategory::BugReport,
        FeedbackCategory::FeatureRequest,
        FeedbackCategory::ThemeWallpaper,
    ];

    pub fn label_param(self) -> &'static str {
        match self {
            FeedbackCategory::BugReport => "bug",
            FeedbackCategory::FeatureRequest => "enhancement",
            FeedbackCategory::ThemeWallpaper => "design",
        }
    }
}

impl fmt::Display for FeedbackCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeedbackCategory::BugReport => write!(f, "Bug Report"),
            FeedbackCategory::FeatureRequest => write!(f, "Feature Request"),
            FeedbackCategory::ThemeWallpaper => write!(f, "Theme & Wallpaper"),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AiServiceStatus {
    pub running: bool,
    pub systemd_active: String,
    pub uptime_secs: Option<u64>,
    pub backend: Option<String>,
    pub ipc_transport: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct AiHardwareInfo {
    pub cpu: String,
    pub cores: u32,
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub recommended_threads: u32,
    pub assessment: String,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct AiModelInfo {
    pub name: String,
    pub status: String,
    pub installed_version: Option<String>,
    pub available_version: Option<String>,
    pub integrity_ok: Option<bool>,
    pub integrity_issue: Option<String>,
    pub expected_bytes: Option<u64>,
    pub downloaded_bytes: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct AiDownloadProgress {
    pub status: String,
    pub percent: f32,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_mb_s: f32,
    pub eta_secs: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct AiRuntimeInfo {
    pub state: String,
    pub loaded_model: Option<String>,
    pub active_requests: u64,
    pub total_requests: u64,
    pub seconds_until_idle_unload: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiBackendKind {
    LlamaCpp,
    Ollama,
}

impl AiBackendKind {
    pub const ALL: [AiBackendKind; 2] = [AiBackendKind::LlamaCpp, AiBackendKind::Ollama];

    pub fn as_config_str(self) -> &'static str {
        match self {
            AiBackendKind::LlamaCpp => "llama.cpp",
            AiBackendKind::Ollama => "ollama",
        }
    }

    pub fn from_config_str(s: &str) -> Self {
        if s.eq_ignore_ascii_case("ollama") {
            AiBackendKind::Ollama
        } else {
            AiBackendKind::LlamaCpp
        }
    }
}

impl fmt::Display for AiBackendKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_config_str())
    }
}

#[derive(Debug, Clone)]
pub struct AiConfig {
    pub idle_unload_secs: String,
    pub reserve_system_ram_mb: String,
    pub backend_kind: AiBackendKind,
    pub llama_cpp_threads: String,
    pub llama_cpp_gpu_layers: String,
    pub llama_cpp_ctx_size: String,
    pub auth_token_path: String,
    pub http_fallback_url: Option<String>,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            idle_unload_secs: "300".to_string(),
            reserve_system_ram_mb: "2048".to_string(),
            backend_kind: AiBackendKind::LlamaCpp,
            llama_cpp_threads: "4".to_string(),
            llama_cpp_gpu_layers: "0".to_string(),
            llama_cpp_ctx_size: "4096".to_string(),
            auth_token_path: "/run/ducklingai/auth.token".to_string(),
            http_fallback_url: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AiOverview {
    pub status: AiServiceStatus,
    pub hardware: Option<AiHardwareInfo>,
    pub model: Option<AiModelInfo>,
    pub progress: Option<AiDownloadProgress>,
    pub runtime: Option<AiRuntimeInfo>,
    pub config: AiConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DucklingBarServiceHealth {
    #[default]
    Offline,
    Active,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DucklingBarModelState {
    #[default]
    NotInstalled,
    Installing {
        progress_percent: Option<u8>,
        detail: String,
    },
    Ready,
}

#[derive(Debug, Clone, Default)]
pub struct DucklingAiBarState {
    pub service_url: String,
    pub health: DucklingBarServiceHealth,
    pub systemd_user_active: String,
    pub resource_hint: Option<String>,
    pub model_state: DucklingBarModelState,
    pub autostart_enabled: bool,
    pub shortcut_status: String,
}
