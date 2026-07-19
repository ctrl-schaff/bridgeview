use iced;
use iced::widget::{Container, Text, Tooltip};
use iced::widget::{container, text, tooltip};

use crate::interface::application::Message as ApplicationMessage;
use crate::interface::theme::ApplicationTheme;

fn symbol_icon(
    unicode: char,
    font_size: u32,
) -> Container<'static, ApplicationMessage, ApplicationTheme> {
    let symbol: Text<'static, ApplicationTheme> = text(unicode.to_string())
        .size(font_size)
        .shaping(text::Shaping::Advanced)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center);

    Container::<'static, ApplicationMessage, ApplicationTheme>::new(symbol)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
}

pub(crate) fn reload_icon() -> Container<'static, ApplicationMessage, ApplicationTheme> {
    let unicode: char = '\u{27F3}'; // Clockwise Gapped Circle Arrow Symbol
    symbol_icon(unicode, 20)
}

pub(crate) fn settings_icon() -> Container<'static, ApplicationMessage, ApplicationTheme> {
    let unicode: char = '\u{2699}'; // Gear Symbol
    symbol_icon(unicode, 20)
}
