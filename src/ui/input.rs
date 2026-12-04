use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{hairline, section_header, section_label, setting_row, setting_rows};
use iced::widget::{
    button, column, container, horizontal_space, row, slider, text, text_input, toggler,
};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let refresh_btn = button(text("Aktualisieren").size(12))
        .padding([7, 14])
        .on_press(Message::RefreshInput)
        .style(theme::secondary_button);

    let header = section_header("Tastatur & Eingabegeräte", Some(refresh_btn.into()));

    let mut layout_chips = row![].spacing(6);
    for (idx, code) in app.input.layouts.iter().enumerate() {
        layout_chips = layout_chips.push(
            container(
                row![
                    text(code).size(12).color(colors::TEXT_PRIMARY),
                    button(text("✕").size(10))
                        .padding([1, 5])
                        .on_press_maybe(
                            (app.input.layouts.len() > 1)
                                .then_some(Message::RemoveKeyboardLayout(idx))
                        )
                        .style(theme::ghost_button),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([4, 9])
            .style(theme::pill_badge(true)),
        );
    }

    let keyboard_rows = setting_rows(vec![
        setting_row("Aktive Layouts", None, layout_chips),
        setting_row(
            "Layout hinzufügen",
            Some("z. B. de, us, fr"),
            row![
                text_input("de", &app.new_layout_input)
                    .on_input(Message::NewLayoutInputChanged)
                    .on_submit(Message::AddKeyboardLayout)
                    .padding(8)
                    .width(Length::Fixed(140.0))
                    .style(theme::minimal_input),
                button(text("Hinzufügen").size(12))
                    .padding([8, 12])
                    .on_press(Message::AddKeyboardLayout)
                    .style(theme::secondary_button),
            ]
            .spacing(8),
        ),
        setting_row(
            "Tastaturmodell",
            None,
            text_input("pc105", &app.input.model)
                .on_input(Message::KeyboardModelChanged)
                .padding(8)
                .width(Length::Fixed(220.0))
                .style(theme::minimal_input),
        ),
        setting_row(
            "Variante",
            Some("Optional, z. B. nodeadkeys"),
            text_input("Standard", &app.input.variant)
                .on_input(Message::KeyboardVariantChanged)
                .padding(8)
                .width(Length::Fixed(220.0))
                .style(theme::minimal_input),
        ),
    ]);

    let kb_apply = row![
        horizontal_space(),
        button(text("Tastatur anwenden").size(12))
            .padding([8, 16])
            .on_press(Message::ApplyKeyboardSettings)
            .style(theme::primary_button),
    ];

    let pointer_rows = setting_rows(vec![
        setting_row(
            "Zeigergeschwindigkeit",
            None,
            row![
                text(format!("{:.2}", app.input.pointer_speed))
                    .size(13)
                    .color(colors::TEXT_MUTED)
                    .width(Length::Fixed(42.0)),
                slider(-1.0..=1.0, app.input.pointer_speed, Message::PointerSpeedChanged)
                    .step(0.05_f32)
                    .width(Length::Fixed(200.0))
                    .style(theme::minimal_slider),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ),
        setting_row(
            "Natürliches Scrollen",
            Some("Kehrt die Scrollrichtung um"),
            toggler(app.input.natural_scrolling)
                .on_toggle(Message::ToggleNaturalScrolling)
                .style(theme::minimal_toggler),
        ),
    ]);

    let ptr_apply = row![
        horizontal_space(),
        button(text("Maus speichern").size(12))
            .padding([8, 16])
            .on_press(Message::ApplyPointerSettings)
            .style(theme::primary_button),
    ];

    column![
        header,
        section_label("Tastatur"),
        keyboard_rows,
        kb_apply,
        hairline(),
        section_label("Maus & Touchpad"),
        pointer_rows,
        ptr_apply,
    ]
    .spacing(12)
    .into()
}
