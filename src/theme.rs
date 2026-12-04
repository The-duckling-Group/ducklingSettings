use iced::widget::{button, container, pick_list, slider, text_input, toggler};
use iced::{Border, Color, Theme};

/// 1:1 Minimalist light palette inspired by the reference design.
pub mod colors {
    use iced::Color;

    pub const BG_WHITE: Color = Color::from_rgb(1.0, 1.0, 1.0); // #ffffff
    pub const BG_SURFACE: Color = Color::from_rgb(0.980, 0.980, 0.984); // #fafafa
    pub const BG_PILL: Color = Color::from_rgb(0.949, 0.953, 0.961); // #f2f3f5
    pub const BG_PILL_HOVER: Color = Color::from_rgb(0.918, 0.922, 0.933); // #eaebee
    pub const HAIRLINE: Color = Color::from_rgb(0.918, 0.922, 0.937); // #eaebf0
    pub const BORDER_SUBTLE: Color = Color::from_rgb(0.847, 0.855, 0.875); // #d8dae0

    pub const TEXT_PRIMARY: Color = Color::from_rgb(0.094, 0.094, 0.106); // #18181b
    pub const TEXT_SECONDARY: Color = Color::from_rgb(0.247, 0.247, 0.275); // #3f3f46
    pub const TEXT_MUTED: Color = Color::from_rgb(0.612, 0.639, 0.686); // #9ca3af

    pub const TOGGLE_ON: Color = Color::from_rgb(0.247, 0.247, 0.275); // #3f3f46
    pub const TOGGLE_OFF: Color = Color::from_rgb(0.898, 0.906, 0.922); // #e5e7eb

    pub const ACCENT_DARK: Color = Color::from_rgb(0.094, 0.094, 0.106); // #18181b
    pub const ACCENT_DARK_HOVER: Color = Color::from_rgb(0.180, 0.180, 0.204); // #2e2e34

    pub const DANGER: Color = Color::from_rgb(0.863, 0.149, 0.149); // #dc2626
    pub const SUCCESS: Color = Color::from_rgb(0.086, 0.639, 0.290); // #16a34a
}

pub fn minimalist_theme() -> Theme {
    Theme::custom(
        "ducklingOS Minimal".to_string(),
        iced::theme::Palette {
            background: colors::BG_WHITE,
            text: colors::TEXT_PRIMARY,
            primary: colors::ACCENT_DARK,
            success: colors::SUCCESS,
            danger: colors::DANGER,
        },
    )
}

pub fn sidebar_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(colors::BG_WHITE.into()),
        ..Default::default()
    }
}

pub fn hairline_divider(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(colors::HAIRLINE.into()),
        ..Default::default()
    }
}

pub fn group_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(colors::BG_SURFACE.into()),
        border: Border {
            color: colors::HAIRLINE,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn pill_badge(active: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(
            if active {
                colors::BG_PILL
            } else {
                colors::BG_SURFACE
            }
            .into(),
        ),
        border: Border {
            color: colors::HAIRLINE,
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn banner_error(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.863, 0.149, 0.149, 0.08).into()),
        border: Border {
            color: Color::from_rgba(0.863, 0.149, 0.149, 0.30),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn banner_success(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.086, 0.639, 0.290, 0.08).into()),
        border: Border {
            color: Color::from_rgba(0.086, 0.639, 0.290, 0.30),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn modal_backdrop(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.35).into()),
        ..Default::default()
    }
}

pub fn nav_button(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if selected {
            colors::BG_PILL
        } else if matches!(status, button::Status::Hovered) {
            colors::BG_SURFACE
        } else {
            Color::TRANSPARENT
        };

        button::Style {
            background: Some(bg.into()),
            text_color: if selected {
                colors::TEXT_PRIMARY
            } else {
                colors::TEXT_SECONDARY
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => colors::ACCENT_DARK_HOVER,
        button::Status::Disabled => colors::BG_PILL,
        _ => colors::ACCENT_DARK,
    };
    let text_color = match status {
        button::Status::Disabled => colors::TEXT_MUTED,
        _ => colors::BG_WHITE,
    };

    button::Style {
        background: Some(bg.into()),
        text_color,
        border: Border {
            radius: 8.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn secondary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => colors::BG_PILL_HOVER,
        button::Status::Disabled => colors::BG_SURFACE,
        _ => colors::BG_PILL,
    };

    button::Style {
        background: Some(bg.into()),
        text_color: colors::TEXT_PRIMARY,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn ghost_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => colors::BG_PILL,
        _ => Color::TRANSPARENT,
    };

    button::Style {
        background: Some(bg.into()),
        text_color: colors::TEXT_MUTED,
        border: Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub fn danger_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgba(0.863, 0.149, 0.149, 0.14),
        _ => Color::from_rgba(0.863, 0.149, 0.149, 0.08),
    };

    button::Style {
        background: Some(bg.into()),
        text_color: colors::DANGER,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn wallpaper_tile_button(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let border_color = if selected {
            colors::ACCENT_DARK
        } else if matches!(status, button::Status::Hovered) {
            colors::BORDER_SUBTLE
        } else {
            colors::HAIRLINE
        };

        button::Style {
            background: Some(colors::BG_SURFACE.into()),
            text_color: colors::TEXT_PRIMARY,
            border: Border {
                color: border_color,
                width: if selected { 2.0 } else { 1.0 },
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn minimal_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused => colors::ACCENT_DARK,
        text_input::Status::Hovered => colors::BORDER_SUBTLE,
        _ => colors::HAIRLINE,
    };

    text_input::Style {
        background: colors::BG_PILL.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 8.0.into(),
        },
        icon: colors::TEXT_MUTED,
        placeholder: colors::TEXT_MUTED,
        value: colors::TEXT_PRIMARY,
        selection: Color::from_rgba(0.094, 0.094, 0.106, 0.15),
    }
}

pub fn minimal_slider(_theme: &Theme, _status: slider::Status) -> slider::Style {
    slider::Style {
        rail: slider::Rail {
            backgrounds: (colors::TOGGLE_ON.into(), colors::TOGGLE_OFF.into()),
            width: 4.0,
            border: Border {
                radius: 2.0.into(),
                ..Default::default()
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 7.0 },
            background: colors::BG_WHITE.into(),
            border_width: 1.5,
            border_color: colors::BORDER_SUBTLE,
        },
    }
}

pub fn minimal_toggler(_theme: &Theme, status: toggler::Status) -> toggler::Style {
    let is_toggled = matches!(
        status,
        toggler::Status::Active { is_toggled: true }
            | toggler::Status::Hovered { is_toggled: true }
    );

    toggler::Style {
        background: if is_toggled {
            colors::TOGGLE_ON
        } else {
            colors::TOGGLE_OFF
        },
        background_border_width: 0.0,
        background_border_color: Color::TRANSPARENT,
        foreground: colors::BG_WHITE,
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
    }
}

pub fn minimal_pick_list(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let bg = match status {
        pick_list::Status::Opened | pick_list::Status::Hovered => colors::BG_PILL_HOVER,
        _ => colors::BG_PILL,
    };

    pick_list::Style {
        text_color: colors::TEXT_PRIMARY,
        placeholder_color: colors::TEXT_MUTED,
        handle_color: colors::TEXT_SECONDARY,
        background: bg.into(),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 8.0.into(),
        },
    }
}
