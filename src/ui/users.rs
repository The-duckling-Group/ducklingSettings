use crate::app::{Message, SettingsApp};
use crate::models::Section;
use crate::theme::{self, colors};
use crate::ui::{
    hairline, icons, key_value_row, section_header, section_label, setting_row, setting_rows,
};
use iced::widget::{
    button, column, container, image, row, text, text_input, toggler,
};
use iced::{Alignment, ContentFit, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let refresh_btn = button(text("Aktualisieren").size(12))
        .padding([7, 14])
        .on_press(Message::RefreshUser)
        .style(theme::secondary_button);

    let header = section_header("Benutzer & Konto", Some(refresh_btn.into()));

    let avatar_widget: Element<'_, Message> = if let Some(handle) = &app.user.avatar_handle {
        image(handle.clone())
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(48.0))
            .content_fit(ContentFit::Cover)
            .into()
    } else {
        container(icons::section_icon(Section::Users, colors::TEXT_SECONDARY))
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(48.0))
            .center_x(Length::Fixed(48.0))
            .center_y(Length::Fixed(48.0))
            .style(theme::group_container)
            .into()
    };

    let identity_header = row![
        avatar_widget,
        column![
            text(&app.user.username)
                .size(15)
                .color(colors::TEXT_PRIMARY),
            text(&app.user.hostname).size(13).color(colors::TEXT_MUTED),
        ]
        .spacing(2),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let profile_rows = setting_rows(vec![
        key_value_row("Benutzername", app.user.username.clone()),
        setting_row(
            "Hostname",
            None,
            row![
                text_input("ducklingOS", &app.hostname_input)
                    .on_input(Message::HostnameInputChanged)
                    .padding(8)
                    .width(Length::Fixed(190.0))
                    .style(theme::minimal_input),
                button(text("Speichern").size(12))
                    .padding([8, 12])
                    .on_press(Message::SaveHostname)
                    .style(theme::secondary_button),
            ]
            .spacing(8),
        ),
        setting_row(
            "Profilbild",
            Some("Pfad zu .png oder .jpg"),
            row![
                text_input("/pfad/zum/bild.png", &app.avatar_input)
                    .on_input(Message::AvatarInputChanged)
                    .padding(8)
                    .width(Length::Fixed(190.0))
                    .style(theme::minimal_input),
                button(text("Setzen").size(12))
                    .padding([8, 12])
                    .on_press(Message::SaveAvatar)
                    .style(theme::secondary_button),
            ]
            .spacing(8),
        ),
    ]);

    let security_rows = setting_rows(vec![
        setting_row(
            "Automatisches Anmelden",
            Some("SDDM Autologin beim Systemstart"),
            toggler(app.user.autologin_enabled)
                .on_toggle(Message::ToggleAutologin)
                .style(theme::minimal_toggler),
        ),
        setting_row(
            "Passwort ändern",
            None,
            row![
                text_input("Neu", &app.password_input)
                    .secure(true)
                    .on_input(Message::PasswordInputChanged)
                    .padding(8)
                    .width(Length::Fixed(125.0))
                    .style(theme::minimal_input),
                text_input("Bestätigen", &app.password_confirm)
                    .secure(true)
                    .on_input(Message::PasswordConfirmChanged)
                    .padding(8)
                    .width(Length::Fixed(125.0))
                    .style(theme::minimal_input),
                button(text("Ändern").size(12))
                    .padding([8, 14])
                    .on_press(Message::ChangePassword)
                    .style(theme::primary_button),
            ]
            .spacing(8),
        ),
    ]);

    column![
        header,
        identity_header,
        profile_rows,
        hairline(),
        section_label("Sicherheit & Anmeldung"),
        security_rows,
    ]
    .spacing(12)
    .into()
}
