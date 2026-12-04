use crate::app::{Message, SettingsApp};
use crate::models::DucklingBarServiceHealth;
use crate::theme::{self, colors};
use crate::ui::{
    group_box, hairline, key_value_row, section_label, setting_row, setting_row_owned,
    setting_rows,
};
use iced::widget::{button, column, horizontal_space, row, text, toggler};
use iced::{Alignment, Element};

pub fn header_actions(app: &SettingsApp) -> Element<'_, Message> {
    row![
        button(text("ducklingAI Bar öffnen").size(12))
            .padding([7, 14])
            .on_press(Message::DucklingBarOpen)
            .style(theme::primary_button),
        button(text("Aktualisieren").size(12))
            .padding([7, 12])
            .on_press_maybe((!app.busy).then_some(Message::RefreshDucklingBar))
            .style(theme::secondary_button),
    ]
    .spacing(8)
    .into()
}

pub fn view_body(app: &SettingsApp) -> Element<'_, Message> {
    let state = &app.duckling_ai_bar;

    let privacy_box = group_box(
        column![
            text("Your AI. Your Device. Your Privacy.")
                .size(14)
                .color(colors::TEXT_PRIMARY),
            text("100 % lokal auf deinem Gerät · Kein Cloud-Fallback · Keine Telemetrie · Keine gespeicherten Chats.")
                .size(12)
                .color(colors::TEXT_MUTED),
        ]
        .spacing(4),
    );

    let (status_label, status_color) = match &state.health {
        DucklingBarServiceHealth::Active => ("Aktiv", colors::SUCCESS),
        DucklingBarServiceHealth::Offline => ("Offline", colors::TEXT_MUTED),
        DucklingBarServiceHealth::Error(_) => ("Fehler", colors::DANGER),
    };

    let mut service_btns = row![].spacing(8);
    if state.health == DucklingBarServiceHealth::Active {
        service_btns = service_btns
            .push(
                button(text("Neu starten").size(12))
                    .padding([6, 12])
                    .on_press_maybe((!app.busy).then_some(Message::DucklingBarRestartService))
                    .style(theme::secondary_button),
            )
            .push(
                button(text("Stoppen").size(12))
                    .padding([6, 12])
                    .on_press_maybe((!app.busy).then_some(Message::DucklingBarStopService))
                    .style(theme::danger_button),
            );
    } else {
        service_btns = service_btns.push(
            button(text("Service starten").size(12))
                .padding([6, 12])
                .on_press_maybe((!app.busy).then_some(Message::DucklingBarStartService))
                .style(theme::primary_button),
        );
    }

    let mut service_rows_vec = vec![setting_row_owned(
        "ducklingAI Services",
        format!(
            "{} · systemd --user: {}",
            state.service_url, state.systemd_user_active
        ),
        row![
            text(status_label).size(13).color(status_color),
            service_btns,
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )];

    if let DucklingBarServiceHealth::Error(err) = &state.health {
        service_rows_vec.push(text(err).size(12).color(colors::DANGER).into());
    }

    if let Some(hint) = &state.resource_hint {
        service_rows_vec.push(key_value_row("Ressourcen-Hinweis", hint.clone()));
    }

    let service_rows = setting_rows(service_rows_vec);

    let bar_rows = setting_rows(vec![
        setting_row(
            "Hintergrund-Daemon & Autostart",
            Some("Startet ducklingai-bar --daemon beim Login, damit Alt + Space sofort reagiert"),
            toggler(state.autostart_enabled)
                .on_toggle(Message::DucklingBarToggleAutostart)
                .style(theme::minimal_toggler),
        ),
        setting_row_owned(
            "Globaler Shortcut (Alt + Space)",
            format!("Status: {}", state.shortcut_status),
            button(text("Konfigurieren / Reparieren").size(12))
                .padding([7, 14])
                .on_press_maybe((!app.busy).then_some(Message::DucklingBarRepairShortcut))
                .style(theme::secondary_button),
        ),
        setting_row(
            "Schnellstart",
            Some("Öffnet das Such- & Befehlsfenster sofort (ducklingai-bar --show)"),
            row![
                horizontal_space(),
                button(text("ducklingAI Bar öffnen").size(12))
                    .padding([7, 14])
                    .on_press(Message::DucklingBarOpen)
                    .style(theme::secondary_button),
            ],
        ),
    ]);

    column![
        privacy_box,
        section_label("ducklingAI Services"),
        service_rows,
        hairline(),
        section_label("System-Integration"),
        bar_rows,
    ]
    .spacing(12)
    .into()
}
