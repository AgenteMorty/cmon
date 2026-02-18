use ratatui::style::Color;

fn truecolor_supported() -> bool {
    matches!(
        std::env::var("COLORTERM").as_deref(),
        Ok("truecolor") | Ok("24bit")
    )
}

// Catppuccin Mocha palette with 256-color fallbacks
pub fn base() -> Color {
    if truecolor_supported() { Color::Rgb(30, 30, 46) } else { Color::Indexed(234) }
}
pub fn mantle() -> Color {
    if truecolor_supported() { Color::Rgb(24, 24, 37) } else { Color::Indexed(233) }
}
pub fn text() -> Color {
    if truecolor_supported() { Color::Rgb(205, 214, 244) } else { Color::Indexed(189) }
}
pub fn subtext0() -> Color {
    if truecolor_supported() { Color::Rgb(166, 173, 200) } else { Color::Indexed(146) }
}
pub fn surface0() -> Color {
    if truecolor_supported() { Color::Rgb(49, 50, 68) } else { Color::Indexed(237) }
}
pub fn surface1() -> Color {
    if truecolor_supported() { Color::Rgb(69, 71, 90) } else { Color::Indexed(239) }
}
pub fn overlay0() -> Color {
    if truecolor_supported() { Color::Rgb(108, 112, 134) } else { Color::Indexed(243) }
}
pub fn blue() -> Color {
    if truecolor_supported() { Color::Rgb(137, 180, 250) } else { Color::Indexed(111) }
}
pub fn green() -> Color {
    if truecolor_supported() { Color::Rgb(166, 227, 161) } else { Color::Indexed(114) }
}
pub fn peach() -> Color {
    if truecolor_supported() { Color::Rgb(250, 179, 135) } else { Color::Indexed(216) }
}
pub fn red() -> Color {
    if truecolor_supported() { Color::Rgb(243, 139, 168) } else { Color::Indexed(210) }
}
pub fn mauve() -> Color {
    if truecolor_supported() { Color::Rgb(203, 166, 247) } else { Color::Indexed(183) }
}
pub fn yellow() -> Color {
    if truecolor_supported() { Color::Rgb(249, 226, 175) } else { Color::Indexed(223) }
}
pub fn teal() -> Color {
    if truecolor_supported() { Color::Rgb(148, 226, 213) } else { Color::Indexed(116) }
}
pub fn lavender() -> Color {
    if truecolor_supported() { Color::Rgb(180, 190, 254) } else { Color::Indexed(147) }
}
