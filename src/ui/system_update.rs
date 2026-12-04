use crate::app::{Message, SettingsApp};
use crate::theme;
use crate::ui::{hairline, key_value_row, section_header, section_label, setting_rows};
use iced::widget::{button, column, row, text};
use iced::Element;

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let actions = row![
        button(text("Aktualisieren").size(12))
            .padding([7, 14])
            .on_press(Message::RefreshSystemInfo)
            .style(theme::secondary_button),
        button(
            text(if app.updating {
                "Update läuft..."
            } else {
                "Update"
            })
            .size(12),
        )
        .padding([7, 16])
        .on_press_maybe((!app.updating).then_some(Message::StartSystemUpdate))
        .style(theme::primary_button),
    ]
    .spacing(8);

    let header = section_header("System & Updates", Some(actions.into()));

    let os_rows = setting_rows(vec![
        key_value_row("Betriebssystem", app.system_info.os_name.clone()),
        key_value_row("Version", app.system_info.version.clone()),
        key_value_row("Codename", app.system_info.codename.clone()),
        key_value_row("Letztes Update", app.system_info.last_updated.clone()),
    ]);

    let hw_rows = setting_rows(vec![
        key_value_row("Kernel", app.system_info.kernel.clone()),
        key_value_row("Prozessor", app.system_info.cpu.clone()),
        key_value_row(
            "Arbeitsspeicher",
            format!(
                "{} / {}",
                app.system_info.ram_used, app.system_info.ram_total
            ),
        ),
    ]);

    column![
        header,
        os_rows,
        hairline(),
        section_label("Hardware"),
        hw_rows,
    ]
    .spacing(12)
    .into()
}
