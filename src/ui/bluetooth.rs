use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{card, section_header};
use iced::widget::{button, column, container, horizontal_space, row, text, toggler};
use iced::{Alignment, Element};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = row![
        section_header(
            "Bluetooth",
            "Adapter steuern, nach Geräten suchen und Verbindungen verwalten (bluetoothctl)"
        ),
        horizontal_space(),
        button(text(if app.busy { "Scanne..." } else { "Geräte scannen" }))
            .padding([8, 14])
            .on_press_maybe((!app.busy && app.bluetooth.powered).then_some(Message::ScanBluetooth))
            .style(theme::secondary_button),
        button(text("Aktualisieren"))
            .padding([8, 14])
            .on_press_maybe((!app.busy).then_some(Message::RefreshBluetooth))
            .style(theme::primary_button),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let power_card = card(
        row![
            column![
                text("Bluetooth-Adapter").size(16).color(colors::TEXT_PLATINUM),
                text(if app.bluetooth.scanning {
                    "Aktiv (Scan läuft...)"
                } else if app.bluetooth.powered {
                    "Aktiviert und bereit"
                } else {
                    "Deaktiviert"
                })
                .size(13)
                .color(colors::MUTED_VIOLET_GRAY),
            ]
            .spacing(4),
            horizontal_space(),
            toggler(app.bluetooth.powered)
                .on_toggle(Message::ToggleBluetoothPower)
                .style(theme::obsidian_toggler),
        ]
        .align_y(Alignment::Center),
    );

    let mut list = column![].spacing(8);
    if app.bluetooth.devices.is_empty() {
        list = list.push(
            text("Keine Bluetooth-Geräte gefunden.")
                .size(13)
                .color(colors::MUTED_VIOLET_GRAY),
        );
    } else {
        for dev in &app.bluetooth.devices {
            let status_text = if dev.connected {
                "Verbunden"
            } else if dev.paired {
                "Gekoppelt"
            } else {
                "Verfügbar"
            };

            let primary_btn = if dev.connected {
                button(text("Trennen"))
                    .padding([6, 12])
                    .on_press(Message::DisconnectBluetooth(dev.mac.clone()))
                    .style(theme::secondary_button)
            } else {
                button(text(if dev.paired { "Verbinden" } else { "Koppeln" }))
                    .padding([6, 12])
                    .on_press(Message::PairConnectBluetooth(dev.mac.clone()))
                    .style(theme::primary_button)
            };

            let mut actions = row![primary_btn].spacing(8);
            if dev.paired {
                actions = actions.push(
                    button(text("Entfernen"))
                        .padding([6, 12])
                        .on_press(Message::RemoveBluetooth(dev.mac.clone()))
                        .style(theme::danger_button),
                );
            }

            list = list.push(
                container(
                    row![
                        column![
                            text(&dev.name).size(14).color(if dev.connected {
                                colors::ACCENT_YELLOW
                            } else {
                                colors::TEXT_PLATINUM
                            }),
                            text(format!("{} · {}", dev.mac, status_text))
                                .size(12)
                                .color(colors::MUTED_VIOLET_GRAY),
                        ]
                        .spacing(2),
                        horizontal_space(),
                        actions,
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(12)
                .style(theme::elevated_container),
            );
        }
    }

    let devices_card = card(
        column![
            text("Geräte").size(16).color(colors::HEADER_LAVENDER),
            list
        ]
        .spacing(12),
    );

    column![header, power_card, devices_card]
        .spacing(18)
        .into()
}
