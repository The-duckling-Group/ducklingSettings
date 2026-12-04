use crate::models::{
    AiBackendKind, AiConfig, AiDownloadProgress, AiHardwareInfo, AiModelInfo, AiOverview,
    AiRuntimeInfo, AiServiceStatus, AiSubSection, AudioState, BluetoothState, ColorSchemeMode,
    DisplayOutput, DucklingAiBarState, DucklingBarModelState, FeedbackCategory, InputSettings,
    NetworkStatus, Section, SystemInfo, UserAccountInfo, WallpaperEntry,
};
use crate::system::{
    ai, bluetooth, display_audio, duckling_ai, feedback, input, network, system_update, users,
    wallpapers,
};
use crate::theme;
use crate::ui;
use iced::{Element, Subscription, Task, Theme};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Banner {
    Info(String),
    Error(String),
}

pub struct SettingsApp {
    pub active_section: Section,
    pub banner: Option<Banner>,
    pub busy: bool,

    // 1. Wallpapers & Design
    pub wallpapers: Vec<WallpaperEntry>,
    pub selected_wallpaper: Option<PathBuf>,
    pub color_scheme: ColorSchemeMode,

    // 2. Network
    pub network: NetworkStatus,
    pub wifi_modal_ssid: Option<String>,
    pub wifi_modal_password: String,

    // 3. Bluetooth
    pub bluetooth: BluetoothState,

    // 4. Display & Audio
    pub displays: Vec<DisplayOutput>,
    pub audio: AudioState,

    // 5. Input
    pub input: InputSettings,
    pub new_layout_input: String,

    // 6. Users
    pub user: UserAccountInfo,
    pub hostname_input: String,
    pub avatar_input: String,
    pub password_input: String,
    pub password_confirm: String,

    // 7. AI
    pub ai_sub_section: AiSubSection,
    pub ai_status: AiServiceStatus,
    pub ai_hardware: Option<AiHardwareInfo>,
    pub ai_model: Option<AiModelInfo>,
    pub ai_progress: Option<AiDownloadProgress>,
    pub ai_runtime: Option<AiRuntimeInfo>,
    pub ai_config: AiConfig,
    pub ai_confirm_remove: bool,

    // 8. ducklingAI Bar
    pub duckling_ai_bar: DucklingAiBarState,

    // 9. System & Updates
    pub system_info: SystemInfo,
    pub updating: bool,

    // 8. Feedback
    pub feedback_category: FeedbackCategory,
    pub feedback_title: String,
    pub feedback_description: String,
    pub feedback_include_logs: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    SelectSection(Section),
    DismissBanner,

    // Wallpapers & Design
    RefreshWallpapers,
    WallpapersLoaded(Result<Vec<WallpaperEntry>, String>),
    ApplyWallpaper(PathBuf),
    WallpaperApplied(Result<String, String>),
    ColorSchemeDetected(ColorSchemeMode),
    ToggleColorScheme(bool),
    ColorSchemeApplied(Result<ColorSchemeMode, String>),
    SyncWallpapers,
    WallpapersSynced(Result<String, String>),

    // Network
    RefreshNetwork,
    NetworkLoaded(Result<NetworkStatus, String>),
    ToggleWifi(bool),
    RescanWifi,
    OpenWifiPasswordModal(String),
    CloseWifiPasswordModal,
    WifiPasswordChanged(String),
    ConnectWifi(String, Option<String>),
    DisconnectWifi(String),
    DeleteSavedConnection(String),
    NetworkActionDone(Result<String, String>),

    // Bluetooth
    RefreshBluetooth,
    BluetoothLoaded(Result<BluetoothState, String>),
    ToggleBluetoothPower(bool),
    ScanBluetooth,
    PairConnectBluetooth(String),
    DisconnectBluetooth(String),
    RemoveBluetooth(String),
    BluetoothActionDone(Result<String, String>),

