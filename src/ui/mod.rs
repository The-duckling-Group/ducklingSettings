pub mod ai;
pub mod bluetooth;
pub mod display_audio;
pub mod duckling_ai;
pub mod feedback;
pub mod icons;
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
        Section::Ai => ai::view(app),
        Section::DucklingAiBar => duckling_ai::view(app),
        Section::SystemUpdate => system_update::view(app),
        Section::Feedback => feedback::view(app),
    };

    let mut main_col = column![].spacing(18).padding([28, 36]).width(Length::Fill);

    if let Some(banner) = &app.banner {
        main_col = main_col.push(status_banner(banner));
    }

    main_col = main_col.push(content);

    let vertical_divider = container(horizontal_space())
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(theme::hairline_divider);

    let base = row![
        sidebar::view(app),
        vertical_divider,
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

pub fn hairline<'a>() -> Element<'a, Message> {
    container(horizontal_space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(theme::hairline_divider)
        .into()
}

pub fn section_header<'a>(
    title: &'a str,
    action: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let mut top = row![text(title).size(20).color(colors::TEXT_PRIMARY)]
        .align_y(Alignment::Center)
        .width(Length::Fill);

    if let Some(btn) = action {
        top = top.push(horizontal_space()).push(btn);
    }

    column![top, hairline()].spacing(16).into()
}

pub fn section_label<'a>(label: &'a str) -> Element<'a, Message> {
    text(label)
        .size(12)
        .color(colors::TEXT_MUTED)
        .into()
}

pub fn setting_row<'a>(
    label: &'a str,
    subtitle: Option<&'a str>,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let left: Element<'a, Message> = if let Some(sub) = subtitle {
        column![
            text(label).size(14).color(colors::TEXT_PRIMARY),
            text(sub).size(12).color(colors::TEXT_MUTED),
        ]
        .spacing(2)
        .into()
    } else {
        text(label).size(14).color(colors::TEXT_PRIMARY).into()
    };

    row![left, horizontal_space(), control.into()]
        .padding([14, 0])
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
}

pub fn setting_row_owned<'a>(
    label: &'a str,
    subtitle: String,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let left = column![
        text(label).size(14).color(colors::TEXT_PRIMARY),
        text(subtitle).size(12).color(colors::TEXT_MUTED),
    ]
    .spacing(2);

    row![left, horizontal_space(), control.into()]
        .padding([14, 0])
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
}

pub fn setting_rows<'a>(rows: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let mut col = column![];
    let len = rows.len();
    for (idx, item) in rows.into_iter().enumerate() {
        col = col.push(item);
        if idx + 1 < len {
            col = col.push(hairline());
        }
    }
    col.into()
}

pub fn group_box<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(content)
        .padding([10, 16])
        .width(Length::Fill)
        .style(theme::group_container)
        .into()
}

pub fn key_value_row<'a>(label: &'a str, value: impl Into<String>) -> Element<'a, Message> {
    setting_row(
        label,
        None,
        text(value.into()).size(14).color(colors::TEXT_MUTED),
    )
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
                .style(theme::ghost_button),
        ]
        .align_y(Alignment::Center)
        .spacing(12),
    )
    .padding([10, 14])
    .width(Length::Fill)
    .style(style_fn)
    .into()
}
