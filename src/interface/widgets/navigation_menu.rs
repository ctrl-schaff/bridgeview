pub use crate::core::sync::Phone;
use crate::interface::application::Message as ApplicationMessage;
use crate::interface::icons::{reload_icon, settings_icon};
use crate::interface::theme::ApplicationTheme;

use iced::widget::{Button, Row, Space};
use iced::widget::{button, container, pick_list};
use iced::{Alignment, Element, Font, Length, Renderer, font};

use std::sync::Arc;

pub const ICONS: Font = Font {
    family: font::Family::Name("icomoon"),
    ..Font::MONOSPACE
};

pub fn navigation_bar<'a: 'static>(
    device_list: Vec<Phone>,
    selected_device: Option<Phone>,
) -> Element<'a, ApplicationMessage, ApplicationTheme, Renderer> {
    let settings_button: Button<'a, ApplicationMessage, ApplicationTheme> =
        Button::<'a, ApplicationMessage, ApplicationTheme>::new(settings_icon())
            .padding([5, 10])
            .on_press(ApplicationMessage::SettingsPressed);

    let reboot_button: Button<'a, ApplicationMessage, ApplicationTheme> =
        Button::<'a, ApplicationMessage, ApplicationTheme>::new(reload_icon())
            .padding([5, 10])
            .on_press(ApplicationMessage::RefreshButtonPressed);

    let row: Row<'a, ApplicationMessage, ApplicationTheme> = match selected_device {
        Some(phone) => Row::<'a, ApplicationMessage, ApplicationTheme>::new()
            .push(pick_list(
                device_list,
                Some(phone),
                ApplicationMessage::DeviceSelected,
            ))
            .push(Space::new().width(Length::Fill).height(Length::Shrink))
            .push(settings_button)
            .push(reboot_button)
            .width(Length::Fill)
            .align_y(Alignment::Center)
            .spacing(10),
        None => Row::<'a, ApplicationMessage, ApplicationTheme>::new()
            .push(Space::new().width(Length::Fill).height(Length::Shrink))
            .push(settings_button)
            .push(reboot_button)
            .width(Length::Fill)
            .align_y(Alignment::Center)
            .spacing(10),
    };
    container(row).width(Length::Fill).padding(10).into()
}
