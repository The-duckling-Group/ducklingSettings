use crate::app::{Message, SettingsApp};
use crate::models::AiSubSection;
use crate::theme::{self, colors};
use crate::ui::{
    duckling_ai, hairline, key_value_row, section_header, section_label, setting_row,
    setting_row_owned, setting_rows,
};
use iced::widget::{button, column, horizontal_space, progress_bar, row, text};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header_actions: Element<'_, Message> = match app.ai_sub_section {
        AiSubSection::General => {
            let mut actions = row![].spacing(8);
            if app.ai_status.running {
                actions = actions
                    .push(
                        button(text("Neu starten").size(12))
                            .padding([7, 12])
                            .on_press_maybe((!app.busy).then_some(Message::AiRestartService))
                            .style(theme::secondary_button),
                    )
                    .push(
                        button(text("Stoppen").size(12))
                            .padding([7, 12])
                            .on_press_maybe((!app.busy).then_some(Message::AiStopService))
                            .style(theme::danger_button),
                    );
            } else {
                actions = actions.push(
                    button(text("Service starten").size(12))
                        .padding([7, 14])
                        .on_press_maybe((!app.busy).then_some(Message::AiStartService))
                        .style(theme::primary_button),
                );
            }
            actions
                .push(
                    button(text("Aktualisieren").size(12))
                        .padding([7, 12])
                        .on_press_maybe((!app.busy).then_some(Message::RefreshAi))
                        .style(theme::secondary_button),
                )
                .into()
        }
        AiSubSection::DucklingAiBar => duckling_ai::header_actions(app),
    };

    let header = section_header("AI", Some(header_actions));

    let mut sub_tabs = row![].spacing(6);
    for sub in AiSubSection::ALL {
        let active = app.ai_sub_section == sub;
        sub_tabs = sub_tabs.push(
            button(text(sub.label()).size(13))
                .padding([7, 14])
                .on_press(Message::AiSubSectionSelected(sub))
                .style(if active {
                    theme::primary_button
                } else {
                    theme::secondary_button
                }),
        );
    }

    match app.ai_sub_section {
        AiSubSection::General => view_general(app, header, sub_tabs.into()),
        AiSubSection::DucklingAiBar => column![header, sub_tabs, duckling_ai::view_body(app)]
            .spacing(16)
            .into(),
    }
}

