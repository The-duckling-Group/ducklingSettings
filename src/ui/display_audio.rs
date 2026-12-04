use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{hairline, section_header, section_label, setting_row, setting_rows};
use iced::widget::{button, column, pick_list, row, slider, text};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let refresh_btn = button(text("Aktualisieren").size(12))
        .padding([7, 14])
        .on_press(Message::RefreshDisplayAudio)
        .style(theme::secondary_button);

    let header = section_header("Display & Audio", Some(refresh_btn.into()));

    let mut display_rows = Vec::new();
    for disp in &app.displays {
        let current_mode = disp.modes.iter().find(|m| m.current).cloned();
        let disp_name = disp.name.clone();
        let disp_name_scale = disp.name.clone();

        let mode_picker = pick_list(disp.modes.clone(), current_mode, move |m| {
            Message::SelectDisplayMode(disp_name.clone(), m.id)
        })
        .placeholder("Modus wählen")
        .style(theme::minimal_pick_list);

        let scale_buttons = row![
            scale_btn(&disp_name_scale, disp.scale, 1.0, "100%"),
            scale_btn(&disp_name_scale, disp.scale, 1.25, "125%"),
            scale_btn(&disp_name_scale, disp.scale, 1.5, "150%"),
            scale_btn(&disp_name_scale, disp.scale, 2.0, "200%"),
        ]
        .spacing(6);

        display_rows.push(setting_row(
            &disp.name,
            Some(if disp.enabled { "Aktiv" } else { "Deaktiviert" }),
            mode_picker,
        ));
        display_rows.push(setting_row("Skalierung", None, scale_buttons));
    }

    let displays_section: Element<'_, Message> = if display_rows.is_empty() {
        text("Keine Display-Ausgänge erkannt (kscreen-doctor -j).")
            .size(13)
            .color(colors::TEXT_MUTED)
            .into()
    } else {
        setting_rows(display_rows)
    };

    let active_sink = app.audio.sinks.iter().find(|s| s.is_default).cloned();
    let active_source = app.audio.sources.iter().find(|s| s.is_default).cloned();

    let audio_rows = setting_rows(vec![
        setting_row(
            "Ausgabegerät",
            None,
            pick_list(app.audio.sinks.clone(), active_sink, |dev| {
                Message::SelectDefaultAudio(dev.id)
            })
            .placeholder("Ausgabegerät wählen")
            .width(Length::Fixed(280.0))
            .style(theme::minimal_pick_list),
        ),
        setting_row(
            "Ausgangslautstärke",
            None,
            row![
                text(format!("{}%", app.audio.sink_volume))
                    .size(13)
                    .color(colors::TEXT_MUTED)
                    .width(Length::Fixed(38.0)),
                slider(0..=100, app.audio.sink_volume, Message::ChangeSinkVolume)
                    .width(Length::Fixed(180.0))
                    .style(theme::minimal_slider),
                button(text(if app.audio.sink_muted { "Stumm" } else { "Ton" }).size(12))
                    .padding([5, 10])
                    .on_press(Message::ToggleSinkMute)
                    .style(if app.audio.sink_muted {
                        theme::danger_button
                    } else {
                        theme::secondary_button
                    }),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ),
        setting_row(
            "Eingabegerät",
            None,
            pick_list(app.audio.sources.clone(), active_source, |dev| {
                Message::SelectDefaultAudio(dev.id)
            })
            .placeholder("Eingabegerät wählen")
            .width(Length::Fixed(280.0))
            .style(theme::minimal_pick_list),
        ),
        setting_row(
            "Mikrofon-Pegel",
            None,
            row![
                text(format!("{}%", app.audio.source_volume))
                    .size(13)
                    .color(colors::TEXT_MUTED)
                    .width(Length::Fixed(38.0)),
                slider(0..=100, app.audio.source_volume, Message::ChangeSourceVolume)
                    .width(Length::Fixed(180.0))
                    .style(theme::minimal_slider),
                button(text(if app.audio.source_muted { "Stumm" } else { "Aktiv" }).size(12))
                    .padding([5, 10])
                    .on_press(Message::ToggleSourceMute)
                    .style(if app.audio.source_muted {
                        theme::danger_button
                    } else {
                        theme::secondary_button
                    }),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ),
    ]);

    column![
        header,
        section_label("Monitore"),
        displays_section,
        hairline(),
        section_label("Audio"),
        audio_rows,
    ]
    .spacing(12)
    .into()
}

fn scale_btn<'a>(
    output_name: &str,
    current: f32,
    target: f32,
    label: &'a str,
) -> Element<'a, Message> {
    let active = (current - target).abs() < 0.05;
    let name = output_name.to_string();
    button(text(label).size(12))
        .padding([5, 10])
        .on_press(Message::ChangeDisplayScale(name, target))
        .style(if active {
            theme::primary_button
        } else {
            theme::secondary_button
        })
        .into()
}
