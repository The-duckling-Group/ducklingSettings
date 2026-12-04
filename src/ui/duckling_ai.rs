use crate::app::{Message, SettingsApp};
use crate::models::{DucklingBarModelState, DucklingBarServiceHealth};
use crate::theme::{self, colors};
use crate::ui::{
    group_box, hairline, key_value_row, section_header, section_label, setting_row,
    setting_row_owned, setting_rows,
};
use iced::widget::{button, column, container, horizontal_space, progress_bar, row, text, toggler};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let state = &app.duckling_ai_bar;

    let mut header_actions = row![
        button(text("ducklingAI Bar öffnen").size(12))
            .padding([7, 14])
            .on_press(Message::DucklingBarOpen)
            .style(theme::primary_button),
        button(text("Aktualisieren").size(12))
            .padding([7, 12])
            .on_press_maybe((!app.busy).then_some(Message::RefreshDucklingBar))
            .style(theme::secondary_button),
    ]
    .spacing(8);

    let _ = &mut header_actions;
    let header = section_header("ducklingAI Bar", Some(header_actions.into()));

    // Privacy banner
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

    // Service status & user systemd controls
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

    let mut service_rows_vec = vec![
        setting_row_owned(
            "ducklingAI Services",
            format!("{} · systemd --user: {}", state.service_url, state.systemd_user_active),
            row![
                text(status_label).size(13).color(status_color),
                service_btns,
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ),
    ];

    if let DucklingBarServiceHealth::Error(err) = &state.health {
        service_rows_vec.push(
            text(err).size(12).color(colors::DANGER).into(),
        );
    }

    if let Some(hint) = &state.resource_hint {
        service_rows_vec.push(key_value_row("Ressourcen-Hinweis", hint.clone()));
    }

    let service_rows = setting_rows(service_rows_vec);

    // Model management (Max-1-Small, 4B local)
    let model_section: Element<'_, Message> = match &state.model_state {
        DucklingBarModelState::NotInstalled => setting_rows(vec![setting_row(
            "Max-1-Small (4B lokal)",
            Some("Optionales lokales 4B-Modell. Download erfolgt nur auf ausdrücklichen Klick."),
            button(text("Max-1-Small installieren").size(12))
                .padding([7, 14])
                .on_press_maybe(
                    (!app.busy && state.health == DucklingBarServiceHealth::Active)
                        .then_some(Message::DucklingBarInstallModel),
                )
                .style(theme::primary_button),
        )]),
        DucklingBarModelState::Installing {
            progress_percent,
            detail,
        } => {
            let pct = progress_percent.unwrap_or(0) as f32;
            let pct_label = progress_percent
                .map(|p| format!("{}%", p))
                .unwrap_or_else(|| "Lädt...".to_string());
            setting_rows(vec![
                setting_row_owned(
                    "Max-1-Small (4B lokal)",
                    format!("Wird installiert ({})", detail),
                    text(pct_label).size(13).color(colors::TEXT_MUTED),
                ),
                progress_bar(0.0..=100.0, pct).height(Length::Fixed(6.0)).into(),
            ])
        }
        DucklingBarModelState::Ready => setting_rows(vec![setting_row(
            "Max-1-Small (4B lokal)",
            Some("Lokal installiert und einsatzbereit"),
            row![
                container(text("Bereit").size(12).color(colors::SUCCESS))
                    .padding([4, 10])
                    .style(theme::pill_badge(true)),
                button(text("Entladen").size(12))
                    .padding([6, 12])
                    .on_press_maybe((!app.busy).then_some(Message::DucklingBarUnloadModel))
                    .style(theme::secondary_button),
                button(text("Entfernen").size(12))
                    .padding([6, 12])
                    .on_press_maybe((!app.busy).then_some(Message::DucklingBarRemoveModel))
                    .style(theme::danger_button),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )]),
    };

    // ducklingAI Bar system integration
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
        header,
        privacy_box,
        section_label("ducklingAI Services"),
        service_rows,
        hairline(),
        section_label("Modell-Verwaltung"),
        model_section,
        hairline(),
        section_label("System-Integration"),
        bar_rows,
    ]
    .spacing(12)
    .into()
}
