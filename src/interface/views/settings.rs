use crate::core::{
    config::{BackupSettings, Config, DeviceSettings, GeneralSettings},
    save::list_available_backups,
    sync::{Phone, supports_multi_user},
    utils::{Error, NAME, generate_backup_name},
};
use crate::interface::theme::ApplicationTheme;
use crate::interface::{style, widgets::modal::Modal};
use iced::widget::{Container, Space};
use iced::widget::{button, checkbox, column, container, radio, row, scrollable, text};
use iced::{Alignment, Element, Length, Renderer, Task};
use std::path::PathBuf;

use log::{debug, error, info};

#[derive(Debug, Clone)]
pub enum PopUpModal {
    ExportUninstalled,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub general: GeneralSettings,
    pub device: DeviceSettings,
    is_loading: bool,
    modal: Option<PopUpModal>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            general: Config::load_configuration_file().general,
            device: DeviceSettings::default(),
            is_loading: false,
            modal: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    LoadDeviceSettings,
    ExpertMode(bool),
    DisableMode(bool),
    MultiUserMode(bool),
    ApplyTheme(ApplicationTheme),
    ModalHide,
}

impl Settings {
    pub fn update(&mut self, phone: &Phone, msg: Message) -> Task<Message> {
        match msg {
            Message::ModalHide => self.handle_modal_hide(),
            Message::ExpertMode(toggled) => self.handle_expert_mode(phone, toggled),
            Message::DisableMode(toggled) => self.handle_disable_mode(phone, toggled),
            Message::MultiUserMode(toggled) => self.handle_multi_user_mode(phone, toggled),
            Message::ApplyTheme(theme) => self.handle_apply_theme(phone, theme),
            Message::LoadDeviceSettings => self.handle_load_device_settings(phone),
        }
    }

    fn handle_modal_hide(&mut self) -> Task<Message> {
        self.modal = None;
        Task::none()
    }

    fn handle_expert_mode(&mut self, phone: &Phone, toggled: bool) -> Task<Message> {
        self.general.expert_mode = toggled;
        debug!("Config change: {self:?}");
        Config::save_changes(self, &phone.adb_serial_identifier);
        Task::none()
    }

    fn handle_disable_mode(&mut self, phone: &Phone, toggled: bool) -> Task<Message> {
        if phone.android_sdk >= 23 {
            self.device.disable_mode = toggled;
            debug!("Config change: {self:?}");
            Config::save_changes(self, &phone.adb_serial_identifier);
        }
        Task::none()
    }

    fn handle_multi_user_mode(&mut self, phone: &Phone, toggled: bool) -> Task<Message> {
        self.device.multi_user_mode = toggled;
        debug!("Config change: {self:?}");
        Config::save_changes(self, &phone.adb_serial_identifier);
        Task::none()
    }

    fn handle_apply_theme(&mut self, phone: &Phone, theme: ApplicationTheme) -> Task<Message> {
        self.general.theme = theme;
        debug!("Config change: {self:?}");
        Config::save_changes(self, &phone.adb_serial_identifier);
        Task::none()
    }

    fn handle_load_device_settings(&mut self, phone: &Phone) -> Task<Message> {
        self.load_device_settings(phone);
        Task::none()
    }

    fn load_device_settings(&mut self, phone: &Phone) {
        let backups = list_available_backups(
            &self
                .general
                .backup_folder
                .join(&phone.adb_serial_identifier),
        );
        let backup = BackupSettings {
            backups: backups.clone(),
            selected: backups.first().cloned(),
            users: phone.user_list.clone(),
            selected_user: phone.user_list.first().copied(),
            backup_state: String::default(),
        };

        match Config::load_configuration_file()
            .devices
            .iter()
            .find(|d| d.device_id == phone.adb_serial_identifier)
        {
            Some(device) => {
                self.device.clone_from(device);
                self.device.backup = backup;
            }
            None => {
                self.device = DeviceSettings {
                    device_id: phone.adb_serial_identifier.clone(),
                    multi_user_mode: supports_multi_user(phone),
                    disable_mode: false,
                    backup,
                };
            }
        }
    }

    fn handle_device_backed_up(
        &mut self,
        phone: &Phone,
        result: Result<bool, String>,
    ) -> Task<Message> {
        match result {
            Ok(_) => {
                info!("[BACKUP] Backup successfully created");
                self.device.backup.backups = list_available_backups(
                    &self
                        .general
                        .backup_folder
                        .join(phone.adb_serial_identifier.clone()),
                );
                self.device.backup.selected = self.device.backup.backups.first().cloned();
            }
            Err(err) => {
                error!("[BACKUP FAILED] Backup creation failed: {err:?}");
            }
        }
        Task::none()
    }

    fn handle_folder_chosen(
        &mut self,
        phone: &Phone,
        result: Result<PathBuf, Error>,
    ) -> Task<Message> {
        self.is_loading = false;

        if let Ok(path) = result {
            self.general.backup_folder = path;
            Config::save_changes(self, &phone.adb_serial_identifier);
            self.load_device_settings(phone);
        }
        Task::none()
    }

