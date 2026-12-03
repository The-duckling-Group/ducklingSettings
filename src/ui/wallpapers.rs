use crate::app::{Message, SettingsApp};
use crate::models::{ColorSchemeMode, WallpaperEntry};
use crate::theme::{self, colors};
use crate::ui::{card, section_header};
use iced::widget::{
    button, column, container, horizontal_space, image, row, text, toggler,
};
use iced::{Alignment, ContentFit, Element, Length};
use std::collections::BTreeMap;

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let header = row![
        section_header(
            "Wallpapers & Design",
            "Obsidian-Farbschema, KDE-Design & ducklingOS Wallpaper-Packs"
        ),
        horizontal_space(),
        button(text(if app.busy {
            "Synchronisiere..."
        } else {
            "Nach neuen Wallpapers suchen"
        }))
        .padding([10, 16])
        .on_press_maybe((!app.busy).then_some(Message::SyncWallpapers))
        .style(theme::primary_button),
    ]
    .align_y(Alignment::Center);

    let is_dark = app.color_scheme == ColorSchemeMode::Dark;
    let theme_card = card(
        row![
            column![
                text("System-Erscheinungsbild")
                    .size(16)
                    .color(colors::TEXT_PLATINUM),
                text(format!(
                    "Aktives KDE-Farbschema: {}",
                    app.color_scheme.kde_scheme_name()
                ))
                .size(13)
                .color(colors::MUTED_VIOLET_GRAY),
            ]
            .spacing(4),
            horizontal_space(),
            text("Light").size(13).color(colors::MUTED_VIOLET_GRAY),
            toggler(is_dark)
                .on_toggle(Message::ToggleColorScheme)
                .style(theme::obsidian_toggler),
            text("Dark").size(13).color(colors::ACCENT_YELLOW),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    );

    let mut content = column![header, theme_card].spacing(18);

    if app.wallpapers.is_empty() {
        content = content.push(card(
            column![
                text("Keine Wallpapers gefunden")
                    .size(16)
                    .color(colors::TEXT_PLATINUM),
                text("Lege Bilder unter /usr/share/wallpapers/ducklingOS/<PACKNAME>/ ab oder klicke auf „Nach neuen Wallpapers suchen“.")
                    .size(13)
                    .color(colors::MUTED_VIOLET_GRAY),
                button(text("Neu laden"))
                    .padding([8, 14])
                    .on_press(Message::RefreshWallpapers)
                    .style(theme::secondary_button),
            ]
            .spacing(10),
        ));
        return content.into();
    }

    let mut grouped: BTreeMap<&str, Vec<&WallpaperEntry>> = BTreeMap::new();
    for wp in &app.wallpapers {
        grouped.entry(wp.pack.as_str()).or_default().push(wp);
    }

    for (pack_name, items) in grouped {
        let mut grid = column![].spacing(12);
        for chunk in items.chunks(3) {
            let mut row_items = row![].spacing(12);
            for wp in chunk {
                let selected = app.selected_wallpaper.as_ref() == Some(&wp.path);
                let preview: Element<'_, Message> = if let Some(handle) = &wp.thumbnail {
                    image(handle.clone())
                        .width(Length::Fill)
                        .height(Length::Fixed(120.0))
                        .content_fit(ContentFit::Cover)
                        .into()
                } else {
                    container(text("Vorschau nicht verfügbar").size(12).color(colors::MUTED_VIOLET_GRAY))
                        .width(Length::Fill)
                        .height(Length::Fixed(120.0))
                        .center_x(Length::Fill)
                        .center_y(Length::Fill)
                        .into()
                };

                let tile = button(
                    column![
                        preview,
                        text(&wp.name).size(13).color(if selected {
                            colors::ACCENT_YELLOW
                        } else {
                            colors::TEXT_PLATINUM
                        }),
                    ]
                    .spacing(8),
                )
                .width(Length::FillPortion(1))
                .padding(10)
                .on_press(Message::ApplyWallpaper(wp.path.clone()))
                .style(theme::wallpaper_tile_button(selected));

                row_items = row_items.push(tile);
            }
            for _ in chunk.len()..3 {
                row_items = row_items.push(horizontal_space().width(Length::FillPortion(1)));
            }
            grid = grid.push(row_items);
        }

        content = content.push(card(
            column![
                row![
                    text(format!("Pack: {}", pack_name))
                        .size(16)
                        .color(colors::HEADER_LAVENDER),
                    horizontal_space(),
                    text(format!("{} Bilder", items.len()))
                        .size(12)
                        .color(colors::MUTED_VIOLET_GRAY),
                ]
                .align_y(Alignment::Center),
                grid
            ]
            .spacing(12),
        ));
    }

    content.into()
}
