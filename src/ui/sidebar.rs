use crate::app::{Message, SettingsApp};
use crate::models::Section;
use crate::theme::{self, colors};
use crate::ui::icons;
use iced::font::{self, Font};
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Element, Length};

pub fn view(app: &SettingsApp) -> Element<'_, Message> {
    let title = container(
        text("ducklingOS Settings")
            .size(16)
            .font(Font {
                weight: font::Weight::Bold,
                ..Font::DEFAULT
            })
            .color(colors::TEXT_PRIMARY),
    )
    .padding([4, 12]);

    let mut nav = column![title].spacing(4);

    for section in Section::ALL {
        let selected = app.active_section == section;
        let icon_color = if selected {
            colors::TEXT_PRIMARY
        } else {
            colors::TEXT_MUTED
        };

        let btn = button(
            row![
                icons::section_icon(section, icon_color),
                text(section.label()).size(13),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([10, 12])
        .on_press(Message::SelectSection(section))
        .style(theme::nav_button(selected));

        nav = nav.push(btn);
    }

    container(nav)
        .width(Length::Fixed(220.0))
        .height(Length::Fill)
        .padding([20, 14])
        .style(theme::sidebar_container)
        .into()
}
