use iced::widget::{button, container, pick_list, slider, text_input, toggler};
use iced::{Border, Color, Shadow, Theme, Vector};

/// Obsidian color palette for ducklingOS.
pub mod colors {
    use iced::Color;

    pub const BG_DEEP_VIOLET: Color = Color::from_rgb(0.086, 0.043, 0.141); // #160b24
    pub const BG_SIDEBAR: Color = Color::from_rgb(0.067, 0.031, 0.114); // #11081d
    pub const BG_CARD: Color = Color::from_rgb(0.122, 0.067, 0.196); // #1f1132
    pub const BG_ELEVATED: Color = Color::from_rgb(0.165, 0.094, 0.259); // #2a1842
    pub const SURFACE_DARK_VIOLET: Color = Color::from_rgb(0.227, 0.133, 0.329); // #3a2254
    pub const BORDER_SUBTLE: Color = Color::from_rgb(0.298, 0.184, 0.431); // #4c2f6e

    pub const ACCENT_YELLOW: Color = Color::from_rgb(0.961, 0.878, 0.259); // #f5e042
    pub const ACCENT_YELLOW_HOVER: Color = Color::from_rgb(0.980, 0.914, 0.420);
    pub const HEADER_LAVENDER: Color = Color::from_rgb(0.655, 0.545, 0.980); // #a78bfa
    pub const MUTED_VIOLET_GRAY: Color = Color::from_rgb(0.494, 0.424, 0.600); // #7e6c99
    pub const TEXT_PLATINUM: Color = Color::from_rgb(0.886, 0.910, 0.941); // #e2e8f0

    pub const DANGER: Color = Color::from_rgb(0.973, 0.443, 0.443); // #f87171
    pub const SUCCESS: Color = Color::from_rgb(0.290, 0.871, 0.502); // #4ade80
}

/// Build the custom `iced::Theme` matching the Obsidian palette.
pub fn obsidian_theme() -> Theme {
    Theme::custom(
        "ducklingOS Obsidian".to_string(),
        iced::theme::Palette {
            background: colors::BG_DEEP_VIOLET,
            text: colors::TEXT_PLATINUM,
            primary: colors::ACCENT_YELLOW,
            success: colors::SUCCESS,
            danger: colors::DANGER,
        },
    )
}

pub fn sidebar_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(colors::BG_SIDEBAR.into()),
        border: Border {
            color: colors::BORDER_SUBTLE,
            width: 0.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn card_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(colors::BG_CARD.into()),
        border: Border {
            color: colors::BORDER_SUBTLE,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
        ..Default::default()
    }
}

