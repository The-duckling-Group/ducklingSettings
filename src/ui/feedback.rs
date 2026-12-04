use crate::app::{Message, SettingsApp};
use crate::models::FeedbackCategory;
use crate::theme::{self, colors};
use crate::ui::{hairline, section_header, setting_row, setting_rows};
use iced::widget::{
    button, checkbox, column, horizontal_space, pick_list, row, text, text_input,
};
use iced::{Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = section_header("Feedback", None);

    let rows = setting_rows(vec![
        setting_row(
            "Kategorie",
            None,
            pick_list(
                FeedbackCategory::ALL,
                Some(app.feedback_category),
                Message::FeedbackCategorySelected,
            )
            .width(Length::Fixed(220.0))
            .style(theme::minimal_pick_list),
        ),
        setting_row(
            "System-Diagnose",
            Some("OS-, Kernel- und Hardware-Infos anhängen"),
            checkbox("", app.feedback_include_logs)
                .on_toggle(Message::FeedbackIncludeLogsToggled),
        ),
    ]);

    let form_inputs = column![
        column![
            text("Titel").size(12).color(colors::TEXT_MUTED),
            text_input("Kurze Zusammenfassung...", &app.feedback_title)
                .on_input(Message::FeedbackTitleChanged)
                .padding(10)
                .style(theme::minimal_input),
        ]
        .spacing(6),
        column![
            text("Beschreibung").size(12).color(colors::TEXT_MUTED),
            text_input(
                "Schritte zum Reproduzieren oder Feature-Idee...",
                &app.feedback_description,
            )
            .on_input(Message::FeedbackDescriptionChanged)
            .padding(10)
            .style(theme::minimal_input),
        ]
        .spacing(6),
        row![
            horizontal_space(),
            button(text("Diagnose kopieren").size(12))
                .padding([8, 14])
                .on_press(Message::CopyDiagnosticsBundle)
                .style(theme::secondary_button),
            button(text("GitHub-Issue öffnen").size(12))
                .padding([8, 16])
                .on_press(Message::OpenGithubIssue)
                .style(theme::primary_button),
        ]
        .spacing(10),
    ]
    .spacing(14);

    column![header, rows, hairline(), form_inputs]
        .spacing(14)
        .into()
}
