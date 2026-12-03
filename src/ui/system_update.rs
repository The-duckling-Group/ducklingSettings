use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{card, key_value_row, section_header};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = row![
        section_header(
            "System & Updates",
            "ducklingOS Versionsstatus, Hardware-Übersicht & System-Updater"
        ),
        horizontal_space(),
        button(text("Aktualisieren"))
            .padding([8, 14])
            .on_press(Message::RefreshSystemInfo)
            .style(theme::secondary_button),
        button(text(if app.updating {
            "Update läuft..."
        } else {
            "ducklingos update starten"
        }))
        .padding([10, 16])
        .on_press_maybe((!app.updating).then_some(Message::StartSystemUpdate))
        .style(theme::primary_button),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let os_card = card(
        column![
            text("Betriebssystem")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            key_value_row("OS-Name", app.system_info.os_name.clone()),
            key_value_row("Version", app.system_info.version.clone()),
            key_value_row("Codename", app.system_info.codename.clone()),
            key_value_row("Letztes Update", app.system_info.last_updated.clone()),
        ]
        .spacing(10),
    );

    let hw_card = card(
        column![
            text("Hardware & Kernel")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            key_value_row("Kernel", app.system_info.kernel.clone()),
            key_value_row("Prozessor", app.system_info.cpu.clone()),
            key_value_row(
                "Arbeitsspeicher",
                format!(
                    "{} belegt / {} gesamt",
                    app.system_info.ram_used, app.system_info.ram_total
                )
            ),
        ]
        .spacing(10),
    );

    let log_text = if app.update_log.is_empty() {
        "Noch kein Update-Protokoll in dieser Sitzung.".to_string()
    } else {
        app.update_log.clone()
    };

    let log_card = card(
        column![
            text("Update-Protokoll (ducklingos update)")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            container(scrollable(text(log_text).size(12).color(colors::TEXT_PLATINUM)).height(Length::Fixed(180.0)))
                .padding(12)
                .width(Length::Fill)
                .style(theme::elevated_container),
        ]
        .spacing(10),
    );

    column![header, os_card, hw_card, log_card]
        .spacing(18)
        .into()
}