pub fn elevated_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(colors::BG_ELEVATED.into()),
        border: Border {
            color: colors::BORDER_SUBTLE,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn badge_container(active: bool) -> impl Fn(&Theme) -> container::Style {
    move |_theme| container::Style {
        background: Some(
            if active {
                Color::from_rgba(0.961, 0.878, 0.259, 0.16)
            } else {
                colors::SURFACE_DARK_VIOLET
            }
            .into(),
        ),
        border: Border {
            color: if active {
                colors::ACCENT_YELLOW
            } else {
                colors::BORDER_SUBTLE
            },
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn banner_error(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.973, 0.443, 0.443, 0.14).into()),
        border: Border {
            color: colors::DANGER,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn banner_success(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.290, 0.871, 0.502, 0.14).into()),
        border: Border {
            color: colors::SUCCESS,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn modal_backdrop(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Color::from_rgba(0.04, 0.02, 0.08, 0.82).into()),
        ..Default::default()
    }
}

pub fn nav_button(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if selected {
            colors::SURFACE_DARK_VIOLET
        } else if matches!(status, button::Status::Hovered) {
            colors::BG_ELEVATED
        } else {
            Color::TRANSPARENT
        };

        button::Style {
            background: Some(bg.into()),
            text_color: if selected {
                colors::ACCENT_YELLOW
            } else {
                colors::TEXT_PLATINUM
            },
            border: Border {
                color: if selected {
                    colors::ACCENT_YELLOW
                } else {
                    Color::TRANSPARENT
                },
                width: if selected { 1.0 } else { 0.0 },
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => colors::ACCENT_YELLOW_HOVER,
        button::Status::Disabled => colors::SURFACE_DARK_VIOLET,
        _ => colors::ACCENT_YELLOW,
    };
    let text_color = match status {
        button::Status::Disabled => colors::MUTED_VIOLET_GRAY,
        _ => colors::BG_DEEP_VIOLET,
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
        button::Status::Hovered => colors::BG_ELEVATED,
        button::Status::Disabled => colors::BG_CARD,
        _ => colors::SURFACE_DARK_VIOLET,
    };

    button::Style {
        background: Some(bg.into()),
        text_color: colors::TEXT_PLATINUM,
        border: Border {
            color: colors::BORDER_SUBTLE,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn danger_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgba(0.973, 0.443, 0.443, 0.28),
        _ => Color::from_rgba(0.973, 0.443, 0.443, 0.16),
    };

    button::Style {
        background: Some(bg.into()),
        text_color: colors::DANGER,
        border: Border {
            color: colors::DANGER,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn wallpaper_tile_button(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let border_color = if selected {
            colors::ACCENT_YELLOW
        } else if matches!(status, button::Status::Hovered) {
            colors::HEADER_LAVENDER
        } else {
            colors::BORDER_SUBTLE
        };

        button::Style {
            background: Some(colors::BG_ELEVATED.into()),
            text_color: colors::TEXT_PLATINUM,
            border: Border {
                color: border_color,
                width: if selected { 2.5 } else { 1.0 },
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn obsidian_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused => colors::ACCENT_YELLOW,
        text_input::Status::Hovered => colors::HEADER_LAVENDER,
        _ => colors::BORDER_SUBTLE,
    };

    text_input::Style {
        background: colors::BG_DEEP_VIOLET.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 8.0.into(),
        },
        icon: colors::MUTED_VIOLET_GRAY,
        placeholder: colors::MUTED_VIOLET_GRAY,
        value: colors::TEXT_PLATINUM,
        selection: Color::from_rgba(0.961, 0.878, 0.259, 0.30),
    }
}

pub fn obsidian_slider(_theme: &Theme, _status: slider::Status) -> slider::Style {
    slider::Style {
        rail: slider::Rail {
            backgrounds: (colors::ACCENT_YELLOW.into(), colors::SURFACE_DARK_VIOLET.into()),
            width: 6.0,
            border: Border {
                radius: 3.0.into(),
                ..Default::default()
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 8.0 },
            background: colors::ACCENT_YELLOW.into(),
            border_width: 2.0,
            border_color: colors::BG_DEEP_VIOLET,
        },
    }
}

pub fn obsidian_toggler(_theme: &Theme, status: toggler::Status) -> toggler::Style {
    let is_toggled = matches!(
        status,
        toggler::Status::Active { is_toggled: true }
            | toggler::Status::Hovered { is_toggled: true }
    );

    toggler::Style {
        background: if is_toggled {
            colors::ACCENT_YELLOW
        } else {
            colors::SURFACE_DARK_VIOLET
        },
        background_border_width: 1.0,
        background_border_color: if is_toggled {
            colors::ACCENT_YELLOW
        } else {
            colors::BORDER_SUBTLE
        },
        foreground: if is_toggled {
            colors::BG_DEEP_VIOLET
        } else {
            colors::TEXT_PLATINUM
        },
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
    }
}

pub fn obsidian_pick_list(_theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let border_color = match status {
        pick_list::Status::Opened | pick_list::Status::Hovered => colors::ACCENT_YELLOW,
        _ => colors::BORDER_SUBTLE,
    };

    pick_list::Style {
        text_color: colors::TEXT_PLATINUM,
        placeholder_color: colors::MUTED_VIOLET_GRAY,
        handle_color: colors::HEADER_LAVENDER,
        background: colors::BG_DEEP_VIOLET.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 8.0.into(),
        },
    }
}
