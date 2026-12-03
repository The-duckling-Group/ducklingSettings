use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{card, key_value_row, section_header};
use iced::widget::{
    button, column, container, horizontal_space, row, text, text_input, toggler,
};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = row![
        section_header(
            "WLAN & Netzwerk",
            "Verwalte drahtlose Netzwerke, IP-Status und gespeicherte Verbindungen (nmcli)"
        ),
        horizontal_space(),
        button(text("Scan"))
            .padding([8, 14])
            .on_press_maybe((!app.busy).then_some(Message::RescanWifi))
            .style(theme::secondary_button),
        button(text("Aktualisieren"))
            .padding([8, 14])
            .on_press_maybe((!app.busy).then_some(Message::RefreshNetwork))
            .style(theme::primary_button),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let status_card = card(
        column![
            row![
                text("WLAN-Adapter").size(16).color(colors::TEXT_PLATINUM),
                horizontal_space(),
                toggler(app.network.wifi_enabled)
                    .on_toggle(Message::ToggleWifi)
                    .style(theme::obsidian_toggler),
            ]
            .align_y(Alignment::Center),
            key_value_row(
                "Aktives Netzwerk",
                app.network
                    .active_ssid
                    .clone()
                    .unwrap_or_else(|| "Nicht verbunden".to_string())
            ),
            key_value_row(
                "IPv4-Adresse",
                app.network
                    .ip_address
                    .clone()
                    .unwrap_or_else(|| "—".to_string())
            ),
        ]
        .spacing(10),
    );

    let mut net_list = column![].spacing(8);
    if app.network.networks.is_empty() {
        net_list = net_list.push(
            text(if app.network.wifi_enabled {
                "Keine WLANs gefunden. Klicke auf Scan."
            } else {
                "WLAN ist deaktiviert."
            })
            .size(13)
            .color(colors::MUTED_VIOLET_GRAY),
        );
    } else {
        for net in &app.network.networks {
            let action_btn = if net.in_use {
                button(text("Trennen"))
                    .padding([6, 12])
                    .on_press(Message::DisconnectWifi(net.ssid.clone()))
                    .style(theme::danger_button)
            } else if net.security == "Offen" {
                button(text("Verbinden"))
                    .padding([6, 12])
                    .on_press(Message::ConnectWifi(net.ssid.clone(), None))
                    .style(theme::primary_button)
            } else {
                button(text("Verbinden"))
                    .padding([6, 12])
                    .on_press(Message::OpenWifiPasswordModal(net.ssid.clone()))
                    .style(theme::primary_button)
            };

            let item = container(
                row![
                    column![
                        text(&net.ssid).size(14).color(if net.in_use {
                            colors::ACCENT_YELLOW
                        } else {
                            colors::TEXT_PLATINUM
                        }),
                        text(format!("Signal: {}% · {}", net.signal, net.security))
                            .size(12)
                            .color(colors::MUTED_VIOLET_GRAY),
                    ]
                    .spacing(2),
                    horizontal_space(),
                    action_btn,
                ]
                .align_y(Alignment::Center),
            )
            .padding(12)
            .style(theme::elevated_container);

            net_list = net_list.push(item);
        }
    }

    let wifi_card = card(
        column![
            text("Verfügbare WLANs")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            net_list
        ]
        .spacing(12),
    );

    let mut saved_list = column![].spacing(8);
    for conn in &app.network.saved {
        saved_list = saved_list.push(
            container(
                row![
                    column![
                        text(&conn.name).size(14).color(colors::TEXT_PLATINUM),
                        text(format!("Typ: {} · Gerät: {}", conn.conn_type, conn.device))
                            .size(12)
                            .color(colors::MUTED_VIOLET_GRAY),
                    ]
                    .spacing(2),
                    horizontal_space(),
                    button(text("Löschen"))
                        .padding([6, 12])
                        .on_press(Message::DeleteSavedConnection(conn.name.clone()))
                        .style(theme::danger_button),
                ]
                .align_y(Alignment::Center),
            )
            .padding(10)
            .style(theme::elevated_container),
        );
    }

    let saved_card = card(
        column![
            text("Gespeicherte Verbindungen")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            if app.network.saved.is_empty() {
                Element::from(
                    text("Keine gespeicherten Profile gefunden.")
                        .size(13)
                        .color(colors::MUTED_VIOLET_GRAY),
                )
            } else {
                saved_list.into()
            }
        ]
        .spacing(12),
    );

    column![header, status_card, wifi_card, saved_card]
        .spacing(18)
        .into()
}

pub fn password_modal<'a>(app: &'a SettingsApp, ssid: &'a str) -> Element<'a, Message> {
    let dialog = container(
        column![
            text(format!("Mit „{}“ verbinden", ssid))
                .size(18)
                .color(colors::HEADER_LAVENDER),
            text("Bitte gib das WLAN-Passwort ein:")
                .size(13)
                .color(colors::MUTED_VIOLET_GRAY),
            text_input("Passwort", &app.wifi_modal_password)
                .secure(true)
                .on_input(Message::WifiPasswordChanged)
                .on_submit(Message::ConnectWifi(
                    ssid.to_string(),
                    Some(app.wifi_modal_password.clone()),
                ))
                .padding(10)
                .style(theme::obsidian_input),
            row![
                horizontal_space(),
                button(text("Abbrechen"))
                    .padding([8, 14])
                    .on_press(Message::CloseWifiPasswordModal)
                    .style(theme::secondary_button),
                button(text("Verbinden"))
                    .padding([8, 16])
                    .on_press(Message::ConnectWifi(
                        ssid.to_string(),
                        Some(app.wifi_modal_password.clone()),
                    ))
                    .style(theme::primary_button),
            ]
            .spacing(10),
        ]
        .spacing(14),
    )
    .width(Length::Fixed(400.0))
    .padding(22)
    .style(theme::card_container);

    container(dialog)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::modal_backdrop)
        .into()
}
