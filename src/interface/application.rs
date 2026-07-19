use crate::core::adb;
use crate::core::sync::{Phone, get_devices_list};

#[cfg(feature = "img")]
use crate::interface::theme::{ApplicationTheme, OS_COLOR_SCHEME};

use crate::interface::views::settings::{Message as SettingsMessage, Settings as SettingsView};
use crate::interface::widgets::navigation_menu::navigation_bar;

#[cfg(feature = "img")]
use iced::window::icon;

#[cfg(feature = "img")]
use image::ImageFormat;

use iced::widget::column;
use iced::{Alignment, Element, Length, Settings, Task, window::Settings as Window};
use iced::{Subscription, event, keyboard};

use log;

#[derive(Default, Debug, Clone)]
enum View {
    #[default]
    Settings,
}

#[derive(Default)]
pub struct BackupApplication {
    view: View,
    settings_view: SettingsView,
    devices_list: Vec<Phone>,
    /// index of `devices_list`
    selected_device: Option<Phone>,
    adb_satisfied: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    /// Navigation Panel
    SettingsPressed,
    DeviceSelected(Phone),
    SettingsAction(SettingsMessage),
    RefreshButtonPressed,
    RebootButtonPressed,
    LoadDevices(Vec<Phone>),
    Nothing,
}

impl BackupApplication {
    #[allow(
        clippy::unused_self,
        reason = "required by iced's Application trait interface"
    )]
    fn title(&self) -> String {
        let name = "bridgeview";
        name.to_string()
    }

    fn new() -> Self {
        Task::perform(get_devices_list(), Message::LoadDevices);
        Self::default()
    }

    #[allow(
        clippy::unused_self,
        reason = "required by iced's Application trait interface"
    )]
    fn subscription(&self) -> Subscription<Message> {
        event::listen_with(|event, _status, _env| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Character(c),
                modifiers,
                ..
            }) if modifiers.control() && modifiers.shift() => match c.as_str() {
                "5" => Some(Message::RefreshButtonPressed),
                "s" => Some(Message::SettingsPressed),
                _ => None,
            },
            _ => None,
        })
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Root GUI update orchestrates many flows"
    )]
    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::LoadDevices(devices_list) => {
                log::debug!("UPDATE - LoadDevices");
                self.selected_device = match &self.selected_device {
                    Some(s_device) => {
                        // Try to reload last selected phone
                        devices_list
                            .iter()
                            .find(|phone| {
                                phone.adb_serial_identifier == s_device.adb_serial_identifier
                            })
                            .cloned()
                    }
                    None => devices_list.first().cloned(),
                };
                self.devices_list = devices_list;

                #[expect(unused_must_use, reason = "side-effect")]
                {
                    self.update(Message::SettingsAction(SettingsMessage::LoadDeviceSettings));
                }
                Task::none()
            }
            Message::SettingsPressed => {
                log::debug!("UPDATE - SettingsPressed");
                self.view = View::Settings;
                Task::none()
            }
            Message::RefreshButtonPressed => {
                log::debug!("UPDATE - RefreshButtonPressed");
                Task::perform(get_devices_list(), Message::LoadDevices)
            }
            Message::RebootButtonPressed => {
                log::debug!("UPDATE - RebootButtonPressed");
                let serial = match &self.selected_device {
                    Some(d) => d.adb_serial_identifier.clone(),
                    _ => String::default(),
                };
                self.selected_device = None;
                self.devices_list = vec![];
                Task::perform(
                    async { adb::AdbCommand::new().shell(serial).reboot() },
                    |_| Message::Nothing,
                )
            }
            Message::SettingsAction(msg) => {
                log::debug!("UPDATE - SettingsAction");
                self.settings_view
                    .update(&self.selected_device.clone().unwrap_or_default(), msg)
                    .map(Message::SettingsAction)
            }
            Message::DeviceSelected(s_device) => {
                log::debug!("UPDATE - DeviceSelected");
                self.selected_device = Some(s_device.clone());
                log::info!(
                    "{:-^65}\nANDROID_SDK: {} | DEVICE: {}\n{:-^65}",
                    "-",
                    s_device.android_sdk,
                    s_device.model,
                    "-"
                );

                #[expect(unused_must_use, reason = "side-effects")]
                {
                    self.update(Message::SettingsAction(SettingsMessage::LoadDeviceSettings));
                }
                Task::none()
            }
            Message::Nothing => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, Message, ApplicationTheme> {
        let navigation_container: Element<'static, Message, ApplicationTheme> =
            navigation_bar(self.devices_list.clone(), self.selected_device.clone());

        let selected_device = self.selected_device.clone().unwrap_or_default();
        let main_container = match self.view {
            View::Settings => self
                .settings_view
                .view(&selected_device)
                .map(Message::SettingsAction),
        };

        column![navigation_container, main_container]
            .width(Length::Fill)
            .align_x(Alignment::Center)
            .into()
    }

    fn theme(&self) -> ApplicationTheme {
        self.settings_view.general.theme
    }
}

impl BackupApplication {
    pub fn start() -> iced::Result {
        #[cfg(feature = "img")]
        let logo: &[u8] = match *OS_COLOR_SCHEME {
            // remember to keep `Unspecified` in sync with `src/core/theme`
            dark_light::Mode::Dark | dark_light::Mode::Unspecified => {
                include_bytes!("../../resources/assets/logo-dark.png")
            }
            dark_light::Mode::Light => {
                include_bytes!("../../resources/assets/logo-light.png")
            }
        };

        iced::application(
            BackupApplication::new,
            BackupApplication::update,
            BackupApplication::view,
        )
        .title(BackupApplication::title)
        .theme(BackupApplication::theme)
        .subscription(BackupApplication::subscription)
        .font(include_bytes!("../../resources/assets/icons.ttf"))
        .settings(Settings {
            id: Some(String::from("bridgeview-application")),
            default_text_size: iced::Pixels(16.0),
            // HACK: avoid glyph clipping on some systems. Details:
            // https://github.com/Universal-Debloater-Alliance/universal-android-debloater-next-generation/pull/1337
            // #[cfg(target_os = "linux")]
            // default_font: iced::Font {
            //     family: iced::font::Family::Name("Adwaita Sans"),
            //     ..Default::default()
            // },
            ..Settings::default()
        })
        .window(Window {
            size: iced::Size {
                width: 950.0,
                height: 700.0,
            },
            resizable: true,
            decorations: true,
            #[cfg(feature = "img")]
            icon: icon::from_file_data(logo, Some(ImageFormat::Png)).ok(),
            ..iced::window::Settings::default()
        })
        .run()
    }
}
