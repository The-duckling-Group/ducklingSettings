use crate::app::{Message, SettingsApp};
use crate::models::FeedbackCategory;
use crate::theme::{self, colors};
use crate::ui::{card, section_header};
use iced::widget::{
    button, checkbox, column, horizontal_space, pick_list, row, text, text_input,
};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = section_header(
        "Feedback",
        "Bug-Reports & Feature-Wünsche direkt an the-duckling-group/ducklingOS melden",
    );

    let form_card = card(
        column![
            row![
                text("Kategorie").size(14).color(colors::TEXT_PLATINUM),
                horizontal_space(),
                pick_list(
                    FeedbackCategory::ALL,
                    Some(app.feedback_category),
                    Message::FeedbackCategorySelected
                )
                .width(Length::Fixed(240.0))
                .style(theme::obsidian_pick_list),
            ]
            .align_y(Alignment::Center),
            column![
                text("Titel").size(13).color(colors::MUTED_VIOLET_GRAY),
                text_input("Kurze Zusammenfassung...", &app.feedback_title)
                    .on_input(Message::FeedbackTitleChanged)
                    .padding(10)
                    .style(theme::obsidian_input),
            ]
            .spacing(6),
            column![
                text("Beschreibung")
                    .size(13)
                    .color(colors::MUTED_VIOLET_GRAY),
                text_input(
                    "Schritte zum Reproduzieren oder Feature-Idee...",
                    &app.feedback_description
                )
                .on_input(Message::FeedbackDescriptionChanged)
                .padding(10)
                .style(theme::obsidian_input),
            ]
            .spacing(6),
            checkbox("System-Diagnose-Infos anhängen", app.feedback_include_logs)
                .on_toggle(Message::FeedbackIncludeLogsToggled),
            row![
                horizontal_space(),
                button(text("Diagnose-Bundle kopieren"))
                    .padding([10, 16])
                    .on_press(Message::CopyDiagnosticsBundle)
                    .style(theme::secondary_button),
                button(text("GitHub-Issue öffnen"))
                    .padding([10, 16])
                    .on_press(Message::OpenGithubIssue)
                    .style(theme::primary_button),
            ]
            .spacing(10),
        ]
        .spacing(14),
    );

    column![header, form_card].spacing(18).into()
}
