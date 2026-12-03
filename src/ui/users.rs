use crate::app::{Message, SettingsApp};
use crate::theme::{self, colors};
use crate::ui::{card, key_value_row, section_header};
use iced::widget::{
    button, column, container, horizontal_space, image, row, text, text_input, toggler,
};
use iced::{Alignment, ContentFit, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = row![
        section_header(
            "Benutzer & Konto",
            "Profil, Hostname, Passwort & SDDM Autologin"
        ),
        horizontal_space(),
        button(text("Aktualisieren"))
            .padding([8, 14])
            .on_press(Message::RefreshUser)
            .style(theme::secondary_button),
    ]
    .align_y(Alignment::Center);

    let avatar_widget: Element<'_, Message> = if let Some(handle) = &app.user.avatar_handle {
        image(handle.clone())
            .width(Length::Fixed(64.0))
            .height(Length::Fixed(64.0))
            .content_fit(ContentFit::Cover)
            .into()
    } else {
        container(text("👤").size(28))
            .width(Length::Fixed(64.0))
            .height(Length::Fixed(64.0))
            .center_x(Length::Fixed(64.0))
            .center_y(Length::Fixed(64.0))
            .style(theme::elevated_container)
            .into()
    };

    let profile_card = card(
        column![
            row![
                avatar_widget,
                column![
                    text(&app.user.username)
                        .size(18)
                        .color(colors::ACCENT_YELLOW),
                    text(format!("Hostname: {}", app.user.hostname))
                        .size(13)
                        .color(colors::MUTED_VIOLET_GRAY),
                ]
                .spacing(4),
            ]
            .spacing(14)
            .align_y(Alignment::Center),
            key_value_row("Benutzerkonto", app.user.username.clone()),
            row![
                text_input("Pfad zum Profilbild (.png/.jpg)", &app.avatar_input)
                    .on_input(Message::AvatarInputChanged)
                    .padding(10)
                    .style(theme::obsidian_input),
                button(text("Profilbild setzen"))
                    .padding([10, 14])
                    .on_press(Message::SaveAvatar)
                    .style(theme::secondary_button),
            ]
            .spacing(10),
            row![
                text_input("Neuer Hostname", &app.hostname_input)
                    .on_input(Message::HostnameInputChanged)
                    .padding(10)
                    .style(theme::obsidian_input),
                button(text("Hostname speichern"))
                    .padding([10, 14])
                    .on_press(Message::SaveHostname)
                    .style(theme::primary_button),
            ]
            .spacing(10),
        ]
        .spacing(12),
    );

    let security_card = card(
        column![
            text("Sicherheit & Anmeldung")
                .size(16)
                .color(colors::HEADER_LAVENDER),
            row![
                column![
                    text("Automatisches Anmelden (SDDM Autologin)")
                        .size(14)
                        .color(colors::TEXT_PLATINUM),
                    text("Meldet den aktuellen Benutzer beim Systemstart automatisch an.")
                        .size(12)
                        .color(colors::MUTED_VIOLET_GRAY),
                ]
                .spacing(2),
                horizontal_space(),
                toggler(app.user.autologin_enabled)
                    .on_toggle(Message::ToggleAutologin)
                    .style(theme::obsidian_toggler),
            ]
            .align_y(Alignment::Center),
            text("Passwort ändern")
                .size(14)
                .color(colors::TEXT_PLATINUM),
            row![
                text_input("Neues Passwort", &app.password_input)
                    .secure(true)
                    .on_input(Message::PasswordInputChanged)
                    .padding(10)
                    .style(theme::obsidian_input),
                text_input("Passwort bestätigen", &app.password_confirm)
                    .secure(true)
                    .on_input(Message::PasswordConfirmChanged)
                    .padding(10)
                    .style(theme::obsidian_input),
                button(text("Passwort ändern"))
                    .padding([10, 16])
                    .on_press(Message::ChangePassword)
                    .style(theme::primary_button),
            ]
            .spacing(10),
        ]
        .spacing(12),
    );

    column![header, profile_card, security_card]
        .spacing(18)
        .into()
}
