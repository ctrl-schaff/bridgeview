use crate::interface::style;
use crate::interface::theme::ApplicationTheme;

use iced::Element;
use iced::widget::button;
use iced::widget::button::Button;

/// Wrapper function for `iced::widget::button` with padding and style applied
pub fn button_primary<'a, Message>(
    content: impl Into<Element<'a, Message, ApplicationTheme>>,
) -> Button<'a, Message, ApplicationTheme> {
    button(content)
        .padding([5, 10])
        .style(style::Button::Primary)
}
