use crate::app::{Message, SettingsApp};
use crate::models::{ColorSchemeMode, WallpaperEntry};
use crate::theme::{self, colors};
use crate::ui::{group_box, section_header, section_label, setting_row, setting_rows};
use iced::widget::{
    button, column, container, horizontal_space, image, row, text, toggler,
};
use iced::{Alignment, ContentFit, Element, Length};
use std::collections::BTreeMap;

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let sync_btn = button(
        text(if app.busy {
            "Synchronisiere..."
        } else {
            "Nach neuen Wallpapers suchen"
        })
        .size(12),
    )
    .padding([7, 14])
    .on_press_maybe((!app.busy).then_some(Message::SyncWallpapers))
    .style(theme::secondary_button);

    let header = section_header("Wallpapers & Design", Some(sync_btn.into()));

    let is_dark = app.color_scheme == ColorSchemeMode::Dark;
    let appearance_rows = setting_rows(vec![setting_row(
        "Dunkles Erscheinungsbild",
        Some(app.color_scheme.kde_scheme_name()),
        row![
            text(if is_dark { "Dark" } else { "Light" })
                .size(13)
                .color(colors::TEXT_MUTED),
            toggler(is_dark)
                .on_toggle(Message::ToggleColorScheme)
                .style(theme::minimal_toggler),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )]);

    let mut content = column![header, appearance_rows].spacing(20);

    if app.wallpapers.is_empty() {
        content = content.push(group_box(setting_row(
            "Keine Wallpapers gefunden",
            Some("/usr/share/wallpapers/ducklingOS/<PACKNAME>/"),
            button(text("Neu laden").size(12))
                .padding([7, 14])
                .on_press(Message::RefreshWallpapers)
                .style(theme::secondary_button),
        )));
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
                        .height(Length::Fixed(110.0))
                        .content_fit(ContentFit::Cover)
                        .into()
                } else {
                    container(
                        text("Keine Vorschau")
                            .size(11)
                            .color(colors::TEXT_MUTED),
                    )
                    .width(Length::Fill)
                    .height(Length::Fixed(110.0))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .into()
                };

                let tile = button(
                    column![
                        preview,
                        text(&wp.name).size(12).color(if selected {
                            colors::TEXT_PRIMARY
                        } else {
                            colors::TEXT_SECONDARY
                        }),
                    ]
                    .spacing(6),
                )
                .width(Length::FillPortion(1))
                .padding(8)
                .on_press(Message::ApplyWallpaper(wp.path.clone()))
                .style(theme::wallpaper_tile_button(selected));

                row_items = row_items.push(tile);
            }
            for _ in chunk.len()..3 {
                row_items = row_items.push(horizontal_space().width(Length::FillPortion(1)));
            }
            grid = grid.push(row_items);
        }

        content = content.push(
            column![
                row![
                    section_label(pack_name),
                    horizontal_space(),
                    text(format!("{} Bilder", items.len()))
                        .size(11)
                        .color(colors::TEXT_MUTED),
                ]
                .align_y(Alignment::Center),
                grid
            ]
            .spacing(10),
        );
    }

    content.into()
}
