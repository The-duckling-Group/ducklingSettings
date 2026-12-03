use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{card, section_header};
use iced::widget::{
    button, column, container, horizontal_space, row, slider, text, text_input, toggler,
};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = row![
        section_header(
            "Tastatur & Eingabegeräte",
            "Layouts, Modell & Varianten (localectl / kxkbrc) sowie Maus & Touchpad"
        ),
        horizontal_space(),
        button(text("Aktualisieren"))
            .padding([8, 14])
            .on_press(Message::RefreshInput)
            .style(theme::secondary_button),
    ]
    .align_y(Alignment::Center);

    let mut layout_chips = row![].spacing(8);
    for (idx, code) in app.input.layouts.iter().enumerate() {
        layout_chips = layout_chips.push(
            container(
                row![
                    text(code).size(13).color(colors::ACCENT_YELLOW),
                    button(text("✕").size(11))
                        .padding([2, 6])
                        .on_press_maybe(
                            (app.input.layouts.len() > 1)
                                .then_some(Message::RemoveKeyboardLayout(idx))
                        )
                        .style(theme::secondary_button),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([6, 10])
            .style(theme::badge_container(true)),
        );
    }

    let keyboard_card = card(
        column![
            text("Tastaturlayouts & Modell")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            layout_chips,
            row![
                text_input("Layout-Code (z. B. de, us, fr)", &app.new_layout_input)
                    .on_input(Message::NewLayoutInputChanged)
                    .on_submit(Message::AddKeyboardLayout)
                    .padding(10)
                    .style(theme::obsidian_input),
                button(text("Hinzufügen"))
                    .padding([10, 14])
                    .on_press(Message::AddKeyboardLayout)
                    .style(theme::secondary_button),
            ]
            .spacing(10),
            row![
                column![
                    text("Tastaturmodell")
                        .size(12)
                        .color(colors::MUTED_VIOLET_GRAY),
                    text_input("pc105", &app.input.model)
                        .on_input(Message::KeyboardModelChanged)
                        .padding(10)
                        .style(theme::obsidian_input),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
                column![
                    text("Variante (optional, z. B. nodeadkeys)")
                        .size(12)
                        .color(colors::MUTED_VIOLET_GRAY),
                    text_input("Standard", &app.input.variant)
                        .on_input(Message::KeyboardVariantChanged)
                        .padding(10)
                        .style(theme::obsidian_input),
                ]
                .spacing(4)
                .width(Length::FillPortion(1)),
            ]
            .spacing(12),
            row![
                horizontal_space(),
                button(text("Tastatur-Einstellungen anwenden"))
                    .padding([10, 16])
                    .on_press(Message::ApplyKeyboardSettings)
                    .style(theme::primary_button),
            ],
        ]
        .spacing(12),
    );

    let pointer_card = card(
        column![
            text("Maus & Touchpad")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            row![
                text(format!(
                    "Zeigergeschwindigkeit: {:.2}",
                    app.input.pointer_speed
                ))
                .size(13)
                .color(colors::TEXT_PLATINUM)
                .width(Length::Fixed(220.0)),
                slider(-1.0..=1.0, app.input.pointer_speed, Message::PointerSpeedChanged)
                    .step(0.05_f32)
                    .style(theme::obsidian_slider),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            row![
                column![
                    text("Natürliches Scrollen (Natural Scrolling)")
                        .size(14)
                        .color(colors::TEXT_PLATINUM),
                    text("Kehrt die Scrollrichtung für Touchpad und Maus um.")
                        .size(12)
                        .color(colors::MUTED_VIOLET_GRAY),
                ]
                .spacing(2),
                horizontal_space(),
                toggler(app.input.natural_scrolling)
                    .on_toggle(Message::ToggleNaturalScrolling)
                    .style(theme::obsidian_toggler),
            ]
            .align_y(Alignment::Center),
            row![
                horizontal_space(),
                button(text("Maus-Einstellungen speichern"))
                    .padding([10, 16])
                    .on_press(Message::ApplyPointerSettings)
                    .style(theme::primary_button),
            ],
        ]
        .spacing(14),
    );

    column![header, keyboard_card, pointer_card]
        .spacing(18)
        .into()
}