    pub fn view(&self, phone: &Phone) -> Element<'_, Message, ApplicationTheme, Renderer> {
        let content = if phone.adb_serial_identifier.is_empty() {
            self.build_no_device_content()
        } else {
            self.build_device_content(phone)
        };

        if let Some(PopUpModal::ExportUninstalled) = self.modal {
            return Self::render_export_modal(content);
        }

        container(scrollable(content))
            .padding(10)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn build_no_device_content(&self) -> Element<'_, Message, ApplicationTheme, Renderer> {
        column![
            text("Theme").size(26),
            self.theme_container(),
            text("General").size(26),
            text("Current device").size(26),
            Self::no_device_container(),
        ]
        .width(Length::Fill)
        .spacing(20)
        .into()
    }

    fn build_device_content(
        &self,
        phone: &Phone,
    ) -> Element<'_, Message, ApplicationTheme, Renderer> {
        column![
            text("Theme").size(26),
            self.theme_container(),
            text("General").size(26),
            text("Current device").size(26),
            Self::warning_container(phone),
            self.device_specific_container(phone),
        ]
        .width(Length::Fill)
        .spacing(20)
        .into()
    }

    fn theme_container(&self) -> Element<'_, Message, ApplicationTheme, Renderer> {
        let radio_btn_theme =
            ApplicationTheme::ALL
                .iter()
                .fold(row![].spacing(10), |column, option| {
                    column.push(
                        radio(
                            format!("{}", option.clone()),
                            *option,
                            Some(self.general.theme),
                            Message::ApplyTheme,
                        )
                        .size(24),
                    )
                });

        container(radio_btn_theme)
            .padding(10)
            .width(Length::Fill)
            .height(Length::Shrink)
            .style(style::Container::Frame)
            .into()
    }

    fn warning_container(phone: &Phone) -> Element<'static, Message, ApplicationTheme, Renderer> {
        container(
            row![
                text("The following settings only affect the currently selected device:")
                    .style(style::Text::Danger),
                text(phone.model.clone()),
                Space::new().width(Length::Fill).height(Length::Shrink),
                text(phone.adb_serial_identifier.clone()).style(style::Text::Commentary)
            ]
            .spacing(7),
        )
        .padding(10)
        .width(Length::Fill)
        .style(style::Container::BorderedFrame)
        .into()
    }

    fn device_specific_container(
        &self,
        phone: &Phone,
    ) -> Element<'_, Message, ApplicationTheme, Renderer> {
        let multi_user_mode_descr = row![
            text("This will not affect the following protected work profile users: ")
                .style(style::Text::Commentary),
            text(
                phone
                    .user_list
                    .iter()
                    .filter(|&u| u.protected)
                    .map(|u| u.id.to_string())
                    .collect::<Vec<String>>()
                    .join(", ")
            )
            .style(style::Text::Danger)
        ];

        let multi_user_mode_checkbox = checkbox(self.device.multi_user_mode)
            .label("Affect all the users of the device (not only the selected user)")
            .on_toggle(Message::MultiUserMode)
            .size(20)
            .style(style::CheckBox::SettingsEnabled);

        container(column![multi_user_mode_checkbox, multi_user_mode_descr,].spacing(10))
            .padding(10)
            .width(Length::Fill)
            .height(Length::Shrink)
            .style(style::Container::Frame)
            .into()
    }

    fn no_device_container() -> Element<'static, Message, ApplicationTheme, Renderer> {
        container(text("No device detected").style(style::Text::Danger))
            .padding(10)
            .width(Length::Fill)
            .style(style::Container::BorderedFrame)
            .into()
    }

    fn render_export_modal<'a>(
        content: Element<'a, Message, ApplicationTheme, Renderer>,
    ) -> Element<'a, Message, ApplicationTheme, Renderer> {
        let title = container(row![text("Success").size(24)].align_y(Alignment::Center))
            .width(Length::Fill)
            .style(style::Container::Frame)
            .padding([10, 0])
            .center_y(Length::Shrink)
            .center_x(Length::Shrink);

        let text_box = row![
            text(format!(
                "Exported uninstalled packages into file.\nFile is exported in same directory where {NAME} is located."
            ))
            .width(Length::Fill),
        ]
        .padding(20);

        let file_row =
            row![text(generate_backup_name(chrono::Local::now())).style(style::Text::Commentary)]
                .padding(20);

        let modal_btn_row = row![
            Space::new().width(Length::Fill).height(Length::Shrink),
            button(text("Close").width(Length::Shrink))
                .width(Length::Shrink)
                .on_press(Message::ModalHide),
            Space::new().width(Length::Fill).height(Length::Shrink),
        ];

        let ctn = container(column![title, text_box, file_row, modal_btn_row])
            .height(Length::Shrink)
            .width(500)
            .padding(10)
            .style(style::Container::Frame);

        let padded_content: Element<'a, Message, ApplicationTheme, Renderer> =
            container(content).padding(10).into();

        Modal::new(padded_content, ctn)
            .on_blur(Message::ModalHide)
            .into()
    }
}