    // Display & Audio
    RefreshDisplayAudio,
    DisplaysLoaded(Result<Vec<DisplayOutput>, String>),
    SelectDisplayMode(String, String),
    ChangeDisplayScale(String, f32),
    DisplayActionDone(Result<String, String>),
    AudioLoaded(Result<AudioState, String>),
    ChangeSinkVolume(u8),
    ToggleSinkMute,
    ChangeSourceVolume(u8),
    ToggleSourceMute,
    SelectDefaultAudio(String),
    AudioActionDone(Result<(), String>),

    // Input
    RefreshInput,
    InputLoaded(Result<InputSettings, String>),
    NewLayoutInputChanged(String),
    AddKeyboardLayout,
    RemoveKeyboardLayout(usize),
    KeyboardModelChanged(String),
    KeyboardVariantChanged(String),
    ApplyKeyboardSettings,
    PointerSpeedChanged(f32),
    ToggleNaturalScrolling(bool),
    ApplyPointerSettings,
    InputActionDone(Result<String, String>),

    // Users
    RefreshUser,
    UserLoaded(Result<UserAccountInfo, String>),
    HostnameInputChanged(String),
    SaveHostname,
    AvatarInputChanged(String),
    SaveAvatar,
    PasswordInputChanged(String),
    PasswordConfirmChanged(String),
    ChangePassword,
    ToggleAutologin(bool),
    UserActionDone(Result<String, String>),

    // AI
    AiSubSectionSelected(AiSubSection),
    RefreshAi,
    AiOverviewLoaded(Box<AiOverview>),
    AiPollProgress,
    AiProgressPolled(Result<(AiModelInfo, Option<AiDownloadProgress>), String>),
    AiStartService,
    AiStopService,
    AiRestartService,
    AiInstallModel,
    AiCancelInstall,
    AiPromptRemoveModel,
    AiCancelRemovePrompt,
    AiConfirmRemoveModel,
    AiLoadModel,
    AiUnloadModel,
    AiConfigBackendChanged(AiBackendKind),
    AiConfigIdleUnloadChanged(String),
    AiConfigReserveRamChanged(String),
    AiConfigThreadsChanged(String),
    AiConfigGpuLayersChanged(String),
    AiConfigCtxSizeChanged(String),
    AiSaveAndReloadConfig,
    AiActionDone(Result<String, String>),

    // ducklingAI Bar
    RefreshDucklingBar,
    DucklingBarStateLoaded(DucklingAiBarState),
    DucklingBarStartService,
    DucklingBarStopService,
    DucklingBarRestartService,
    DucklingBarInstallModel,
    DucklingBarUnloadModel,
    DucklingBarRemoveModel,
    DucklingBarToggleAutostart(bool),
    DucklingBarRepairShortcut,
    DucklingBarOpen,
    DucklingBarActionDone(Result<String, String>),

    // System & Updates
    RefreshSystemInfo,
    SystemInfoLoaded(Result<SystemInfo, String>),
    StartSystemUpdate,
    SystemUpdateFinished(Result<String, String>),

    // Feedback
    FeedbackCategorySelected(FeedbackCategory),
    FeedbackTitleChanged(String),
    FeedbackDescriptionChanged(String),
    FeedbackIncludeLogsToggled(bool),
    OpenGithubIssue,
    CopyDiagnosticsBundle,
    FeedbackActionDone(Result<String, String>),
}

