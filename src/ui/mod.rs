pub mod bluetooth;
pub mod display_audio;
pub mod feedback;
pub mod input;
pub mod network;
pub mod sidebar;
pub mod system_update;
pub mod users;
pub mod wallpapers;

use crate::app::{Banner, Message, SettingsApp};
use crate::models::Section;
use crate::theme::{self, colors};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, stack, text};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let content = match app.active_section {
        Section::Wallpapers => wallpapers::view(app),
        Section::Network => network::view(app),
        Section::Bluetooth => bluetooth::view(app),
        Section::DisplayAudio => display_audio::view(app),
        Section::Input => input::view(app),
        Section::Users => users::view(app),
        Section::SystemUpdate => system_update::view(app),
        Section::Feedback => feedback::view(app),
    };

    let mut main_col = column![].spacing(16).padding(24).width(Length::Fill);

    if let Some(banner) = &app.banner {
        main_col = main_col.push(status_banner(banner));
    }

    main_col = main_col.push(content);

    let base = row![
        sidebar::view(app),
        container(scrollable(main_col).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    if let Some(ssid) = &app.wifi_modal_ssid {
        stack![base, network::password_modal(app, ssid)].into()
    } else {
        base.into()
    }
}

pub fn section_header<'a>(title: &'a str, subtitle: &'a str) -> Element<'a, Message> {
    column![
        text(title).size(24).color(colors::HEADER_LAVENDER),
        text(subtitle).size(13).color(colors::MUTED_VIOLET_GRAY),
    ]
    .spacing(4)
    .into()
}

pub fn card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding(18)
        .width(Length::Fill)
        .style(theme::card_container)
        .into()
}

pub fn key_value_row<'a>(label: &'a str, value: impl Into<String>) -> Element<'a, Message> {
    row![
        text(label).size(14).color(colors::MUTED_VIOLET_GRAY),
        horizontal_space(),
        text(value.into()).size(14).color(colors::TEXT_PLATINUM),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn status_banner(banner: &Banner) -> Element<'_, Message> {
    let (msg, is_err) = match banner {
        Banner::Info(m) => (m.as_str(), false),
        Banner::Error(m) => (m.as_str(), true),
    };

    let style_fn = if is_err {
        theme::banner_error
    } else {
        theme::banner_success
    };

    container(
        row![
            text(msg)
                .size(13)
                .color(if is_err { colors::DANGER } else { colors::SUCCESS }),
            horizontal_space(),
            button(text("✕").size(12))
                .on_press(Message::DismissBanner)
                .padding([4, 8])
                .style(theme::secondary_button),
        ]
        .align_y(Alignment::Center)
        .spacing(12),
    )
    .padding([10, 14])
    .width(Length::Fill)
    .style(style_fn)
    .into()
}
