use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{hairline, section_header, section_label, setting_row, setting_rows};
use iced::widget::{button, column, horizontal_space, row, text, toggler};
use iced::{Alignment, Element};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let actions = row![
        button(text(if app.busy { "Scanne..." } else { "Scannen" }).size(12))
            .padding([7, 14])
            .on_press_maybe((!app.busy && app.bluetooth.powered).then_some(Message::ScanBluetooth))
            .style(theme::secondary_button),
        button(text("Aktualisieren").size(12))
            .padding([7, 14])
            .on_press_maybe((!app.busy).then_some(Message::RefreshBluetooth))
            .style(theme::secondary_button),
    ]
    .spacing(8);

    let header = section_header("Bluetooth", Some(actions.into()));

    let power_subtitle = if app.bluetooth.scanning {
        "Suche nach Geräten..."
    } else if app.bluetooth.powered {
        "Aktiviert und sichtbar"
    } else {
        "Deaktiviert"
    };

    let power_row = setting_rows(vec![setting_row(
        "Bluetooth",
        Some(power_subtitle),
        toggler(app.bluetooth.powered)
            .on_toggle(Message::ToggleBluetoothPower)
            .style(theme::minimal_toggler),
    )]);

    let mut device_rows = Vec::new();
    for dev in &app.bluetooth.devices {
        let status_text = if dev.connected {
            "Verbunden"
        } else if dev.paired {
            "Gekoppelt"
        } else {
            "Verfügbar"
        };

        let primary_btn = if dev.connected {
            button(text("Trennen").size(12))
                .padding([6, 12])
                .on_press(Message::DisconnectBluetooth(dev.mac.clone()))
                .style(theme::secondary_button)
        } else {
            button(text(if dev.paired { "Verbinden" } else { "Koppeln" }).size(12))
                .padding([6, 12])
                .on_press(Message::PairConnectBluetooth(dev.mac.clone()))
                .style(theme::secondary_button)
        };

        let mut btns = row![primary_btn].spacing(8);
        if dev.paired {
            btns = btns.push(
                button(text("Entfernen").size(12))
                    .padding([6, 10])
                    .on_press(Message::RemoveBluetooth(dev.mac.clone()))
                    .style(theme::ghost_button),
            );
        }

        device_rows.push(
            row![
                column![
                    text(&dev.name).size(14).color(colors::TEXT_PRIMARY),
                    text(format!("{} · {}", dev.mac, status_text))
                        .size(12)
                        .color(colors::TEXT_MUTED),
                ]
                .spacing(2),
                horizontal_space(),
                btns,
            ]
            .padding([12, 0])
            .align_y(Alignment::Center)
            .into(),
        );
    }

    let devices_section: Element<'_, Message> = if device_rows.is_empty() {
        text("Keine Bluetooth-Geräte gefunden.")
            .size(13)
            .color(colors::TEXT_MUTED)
            .into()
    } else {
        setting_rows(device_rows)
    };

    column![
        header,
        power_row,
        hairline(),
        section_label("Geräte"),
        devices_section
    ]
    .spacing(12)
    .into()
}