impl SettingsApp {
    pub fn new() -> (Self, Task<Message>) {
        let app = Self {
            active_section: Section::Wallpapers,
            banner: None,
            busy: false,

            wallpapers: Vec::new(),
            selected_wallpaper: None,
            color_scheme: ColorSchemeMode::Dark,

            network: NetworkStatus::default(),
            wifi_modal_ssid: None,
            wifi_modal_password: String::new(),

            bluetooth: BluetoothState::default(),

            displays: Vec::new(),
            audio: AudioState {
                sink_volume: 50,
                source_volume: 50,
                ..Default::default()
            },

            input: InputSettings {
                layouts: vec!["de".to_string()],
                model: "pc105".to_string(),
                variant: String::new(),
                pointer_speed: 0.0,
                natural_scrolling: false,
            },
            new_layout_input: String::new(),

            user: UserAccountInfo::default(),
            hostname_input: String::new(),
            avatar_input: String::new(),
            password_input: String::new(),
            password_confirm: String::new(),

            ai_sub_section: AiSubSection::General,
            ai_status: AiServiceStatus::default(),
            ai_hardware: None,
            ai_model: None,
            ai_progress: None,
            ai_runtime: None,
            ai_config: AiConfig::default(),
            ai_confirm_remove: false,

            duckling_ai_bar: DucklingAiBarState::default(),

            system_info: SystemInfo::default(),
            updating: false,

            feedback_category: FeedbackCategory::BugReport,
            feedback_title: String::new(),
            feedback_description: String::new(),
            feedback_include_logs: true,
        };

        let init_tasks = Task::batch([
            Task::perform(wallpapers::load_wallpapers(), Message::WallpapersLoaded),
            Task::perform(wallpapers::detect_color_scheme(), Message::ColorSchemeDetected),
            Task::perform(system_update::load_system_info(), Message::SystemInfoLoaded),
        ]);

        (app, init_tasks)
    }

