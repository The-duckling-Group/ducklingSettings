use crate::app::{Message, SettingsApp};
use crate::models::{AiBackendKind, AiSubSection};
use crate::theme::{self, colors};
use crate::ui::{
    duckling_ai, hairline, key_value_row, section_header, section_label, setting_row,
    setting_row_owned, setting_rows,
};
use iced::widget::{
    button, column, horizontal_space, pick_list, progress_bar, row, text, text_input,
};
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

    // 1. Service status
    let status_text = if app.ai_status.running {
        "Läuft"
    } else {
        "Service gestoppt / nicht erreichbar"
    };
    let status_color = if app.ai_status.running {
        colors::SUCCESS
    } else {
        colors::DANGER
    };

    let service_rows = setting_rows(vec![
        setting_row_owned(
            "ducklingai-services.service",
            format!("systemd: {}", app.ai_status.systemd_active),
            text(status_text).size(14).color(status_color),
        ),
        key_value_row(
            "Uptime",
            app.ai_status
                .uptime_secs
                .map(format_duration)
                .unwrap_or_else(|| "—".to_string()),
        ),
        key_value_row(
            "Aktives Backend",
            app.ai_status
                .backend
                .clone()
                .unwrap_or_else(|| "—".to_string()),
        ),
        key_value_row(
            "IPC-Transport",
            app.ai_status
                .ipc_transport
                .clone()
                .unwrap_or_else(|| "—".to_string()),
        ),
        key_value_row(
            "Service-Version",
            app.ai_status
                .version
                .clone()
                .unwrap_or_else(|| "—".to_string()),
        ),
    ]);

    let mut content = column![header, sub_tabs, service_rows].spacing(12);

    // 2. Hardware & RAM
    if let Some(hw) = &app.ai_hardware {
        let assess_color = match hw.assessment.as_str() {
            "optimal" => colors::SUCCESS,
            "tight" => colors::TEXT_SECONDARY,
            "insufficient" => colors::DANGER,
            _ => colors::TEXT_MUTED,
        };

        let mut hw_vec = vec![
            key_value_row("Prozessor", format!("{} ({} Kerne)", hw.cpu, hw.cores)),
            key_value_row(
                "Arbeitsspeicher",
                format!(
                    "{} MB frei / {} MB gesamt",
                    hw.available_ram_mb, hw.total_ram_mb
                ),
            ),
            key_value_row("Empfohlene Threads", hw.recommended_threads.to_string()),
            setting_row(
                "Max-1-Small Eignung",
                None,
                text(&hw.assessment).size(14).color(assess_color),
            ),
        ];

        for w in &hw.warnings {
            hw_vec.push(
                text(format!("Hinweis: {}", w))
                    .size(12)
                    .color(colors::DANGER)
                    .into(),
            );
        }

        content = content
            .push(hairline())
            .push(section_label("Hardware & RAM"))
            .push(setting_rows(hw_vec));
    }

    // 3. Model management (Max-1-Small)
    if let Some(model) = &app.ai_model {
        let integrity_label = match model.integrity_ok {
            Some(true) => "OK".to_string(),
            Some(false) => model
                .integrity_issue
                .clone()
                .unwrap_or_else(|| "Integritätsfehler".to_string()),
            None => "—".to_string(),
        };

        let size_label = match (model.downloaded_bytes, model.expected_bytes) {
            (Some(dl), Some(exp)) if exp > 0 => format!(
                "{:.1} MB / {:.1} MB",
                dl as f64 / 1_048_576.0,
                exp as f64 / 1_048_576.0
            ),
            (_, Some(exp)) if exp > 0 => format!("{:.1} MB", exp as f64 / 1_048_576.0),
            _ => "—".to_string(),
        };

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
                    button(text("Herunterladen / Installieren").size(12))
                        .padding([7, 14])
                        .on_press(Message::AiInstallModel)
                        .style(theme::primary_button),
                );
            }
        }

        let mut model_rows = vec![
            setting_row_owned(
                "Max-1-Small (4B, Q4_K_M GGUF)",
                format!("{} · Status: {}", model.name, model.status),
                model_actions,
            ),
            key_value_row(
                "Version",
                format!(
                    "{} (verfügbar: {})",
                    model.installed_version.as_deref().unwrap_or("—"),
                    model.available_version.as_deref().unwrap_or("—")
                ),
            ),
            key_value_row("Integrität", integrity_label),
            key_value_row("Größe", size_label),
        ];

        if let Some(prog) = &app.ai_progress {
            let eta = prog
                .eta_secs
                .map(format_duration)
                .unwrap_or_else(|| "—".to_string());
            model_rows.push(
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

        content = content
            .push(hairline())
            .push(section_label("Modell-Verwaltung"))
            .push(setting_rows(model_rows));
    }

    // 4. Runtime control
    if let Some(rt) = &app.ai_runtime {
        let can_load = rt.state == "unloaded"
            && app
                .ai_model
                .as_ref()
                .map(|m| m.status == "installed")
                .unwrap_or(false);
        let can_unload = rt.state == "loaded";

        let rt_actions = row![
            button(text("Modell jetzt laden").size(12))
                .padding([7, 12])
                .on_press_maybe(can_load.then_some(Message::AiLoadModel))
                .style(theme::primary_button),
            button(text("Modell entladen").size(12))
                .padding([7, 12])
                .on_press_maybe(can_unload.then_some(Message::AiUnloadModel))
                .style(theme::secondary_button),
        ]
        .spacing(8);

        let rt_rows = setting_rows(vec![
            setting_row(
                "Runtime-Zustand",
                Some(rt.loaded_model.as_deref().unwrap_or("Kein Modell geladen")),
                rt_actions,
            ),
            key_value_row("Status", rt.state.clone()),
            key_value_row(
                "Requests (aktiv / gesamt)",
                format!("{} / {}", rt.active_requests, rt.total_requests),
            ),
            key_value_row(
                "Auto-Unload in",
                rt.seconds_until_idle_unload
                    .map(format_duration)
                    .unwrap_or_else(|| "—".to_string()),
            ),
        ]);

        content = content
            .push(hairline())
            .push(section_label("Runtime-Steuerung"))
            .push(rt_rows);
    }

    // 5. Configuration (/etc/ducklingai/config.toml)
    let config_rows = setting_rows(vec![
        setting_row(
            "Backend",
            Some("backend.kind"),
            pick_list(
                AiBackendKind::ALL,
                Some(app.ai_config.backend_kind),
                Message::AiConfigBackendChanged,
            )
            .width(Length::Fixed(180.0))
            .style(theme::minimal_pick_list),
        ),
        setting_row(
            "Idle-Unload (Sekunden)",
            Some("runtime.idle_unload_secs"),
            text_input("300", &app.ai_config.idle_unload_secs)
                .on_input(Message::AiConfigIdleUnloadChanged)
                .padding(8)
                .width(Length::Fixed(140.0))
                .style(theme::minimal_input),
        ),
        setting_row(
            "System-RAM-Reserve (MB)",
            Some("runtime.reserve_system_ram_mb"),
            text_input("2048", &app.ai_config.reserve_system_ram_mb)
                .on_input(Message::AiConfigReserveRamChanged)
                .padding(8)
                .width(Length::Fixed(140.0))
                .style(theme::minimal_input),
        ),
        setting_row(
            "llama.cpp Threads",
            Some("backend.llama_cpp_threads"),
            text_input("4", &app.ai_config.llama_cpp_threads)
                .on_input(Message::AiConfigThreadsChanged)
                .padding(8)
                .width(Length::Fixed(140.0))
                .style(theme::minimal_input),
        ),
        setting_row(
            "llama.cpp GPU-Layers",
            Some("backend.llama_cpp_gpu_layers"),
            text_input("0", &app.ai_config.llama_cpp_gpu_layers)
                .on_input(Message::AiConfigGpuLayersChanged)
                .padding(8)
                .width(Length::Fixed(140.0))
                .style(theme::minimal_input),
        ),
        setting_row(
            "llama.cpp Kontextgröße",
            Some("backend.llama_cpp_ctx_size"),
            text_input("4096", &app.ai_config.llama_cpp_ctx_size)
                .on_input(Message::AiConfigCtxSizeChanged)
                .padding(8)
                .width(Length::Fixed(140.0))
                .style(theme::minimal_input),
        ),
    ]);

    let save_row = row![
        horizontal_space(),
        button(text("Speichern & Service neu laden").size(12))
            .padding([8, 16])
            .on_press_maybe((!app.busy).then_some(Message::AiSaveAndReloadConfig))
            .style(theme::primary_button),
    ];

    content
        .push(hairline())
        .push(section_label("Konfiguration (/etc/ducklingai/config.toml)"))
        .push(config_rows)
        .push(save_row)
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