fn view_general<'a>(
    app: &'a SettingsApp,
    header: Element<'a, Message>,
    sub_tabs: Element<'a, Message>,
) -> Element<'a, Message> {
    let status_text = if app.ai_status.running {
        "Läuft"
    } else {
        "Gestoppt / nicht erreichbar"
    };
    let status_color = if app.ai_status.running {
        colors::SUCCESS
    } else {
        colors::DANGER
    };

    let service_rows = setting_rows(vec![
        setting_row_owned(
            "AI Service (ducklingai-services.service)",
            format!("systemd: {}", app.ai_status.systemd_active),
            text(status_text).size(14).color(status_color),
        ),
        key_value_row(
            "Aktives Backend",
            app.ai_status
                .backend
                .clone()
                .unwrap_or_else(|| "—".to_string()),
        ),
    ]);

    let model_section: Element<'_, Message> = if let Some(model) = &app.ai_model {
        let mut model_actions = row![].spacing(8);
        match model.status.as_str() {
            "downloading" | "verifying" => {
                model_actions = model_actions.push(
                    button(text("Abbrechen").size(12))
                        .padding([7, 14])
                        .on_press(Message::AiCancelInstall)
                        .style(theme::danger_button),
                );
            }
            "installed" => {
                if app.ai_confirm_remove {
                    model_actions = model_actions
                        .push(
                            button(text("Wirklich entfernen").size(12))
                                .padding([7, 12])
                                .on_press(Message::AiConfirmRemoveModel)
                                .style(theme::danger_button),
                        )
                        .push(
                            button(text("Abbrechen").size(12))
                                .padding([7, 12])
                                .on_press(Message::AiCancelRemovePrompt)
                                .style(theme::secondary_button),
                        );
                } else {
                    model_actions = model_actions.push(
                        button(text("Entfernen").size(12))
                            .padding([7, 14])
                            .on_press(Message::AiPromptRemoveModel)
                            .style(theme::danger_button),
                    );
                }
            }
            "incomplete" => {
                model_actions = model_actions
                    .push(
                        button(text("Download fortsetzen").size(12))
                            .padding([7, 14])
                            .on_press(Message::AiInstallModel)
                            .style(theme::primary_button),
                    )
                    .push(
                        button(text("Entfernen").size(12))
                            .padding([7, 12])
                            .on_press(Message::AiConfirmRemoveModel)
                            .style(theme::secondary_button),
                    );
            }
            _ => {
                model_actions = model_actions.push(
                    button(text("Modell herunterladen").size(12))
                        .padding([7, 14])
                        .on_press(Message::AiInstallModel)
                        .style(theme::primary_button),
                );
            }
        }

        let mut rows = vec![setting_row_owned(
            "Max-1-Small (4B, Q4_K_M GGUF)",
            format!("{} · Status: {}", model.name, model.status),
            model_actions,
        )];

        if let Some(prog) = &app.ai_progress {
            let eta = prog
                .eta_secs
                .map(format_duration)
                .unwrap_or_else(|| "—".to_string());
            rows.push(
                column![
                    row![
                        text(format!("Fortschritt ({})", prog.status))
                            .size(13)
                            .color(colors::TEXT_PRIMARY),
                        horizontal_space(),
                        text(format!(
                            "{:.1}% ({:.1} / {:.1} MB) · {:.1} MB/s · ETA {}",
                            prog.percent,
                            prog.downloaded_bytes as f64 / 1_048_576.0,
                            prog.total_bytes as f64 / 1_048_576.0,
                            prog.speed_mb_s,
                            eta
                        ))
                        .size(12)
                        .color(colors::TEXT_MUTED),
                    ]
                    .align_y(Alignment::Center),
                    progress_bar(0.0..=100.0, prog.percent.clamp(0.0, 100.0))
                        .height(Length::Fixed(6.0)),
                ]
                .spacing(6)
                .padding([10, 0])
                .into(),
            );
        }

        setting_rows(rows)
    } else {
        setting_rows(vec![setting_row(
            "Max-1-Small (4B, Q4_K_M GGUF)",
            Some("Starte zuerst den AI Service, um das Modell zu verwalten oder herunterzuladen."),
            button(text("Service starten").size(12))
                .padding([7, 14])
                .on_press_maybe((!app.busy).then_some(Message::AiStartService))
                .style(theme::secondary_button),
        )])
    };

    let backend_rows = setting_rows(vec![
        setting_row(
            "Ollama",
            Some(if app.ai_ollama_installed {
                "Installiert"
            } else {
                "Nicht installiert"
            }),
            if app.ai_ollama_installed {
                Element::from(text("Installiert").size(13).color(colors::SUCCESS))
            } else {
                button(text("Ollama installieren").size(12))
                    .padding([7, 14])
                    .on_press_maybe((!app.busy).then_some(Message::AiInstallOllama))
                    .style(theme::primary_button)
                    .into()
            },
        ),
        setting_row(
            "llama.cpp",
            Some(if app.ai_llama_cpp_installed {
                "Installiert"
            } else {
                "Nicht installiert"
            }),
            if app.ai_llama_cpp_installed {
                Element::from(text("Installiert").size(13).color(colors::SUCCESS))
            } else {
                button(text("llama.cpp installieren").size(12))
                    .padding([7, 14])
                    .on_press_maybe((!app.busy).then_some(Message::AiInstallLlamaCpp))
                    .style(theme::primary_button)
                    .into()
            },
        ),
    ]);

    column![
        header,
        sub_tabs,
        service_rows,
        hairline(),
        section_label("Modell"),
        model_section,
        hairline(),
        section_label("Backends installieren"),
        backend_rows,
    ]
    .spacing(12)
    .into()
}

fn format_duration(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{}h {}m {}s", h, m, s)
    } else if m > 0 {
        format!("{}m {}s", m, s)
    } else {
        format!("{}s", s)
    }
}