    pub fn theme(&self) -> Theme {
        theme::minimalist_theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let ai_downloading = self
            .ai_model
            .as_ref()
            .map(|m| matches!(m.status.as_str(), "downloading" | "verifying"))
            .unwrap_or(false);

        let bar_installing = matches!(
            self.duckling_ai_bar.model_state,
            DucklingBarModelState::Installing { .. }
        );

        if ai_downloading {
            iced::time::every(Duration::from_millis(800)).map(|_| Message::AiPollProgress)
        } else if bar_installing {
            iced::time::every(Duration::from_millis(1000)).map(|_| Message::RefreshDucklingBar)
        } else {
            Subscription::none()
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SelectSection(section) => {
                self.active_section = section;
                self.banner = None;
                self.load_section_data(section)
            }
            Message::DismissBanner => {
                self.banner = None;
                Task::none()
            }

            // 1. Wallpapers & Design
            Message::RefreshWallpapers => {
                self.busy = true;
                Task::perform(wallpapers::load_wallpapers(), Message::WallpapersLoaded)
            }
            Message::WallpapersLoaded(res) => {
                self.busy = false;
                match res {
                    Ok(list) => self.wallpapers = list,
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::ApplyWallpaper(path) => {
                self.selected_wallpaper = Some(path.clone());
                Task::perform(wallpapers::apply_wallpaper(path), Message::WallpaperApplied)
            }
            Message::WallpaperApplied(res) => {
                self.set_banner_from_result(res);
                Task::none()
            }
            Message::ColorSchemeDetected(mode) => {
                self.color_scheme = mode;
                Task::none()
            }
            Message::ToggleColorScheme(is_dark) => {
                let mode = if is_dark {
                    ColorSchemeMode::Dark
                } else {
                    ColorSchemeMode::Light
                };
                self.color_scheme = mode;
                Task::perform(wallpapers::set_color_scheme(mode), Message::ColorSchemeApplied)
            }
            Message::ColorSchemeApplied(res) => {
                match res {
                    Ok(mode) => {
                        self.color_scheme = mode;
                        self.banner = Some(Banner::Info(format!(
                            "Farbschema auf {} umgestellt",
                            mode.kde_scheme_name()
                        )));
                    }
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::SyncWallpapers => {
                self.busy = true;
                Task::perform(wallpapers::sync_wallpapers(), Message::WallpapersSynced)
            }
            Message::WallpapersSynced(res) => {
                self.busy = false;
                match res {
                    Ok(_) => {
                        self.banner = Some(Banner::Info(
                            "Wallpaper-Synchronisation abgeschlossen".to_string(),
                        ));
                        return Task::perform(
                            wallpapers::load_wallpapers(),
                            Message::WallpapersLoaded,
                        );
                    }
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }

            // 2. Network
            Message::RefreshNetwork => {
                self.busy = true;
                Task::perform(network::load_network_status(), Message::NetworkLoaded)
            }
            Message::NetworkLoaded(res) => {
                self.busy = false;
                match res {
                    Ok(status) => self.network = status,
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::ToggleWifi(enable) => {
                self.busy = true;
                Task::perform(network::toggle_wifi(enable), Message::NetworkActionDone)
            }
            Message::RescanWifi => {
                self.busy = true;
                Task::perform(network::rescan_wifi(), Message::NetworkActionDone)
            }
            Message::OpenWifiPasswordModal(ssid) => {
                self.wifi_modal_ssid = Some(ssid);
                self.wifi_modal_password.clear();
                Task::none()
            }
            Message::CloseWifiPasswordModal => {
                self.wifi_modal_ssid = None;
                self.wifi_modal_password.clear();
                Task::none()
            }
            Message::WifiPasswordChanged(pw) => {
                self.wifi_modal_password = pw;
                Task::none()
            }
            Message::ConnectWifi(ssid, password) => {
                self.wifi_modal_ssid = None;
                self.wifi_modal_password.clear();
                self.busy = true;
                Task::perform(
                    network::connect_wifi(ssid, password),
                    Message::NetworkActionDone,
                )
            }
            Message::DisconnectWifi(ssid) => {
                self.busy = true;
                Task::perform(network::disconnect_wifi(ssid), Message::NetworkActionDone)
            }
            Message::DeleteSavedConnection(name) => {
                self.busy = true;
                Task::perform(
                    network::delete_saved_connection(name),
                    Message::NetworkActionDone,
                )
            }
            Message::NetworkActionDone(res) => {
                self.busy = false;
                self.set_banner_from_result(res);
                Task::perform(network::load_network_status(), Message::NetworkLoaded)
            }

            // 3. Bluetooth
            Message::RefreshBluetooth => {
                self.busy = true;
                Task::perform(bluetooth::load_bluetooth_state(), Message::BluetoothLoaded)
            }
            Message::BluetoothLoaded(res) => {
                self.busy = false;
                match res {
                    Ok(state) => self.bluetooth = state,
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::ToggleBluetoothPower(enable) => {
                self.busy = true;
                Task::perform(bluetooth::set_power(enable), Message::BluetoothActionDone)
            }
            Message::ScanBluetooth => {
                self.busy = true;
                Task::perform(bluetooth::scan_devices(), Message::BluetoothActionDone)
            }
            Message::PairConnectBluetooth(mac) => {
                self.busy = true;
                Task::perform(
                    bluetooth::pair_and_connect(mac),
                    Message::BluetoothActionDone,
                )
            }
            Message::DisconnectBluetooth(mac) => {
                self.busy = true;
                Task::perform(
                    bluetooth::disconnect_device(mac),
                    Message::BluetoothActionDone,
                )
            }
            Message::RemoveBluetooth(mac) => {
                self.busy = true;
                Task::perform(bluetooth::remove_device(mac), Message::BluetoothActionDone)
            }
            Message::BluetoothActionDone(res) => {
                self.busy = false;
                self.set_banner_from_result(res);
                Task::perform(bluetooth::load_bluetooth_state(), Message::BluetoothLoaded)
            }

            // 4. Display & Audio
            Message::RefreshDisplayAudio => self.load_section_data(Section::DisplayAudio),
            Message::DisplaysLoaded(res) => {
                match res {
                    Ok(displays) => self.displays = displays,
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::SelectDisplayMode(output_name, mode_id) => Task::perform(
                display_audio::set_display_mode(output_name, mode_id),
                Message::DisplayActionDone,
            ),
            Message::ChangeDisplayScale(output_name, scale) => Task::perform(
                display_audio::set_display_scale(output_name, scale),
                Message::DisplayActionDone,
            ),
            Message::DisplayActionDone(res) => {
                self.set_banner_from_result(res);
                Task::perform(display_audio::load_displays(), Message::DisplaysLoaded)
            }
            Message::AudioLoaded(res) => {
                match res {
                    Ok(audio) => self.audio = audio,
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::ChangeSinkVolume(vol) => {
                self.audio.sink_volume = vol;
                Task::perform(
                    display_audio::set_volume("@DEFAULT_AUDIO_SINK@", vol),
                    Message::AudioActionDone,
                )
            }
            Message::ToggleSinkMute => {
                self.audio.sink_muted = !self.audio.sink_muted;
                Task::perform(
                    display_audio::toggle_mute("@DEFAULT_AUDIO_SINK@"),
                    Message::AudioActionDone,
                )
            }
            Message::ChangeSourceVolume(vol) => {
                self.audio.source_volume = vol;
                Task::perform(
                    display_audio::set_volume("@DEFAULT_AUDIO_SOURCE@", vol),
                    Message::AudioActionDone,
                )
            }
            Message::ToggleSourceMute => {
                self.audio.source_muted = !self.audio.source_muted;
                Task::perform(
                    display_audio::toggle_mute("@DEFAULT_AUDIO_SOURCE@"),
                    Message::AudioActionDone,
                )
            }
            Message::SelectDefaultAudio(id) => Task::perform(
                display_audio::set_default_audio_device(id),
                Message::DisplayActionDone,
            ),
            Message::AudioActionDone(res) => {
                if let Err(e) = res {
                    self.banner = Some(Banner::Error(e));
                }
                Task::none()
            }

            // 5. Input
            Message::RefreshInput => {
                Task::perform(input::load_input_settings(), Message::InputLoaded)
            }
            Message::InputLoaded(res) => {
                match res {
                    Ok(s) => self.input = s,
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::NewLayoutInputChanged(val) => {
                self.new_layout_input = val;
                Task::none()
            }
            Message::AddKeyboardLayout => {
                let code = self.new_layout_input.trim().to_lowercase();
                if !code.is_empty() && !self.input.layouts.contains(&code) {
                    self.input.layouts.push(code);
                    self.new_layout_input.clear();
                }
                Task::none()
            }
            Message::RemoveKeyboardLayout(idx) => {
                if self.input.layouts.len() > 1 && idx < self.input.layouts.len() {
                    self.input.layouts.remove(idx);
                }
                Task::none()
            }
            Message::KeyboardModelChanged(m) => {
                self.input.model = m;
                Task::none()
            }
            Message::KeyboardVariantChanged(v) => {
                self.input.variant = v;
                Task::none()
            }
            Message::ApplyKeyboardSettings => Task::perform(
                input::apply_keyboard_settings(self.input.clone()),
                Message::InputActionDone,
            ),
            Message::PointerSpeedChanged(speed) => {
                self.input.pointer_speed = speed;
                Task::none()
            }
            Message::ToggleNaturalScrolling(nat) => {
                self.input.natural_scrolling = nat;
                Task::none()
            }
            Message::ApplyPointerSettings => Task::perform(
                input::apply_pointer_settings(
                    self.input.pointer_speed,
                    self.input.natural_scrolling,
                ),
                Message::InputActionDone,
            ),
            Message::InputActionDone(res) => {
                self.set_banner_from_result(res);
                Task::none()
            }

            // 6. Users
            Message::RefreshUser => Task::perform(users::load_user_info(), Message::UserLoaded),
            Message::UserLoaded(res) => {
                match res {
                    Ok(info) => {
                        self.hostname_input = info.hostname.clone();
                        self.avatar_input = info
                            .avatar_path
                            .as_ref()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default();
                        self.user = info;
                    }
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::HostnameInputChanged(v) => {
                self.hostname_input = v;
                Task::none()
            }
            Message::SaveHostname => Task::perform(
                users::set_hostname(self.hostname_input.clone()),
                Message::UserActionDone,
            ),
            Message::AvatarInputChanged(v) => {
                self.avatar_input = v;
                Task::none()
            }
            Message::SaveAvatar => Task::perform(
                users::set_avatar(self.avatar_input.clone()),
                Message::UserActionDone,
            ),
            Message::PasswordInputChanged(v) => {
                self.password_input = v;
                Task::none()
            }
            Message::PasswordConfirmChanged(v) => {
                self.password_confirm = v;
                Task::none()
            }
            Message::ChangePassword => {
                if self.password_input != self.password_confirm {
                    self.banner = Some(Banner::Error(
                        "Passwörter stimmen nicht überein".to_string(),
                    ));
                    return Task::none();
                }
                let pw = std::mem::take(&mut self.password_input);
                self.password_confirm.clear();
                Task::perform(
                    users::change_password(self.user.username.clone(), pw),
                    Message::UserActionDone,
                )
            }
            Message::ToggleAutologin(enable) => {
                self.user.autologin_enabled = enable;
                Task::perform(
                    users::set_autologin(self.user.username.clone(), enable),
                    Message::UserActionDone,
                )
            }
            Message::UserActionDone(res) => {
                self.set_banner_from_result(res);
                Task::perform(users::load_user_info(), Message::UserLoaded)
            }

            // 7. AI
            Message::AiSubSectionSelected(sub) => {
                self.ai_sub_section = sub;
                if sub == AiSubSection::DucklingAiBar {
                    Task::perform(duckling_ai::load_state(), Message::DucklingBarStateLoaded)
                } else {
                    Task::none()
                }
            }
            Message::RefreshAi => {
                self.busy = true;
                Task::perform(
                    async { Box::new(ai::load_overview().await) },
                    Message::AiOverviewLoaded,
                )
            }
            Message::AiOverviewLoaded(overview) => {
                self.busy = false;
                self.ai_status = overview.status;
                self.ai_hardware = overview.hardware;
                self.ai_model = overview.model;
                self.ai_progress = overview.progress;
                self.ai_runtime = overview.runtime;
                self.ai_config = overview.config;
                self.ai_confirm_remove = false;
                Task::none()
            }
            Message::AiPollProgress => {
                Task::perform(ai::poll_progress(self.ai_config.clone()), Message::AiProgressPolled)
            }
            Message::AiProgressPolled(res) => {
                if let Ok((model, progress)) = res {
                    let finished = !matches!(model.status.as_str(), "downloading" | "verifying");
                    self.ai_model = Some(model);
                    self.ai_progress = progress;
                    if finished {
                        return Task::perform(
                            async { Box::new(ai::load_overview().await) },
                            Message::AiOverviewLoaded,
                        );
                    }
                }
                Task::none()
            }
            Message::AiStartService => {
                self.busy = true;
                Task::perform(ai::control_service("start"), Message::AiActionDone)
            }
            Message::AiStopService => {
                self.busy = true;
                Task::perform(ai::control_service("stop"), Message::AiActionDone)
            }
            Message::AiRestartService => {
                self.busy = true;
                Task::perform(ai::control_service("restart"), Message::AiActionDone)
            }
            Message::AiInstallModel => {
                self.busy = true;
                Task::perform(ai::install_model(self.ai_config.clone()), Message::AiActionDone)
            }
            Message::AiCancelInstall => {
                self.busy = true;
                Task::perform(ai::cancel_install(self.ai_config.clone()), Message::AiActionDone)
            }
            Message::AiPromptRemoveModel => {
                self.ai_confirm_remove = true;
                Task::none()
            }
            Message::AiCancelRemovePrompt => {
                self.ai_confirm_remove = false;
                Task::none()
            }
            Message::AiConfirmRemoveModel => {
                self.ai_confirm_remove = false;
                self.busy = true;
                Task::perform(ai::remove_model(self.ai_config.clone()), Message::AiActionDone)
            }
            Message::AiLoadModel => {
                self.busy = true;
                Task::perform(ai::load_model(self.ai_config.clone()), Message::AiActionDone)
            }
            Message::AiUnloadModel => {
                self.busy = true;
                Task::perform(ai::unload_model(self.ai_config.clone()), Message::AiActionDone)
            }
            Message::AiConfigBackendChanged(kind) => {
                self.ai_config.backend_kind = kind;
                Task::none()
            }
            Message::AiConfigIdleUnloadChanged(v) => {
                self.ai_config.idle_unload_secs = v;
                Task::none()
            }
            Message::AiConfigReserveRamChanged(v) => {
                self.ai_config.reserve_system_ram_mb = v;
                Task::none()
            }
            Message::AiConfigThreadsChanged(v) => {
                self.ai_config.llama_cpp_threads = v;
                Task::none()
            }
            Message::AiConfigGpuLayersChanged(v) => {
                self.ai_config.llama_cpp_gpu_layers = v;
                Task::none()
            }
            Message::AiConfigCtxSizeChanged(v) => {
                self.ai_config.llama_cpp_ctx_size = v;
                Task::none()
            }
            Message::AiSaveAndReloadConfig => {
                self.busy = true;
                Task::perform(
                    ai::save_and_reload_config(self.ai_config.clone()),
                    Message::AiActionDone,
                )
            }
            Message::AiActionDone(res) => {
                self.busy = false;
                self.set_banner_from_result(res);
                Task::perform(
                    async { Box::new(ai::load_overview().await) },
                    Message::AiOverviewLoaded,
                )
            }

            // 8. ducklingAI Bar
            Message::RefreshDucklingBar => {
                Task::perform(duckling_ai::load_state(), Message::DucklingBarStateLoaded)
            }
            Message::DucklingBarStateLoaded(state) => {
                self.busy = false;
                self.duckling_ai_bar = state;
                Task::none()
            }
            Message::DucklingBarStartService => {
                self.busy = true;
                Task::perform(
                    duckling_ai::control_user_service("start"),
                    Message::DucklingBarActionDone,
                )
            }
            Message::DucklingBarStopService => {
                self.busy = true;
                Task::perform(
                    duckling_ai::control_user_service("stop"),
                    Message::DucklingBarActionDone,
                )
            }
            Message::DucklingBarRestartService => {
                self.busy = true;
                Task::perform(
                    duckling_ai::control_user_service("restart"),
                    Message::DucklingBarActionDone,
                )
            }
            Message::DucklingBarInstallModel => {
                self.busy = true;
                Task::perform(
                    duckling_ai::install_max1_small(),
                    Message::DucklingBarActionDone,
                )
            }
            Message::DucklingBarUnloadModel => {
                self.busy = true;
                Task::perform(
                    duckling_ai::unload_or_remove_max1_small(false),
                    Message::DucklingBarActionDone,
                )
            }
            Message::DucklingBarRemoveModel => {
                self.busy = true;
                Task::perform(
                    duckling_ai::unload_or_remove_max1_small(true),
                    Message::DucklingBarActionDone,
                )
            }
            Message::DucklingBarToggleAutostart(enable) => {
                self.duckling_ai_bar.autostart_enabled = enable;
                Task::perform(
                    duckling_ai::set_autostart(enable),
                    Message::DucklingBarActionDone,
                )
            }
            Message::DucklingBarRepairShortcut => {
                self.busy = true;
                Task::perform(
                    duckling_ai::repair_alt_space_shortcut(),
                    Message::DucklingBarActionDone,
                )
            }
            Message::DucklingBarOpen => Task::perform(
                duckling_ai::open_duckling_ai_bar(),
                Message::DucklingBarActionDone,
            ),
            Message::DucklingBarActionDone(res) => {
                self.busy = false;
                self.set_banner_from_result(res);
                Task::perform(duckling_ai::load_state(), Message::DucklingBarStateLoaded)
            }

            // 9. System & Updates
            Message::RefreshSystemInfo => {
                Task::perform(system_update::load_system_info(), Message::SystemInfoLoaded)
            }
            Message::SystemInfoLoaded(res) => {
                match res {
                    Ok(info) => self.system_info = info,
                    Err(e) => self.banner = Some(Banner::Error(e)),
                }
                Task::none()
            }
            Message::StartSystemUpdate => {
                self.updating = true;
                Task::perform(
                    system_update::run_system_update(),
                    Message::SystemUpdateFinished,
                )
            }
            Message::SystemUpdateFinished(res) => {
                self.updating = false;
                match res {
                    Ok(_) => {
                        self.banner = Some(Banner::Info("Update abgeschlossen".to_string()));
                    }
                    Err(e) => {
                        self.banner = Some(Banner::Error(e));
                    }
                }
                Task::perform(
                    system_update::load_system_info(),
                    Message::SystemInfoLoaded,
                )
            }

            // 8. Feedback
            Message::FeedbackCategorySelected(cat) => {
                self.feedback_category = cat;
                Task::none()
            }
            Message::FeedbackTitleChanged(v) => {
                self.feedback_title = v;
                Task::none()
            }
            Message::FeedbackDescriptionChanged(v) => {
                self.feedback_description = v;
                Task::none()
            }
            Message::FeedbackIncludeLogsToggled(v) => {
                self.feedback_include_logs = v;
                Task::none()
            }
            Message::OpenGithubIssue => {
                let url = feedback::build_github_issue_url(
                    &self.system_info,
                    self.feedback_category,
                    &self.feedback_title,
                    &self.feedback_description,
                    self.feedback_include_logs,
                );
                Task::perform(
                    feedback::open_github_issue(url),
                    Message::FeedbackActionDone,
                )
            }
            Message::CopyDiagnosticsBundle => {
                let bundle = feedback::build_diagnostics_bundle(
                    &self.system_info,
                    self.feedback_category,
                    &self.feedback_title,
                    &self.feedback_description,
                    self.feedback_include_logs,
                );
                self.banner = Some(Banner::Info(
                    "Diagnose-Bundle in die Zwischenablage kopiert".to_string(),
                ));
                iced::clipboard::write(bundle)
            }
            Message::FeedbackActionDone(res) => {
                self.set_banner_from_result(res);
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }

    fn set_banner_from_result(&mut self, res: Result<String, String>) {
        match res {
            Ok(msg) => self.banner = Some(Banner::Info(msg)),
            Err(err) => self.banner = Some(Banner::Error(err)),
        }
    }

    fn load_section_data(&self, section: Section) -> Task<Message> {
        match section {
            Section::Wallpapers => Task::batch([
                Task::perform(wallpapers::load_wallpapers(), Message::WallpapersLoaded),
                Task::perform(wallpapers::detect_color_scheme(), Message::ColorSchemeDetected),
            ]),
            Section::Network => {
                Task::perform(network::load_network_status(), Message::NetworkLoaded)
            }
            Section::Bluetooth => {
                Task::perform(bluetooth::load_bluetooth_state(), Message::BluetoothLoaded)
            }
            Section::DisplayAudio => Task::batch([
                Task::perform(display_audio::load_displays(), Message::DisplaysLoaded),
                Task::perform(display_audio::load_audio_state(), Message::AudioLoaded),
            ]),
            Section::Input => Task::perform(input::load_input_settings(), Message::InputLoaded),
            Section::Users => Task::perform(users::load_user_info(), Message::UserLoaded),
            Section::Ai => Task::batch([
                Task::perform(
                    async { Box::new(ai::load_overview().await) },
                    Message::AiOverviewLoaded,
                ),
                Task::perform(duckling_ai::load_state(), Message::DucklingBarStateLoaded),
            ]),
            Section::SystemUpdate => {
                Task::perform(system_update::load_system_info(), Message::SystemInfoLoaded)
            }
            Section::Feedback => {
                Task::perform(system_update::load_system_info(), Message::SystemInfoLoaded)
            }
        }
    }
}
