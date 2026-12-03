use crate::app::{Message, SettingsApp};
use crate::models::Section;
use crate::theme::{self, colors};
use iced::widget::{button, column, container, row, text, vertical_space};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let brand = column![
        text("ducklingOS").size(20).color(colors::ACCENT_YELLOW),
        text("Systemeinstellungen")
            .size(12)
            .color(colors::MUTED_VIOLET_GRAY),
    ]
    .spacing(2)
    .padding([4, 8]);

    let mut nav = column![brand].spacing(8);

    for section in Section::ALL {
        let selected = app.active_section == section;
        let btn = button(
            row![
                text(section.badge()).size(15),
                text(section.label()).size(14),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([10, 12])
        .on_press(Message::SelectSection(section))
        .style(theme::nav_button(selected));

        nav = nav.push(btn);
    }

    let version_label = if app.system_info.version.is_empty() {
        "Obsidian Edition".to_string()
    } else {
        format!("{} · {}", app.system_info.version, app.system_info.codename)
    };

    nav = nav.push(vertical_space());
    nav = nav.push(
        container(text(version_label).size(11).color(colors::MUTED_VIOLET_GRAY)).padding([6, 8]),
    );

    container(nav)
        .width(Length::Fixed(245.0))
        .height(Length::Fill)
        .padding(16)
        .style(theme::sidebar_container)
        .into()
}
