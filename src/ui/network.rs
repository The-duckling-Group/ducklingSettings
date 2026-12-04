use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{
    hairline, key_value_row, section_header, section_label, setting_row, setting_rows,
};
use iced::widget::{
    button, column, container, horizontal_space, row, text, text_input, toggler,
};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let actions = row![
        button(text("Scan").size(12))
            .padding([7, 14])
            .on_press_maybe((!app.busy).then_some(Message::RescanWifi))
            .style(theme::secondary_button),
        button(text("Aktualisieren").size(12))
            .padding([7, 14])
            .on_press_maybe((!app.busy).then_some(Message::RefreshNetwork))
            .style(theme::secondary_button),
    ]
    .spacing(8);

    let header = section_header("WLAN & Netzwerk", Some(actions.into()));

    let status_rows = setting_rows(vec![
        setting_row(
            "WLAN",
            None,
            toggler(app.network.wifi_enabled)
                .on_toggle(Message::ToggleWifi)
                .style(theme::minimal_toggler),
        ),
        key_value_row(
            "Verbunden mit",
            app.network
                .active_ssid
                .clone()
                .unwrap_or_else(|| "Nicht verbunden".to_string()),
        ),
        key_value_row(
            "IPv4-Adresse",
            app.network
                .ip_address
                .clone()
                .unwrap_or_else(|| "—".to_string()),
        ),
    ]);

    let mut net_rows = Vec::new();
    for net in &app.network.networks {
        let action_btn = if net.in_use {
            button(text("Trennen").size(12))
                .padding([6, 12])
                .on_press(Message::DisconnectWifi(net.ssid.clone()))
                .style(theme::danger_button)
        } else if net.security == "Offen" {
            button(text("Verbinden").size(12))
                .padding([6, 12])
                .on_press(Message::ConnectWifi(net.ssid.clone(), None))
                .style(theme::secondary_button)
        } else {
            button(text("Verbinden").size(12))
                .padding([6, 12])
                .on_press(Message::OpenWifiPasswordModal(net.ssid.clone()))
                .style(theme::secondary_button)
        };

        net_rows.push(
            row![
                column![
                    text(&net.ssid).size(14).color(colors::TEXT_PRIMARY),
                    text(format!("Signal {}% · {}", net.signal, net.security))
                        .size(12)
                        .color(colors::TEXT_MUTED),
                ]
                .spacing(2),
                horizontal_space(),
                action_btn,
            ]
            .padding([12, 0])
            .align_y(Alignment::Center)
            .into(),
        );
    }

    let wifi_section: Element<'_, Message> = if net_rows.is_empty() {
        text(if app.network.wifi_enabled {
            "Keine WLANs gefunden. Klicke auf Scan."
        } else {
            "WLAN ist deaktiviert."
        })
        .size(13)
        .color(colors::TEXT_MUTED)
        .into()
    } else {
        setting_rows(net_rows)
    };

    let mut saved_rows = Vec::new();
    for conn in &app.network.saved {
        saved_rows.push(
            row![
                column![
                    text(&conn.name).size(14).color(colors::TEXT_PRIMARY),
                    text(format!("{} · {}", conn.conn_type, conn.device))
                        .size(12)
                        .color(colors::TEXT_MUTED),
                ]
                .spacing(2),
                horizontal_space(),
                button(text("Entfernen").size(12))
                    .padding([6, 12])
                    .on_press(Message::DeleteSavedConnection(conn.name.clone()))
                    .style(theme::ghost_button),
            ]
            .padding([12, 0])
            .align_y(Alignment::Center)
            .into(),
        );
    }

    let saved_section: Element<'_, Message> = if saved_rows.is_empty() {
        text("Keine gespeicherten Profile vorhanden.")
            .size(13)
            .color(colors::TEXT_MUTED)
            .into()
    } else {
        setting_rows(saved_rows)
    };

    column![
        header,
        status_rows,
        hairline(),
        section_label("Verfügbare Netzwerke"),
        wifi_section,
        hairline(),
        section_label("Gespeicherte Verbindungen"),
        saved_section,
    ]
    .spacing(12)
    .into()
}

pub fn password_modal<'a>(app: &'a SettingsApp, ssid: &'a str) -> Element<'a, Message> {
    let dialog = container(
        column![
            text(format!("Mit „{}“ verbinden", ssid))
                .size(17)
                .color(colors::TEXT_PRIMARY),
            text("WLAN-Passwort eingeben:")
                .size(13)
                .color(colors::TEXT_MUTED),
            text_input("Passwort", &app.wifi_modal_password)
                .secure(true)
                .on_input(Message::WifiPasswordChanged)
                .on_submit(Message::ConnectWifi(
                    ssid.to_string(),
                    Some(app.wifi_modal_password.clone()),
                ))
                .padding(10)
                .style(theme::minimal_input),
            row![
                horizontal_space(),
                button(text("Abbrechen").size(13))
                    .padding([8, 14])
                    .on_press(Message::CloseWifiPasswordModal)
                    .style(theme::secondary_button),
                button(text("Verbinden").size(13))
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
    .width(Length::Fixed(380.0))
    .padding(22)
    .style(theme::group_container);

    container(dialog)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::modal_backdrop)
        .into()
}
