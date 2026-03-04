use liso::{liso, Line, Color};
use std::fmt::Display;

#[inline]
pub fn assemble_message(user: &str, message: &str, background: Option<Color>) -> Line {
    let foreground = match background {
        Some(Color::White) | Some(Color::Cyan) => Some(Color::Black),
        _ => None
    };

    liso!(bg = background, fg = foreground, format!("<{}> {}", user, message), reset,)
}
