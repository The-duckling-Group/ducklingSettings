mod app;
mod models;
mod system;
mod theme;
mod ui;

use app::SettingsApp;

pub fn main() -> iced::Result {
    iced::application("ducklingOS Settings", SettingsApp::update, SettingsApp::view)
        .theme(SettingsApp::theme)
        .subscription(SettingsApp::subscription)
        .window_size((1120.0, 740.0))
        .run_with(SettingsApp::new)
}
