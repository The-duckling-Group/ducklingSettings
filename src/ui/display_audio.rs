use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{card, section_header};
use iced::widget::{
    button, column, container, horizontal_space, pick_list, row, slider, text,
};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = row![
        section_header(
            "Display & Audio",
            "Monitore, Auflösung, Skalierung (kscreen-doctor) & PipeWire-Audio (wpctl)"
        ),
        horizontal_space(),
        button(text("Aktualisieren"))
            .padding([8, 14])
            .on_press(Message::RefreshDisplayAudio)
            .style(theme::primary_button),
    ]
    .align_y(Alignment::Center);

    let mut display_list = column![].spacing(12);
    if app.displays.is_empty() {
        display_list = display_list.push(
            text("Keine Display-Ausgänge erkannt (kscreen-doctor -j).")
                .size(13)
                .color(colors::MUTED_VIOLET_GRAY),
        );
    } else {
        for disp in &app.displays {
            let current_mode = disp.modes.iter().find(|m| m.current).cloned();
            let disp_name = disp.name.clone();
            let disp_name_scale = disp.name.clone();

            let mode_picker = pick_list(disp.modes.clone(), current_mode, move |m| {
                Message::SelectDisplayMode(disp_name.clone(), m.id)
            })
            .placeholder("Modus wählen")
            .style(theme::obsidian_pick_list);

            let scale_buttons = row![
                scale_btn(&disp_name_scale, disp.scale, 1.0, "100%"),
                scale_btn(&disp_name_scale, disp.scale, 1.25, "125%"),
                scale_btn(&disp_name_scale, disp.scale, 1.5, "150%"),
                scale_btn(&disp_name_scale, disp.scale, 2.0, "200%"),
            ]
            .spacing(8);

            display_list = display_list.push(
                container(
                    column![
                        row![
                            text(format!("{} (ID {})", disp.name, disp.id))
                                .size(15)
                                .color(colors::TEXT_PLATINUM),
                            horizontal_space(),
                            text(if disp.enabled { "Aktiv" } else { "Deaktiviert" })
                                .size(12)
                                .color(if disp.enabled {
                                    colors::SUCCESS
                                } else {
                                    colors::MUTED_VIOLET_GRAY
                                }),
                        ]
                        .align_y(Alignment::Center),
                        row![
                            text("Auflösung & Hz:")
                                .size(13)
                                .color(colors::MUTED_VIOLET_GRAY),
                            horizontal_space(),
                            mode_picker,
                        ]
                        .align_y(Alignment::Center),
                        row![
                            text(format!("Skalierung ({:.0}%):", disp.scale * 100.0))
                                .size(13)
                                .color(colors::MUTED_VIOLET_GRAY),
                            horizontal_space(),
                            scale_buttons,
                        ]
                        .align_y(Alignment::Center),
                    ]
                    .spacing(10),
                )
                .padding(14)
                .style(theme::elevated_container),
            );
        }
    }

    let displays_card = card(
        column![
            text("Monitore & Skalierung")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            display_list
        ]
        .spacing(12),
    );

    let active_sink = app.audio.sinks.iter().find(|s| s.is_default).cloned();
    let active_source = app.audio.sources.iter().find(|s| s.is_default).cloned();

    let audio_card = card(
        column![
            text("Audio (PipeWire)")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            row![
                text("Ausgabegerät:")
                    .size(13)
                    .color(colors::MUTED_VIOLET_GRAY),
                horizontal_space(),
                pick_list(app.audio.sinks.clone(), active_sink, |dev| {
                    Message::SelectDefaultAudio(dev.id)
                })
                .placeholder("Ausgabegerät wählen")
                .width(Length::Fixed(340.0))
                .style(theme::obsidian_pick_list),
            ]
            .align_y(Alignment::Center),
            row![
                text(format!("Ausgangslautstärke: {}%", app.audio.sink_volume))
                    .size(13)
                    .color(colors::TEXT_PLATINUM)
                    .width(Length::Fixed(190.0)),
                slider(0..=100, app.audio.sink_volume, Message::ChangeSinkVolume)
                    .style(theme::obsidian_slider),
                button(text(if app.audio.sink_muted {
                    "Stumm ✓"
                } else {
                    "Stumm"
                }))
                .padding([6, 12])
                .on_press(Message::ToggleSinkMute)
                .style(if app.audio.sink_muted {
                    theme::danger_button
                } else {
                    theme::secondary_button
                }),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            row![
                text("Eingabegerät (Mikrofon):")
                    .size(13)
                    .color(colors::MUTED_VIOLET_GRAY),
                horizontal_space(),
                pick_list(app.audio.sources.clone(), active_source, |dev| {
                    Message::SelectDefaultAudio(dev.id)
                })
                .placeholder("Eingabegerät wählen")
                .width(Length::Fixed(340.0))
                .style(theme::obsidian_pick_list),
            ]
            .align_y(Alignment::Center),
            row![
                text(format!("Mikrofon-Pegel: {}%", app.audio.source_volume))
                    .size(13)
                    .color(colors::TEXT_PLATINUM)
                    .width(Length::Fixed(190.0)),
                slider(0..=100, app.audio.source_volume, Message::ChangeSourceVolume)
                    .style(theme::obsidian_slider),
                button(text(if app.audio.source_muted {
                    "Stumm ✓"
                } else {
                    "Stumm"
                }))
                .padding([6, 12])
                .on_press(Message::ToggleSourceMute)
                .style(if app.audio.source_muted {
                    theme::danger_button
                } else {
                    theme::secondary_button
                }),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(14),
    );

    column![header, displays_card, audio_card]
        .spacing(18)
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
        .padding([6, 10])
        .on_press(Message::ChangeDisplayScale(name, target))
        .style(if active {
            theme::primary_button
        } else {
            theme::secondary_button
        })
        .into()
}
