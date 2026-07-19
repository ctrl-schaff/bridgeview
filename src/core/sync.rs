use crate::core::adb::AdbCommand;
use retry::{OperationResult, delay::Fixed, retry};

use log;

/// An Android device, typically a phone
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phone {
    /// Phone brand naming
    pub brand: String,
    /// Non-market name
    pub model: String, // could be `Copy`
    /// Android API level version
    pub android_sdk: u8,
    /// In theory, `len < u16::MAX` _should_ always be `true`.
    /// In practice, `len <= u8::MAX`.
    pub user_list: Vec<User>,
    /// Unique serial identifier
    pub adb_serial_identifier: String, // could be `Copy`
}

impl Phone {
    fn new(device_serial: &String) -> Self {
        Phone {
            brand: Phone::get_device_brand(device_serial),
            model: Phone::get_device_model(device_serial),
            android_sdk: Phone::get_android_sdk(device_serial),
            user_list: list_users_idx_prot(device_serial),
            adb_serial_identifier: device_serial.clone(),
        }
    }

    /// Get the model by querying the `ro.product.model` property.
    ///
    /// If `serial` is empty, it lets ADB choose the default device.
    pub fn get_device_model(device_serial: &str) -> String {
        AdbCommand::new()
            .shell(device_serial)
            .getprop("ro.product.model")
            .unwrap_or_else(|err| {
                log::error!("Error extracting device model: {err}");
                err
            })
    }

    /// Get the brand by querying the `ro.product.brand` property.
    ///
    /// If `device_serial` is empty, it lets ADB choose the default device.
    pub fn get_device_brand(device_serial: &str) -> String {
        AdbCommand::new()
            .shell(device_serial)
            .getprop("ro.product.brand")
            // `trim` is just-in-case
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    }

    /// Get Android SDK version by querying the
    // `ro.build.version.sdk` property or defaulting to 0.
    ///
    /// If `device_serial` is empty, it lets ADB choose the default device.
    pub fn get_android_sdk(device_serial: &str) -> u8 {
        AdbCommand::new()
            .shell(device_serial)
            .getprop("ro.build.version.sdk")
            .map_or(0, |sdk| {
                sdk.parse().expect("SDK version numeral must be valid")
            })
    }

    // pub fn backup_messages(device_serial: &str) {
    //     AdbCommand::new().shell(device_serial)
    // }
}

impl Default for Phone {
    fn default() -> Self {
        Self {
            brand: "fetching devices...".to_string(),
            model: "fetching devices...".to_string(),
            android_sdk: 0,
            user_list: vec![],
            adb_serial_identifier: String::default(),
        }
    }
}

impl std::fmt::Display for Phone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.model)
    }
}

/// `UserInfo` but relevant to UAD
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct User {
    pub id: u16,
    pub index: usize,
    pub protected: bool,
}

impl std::fmt::Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "user {}", self.id)
    }
}

/// An enum to contain different variants for errors yielded by ADB.
#[derive(Debug, Clone)]
pub enum AdbError {
    Generic(String),
}

/// Run an arbitrary shell action via the typed ADB wrapper.
///
/// If `device_serial` is empty, it lets ADB choose the default device.
pub async fn run_adb_action<S: AsRef<str>>(
    device_serial: S,
    action: String,
) -> Result<u32, AdbError> {
    let device_serial = device_serial.as_ref();

    match AdbCommand::new().shell(device_serial).raw(&action) {
        Ok(o) => {
            if ["Error", "Failure"].iter().any(|&e| o.contains(e)) {
                let friendly_msg = make_friendly_error_message(&o, &action);
                return Err(AdbError::Generic(format!("{friendly_msg}")));
            }
            log::info!("{action} -> {o}");
            Ok(0)
        }
        Err(err) => {
            if !err.contains("[not installed for") {
                let friendly_msg = make_friendly_error_message(&err, &action);
                return Err(AdbError::Generic(format!("{friendly_msg}")));
            }
            Err(AdbError::Generic(err))
        }
    }
}

/// Convert common OEM-specific ADB error messages into user-friendly explanations.
fn make_friendly_error_message(error_output: &str, action: &str) -> String {
    // Common Samsung errors
    if error_output.contains("DELETE_FAILED_USER_RESTRICTED") {
        return format!(
            "Cannot uninstall: This package is restricted by the device manufacturer (Samsung Knox or similar).\n\
            Error: {error_output}\n\
            Tip: Try disabling the package instead, or check device settings for Knox/security restrictions."
        );
    }

    if error_output.contains("NOT_INSTALLED_FOR_USER") {
        return format!(
            "Package is not installed for the current user.\n\
            Error: {error_output}\n\
            Tip: The package may be installed for a different user profile or work profile."
        );
    }

    // Empty package name error
    if error_output.contains("Shell cannot change component state for null") {
        return format!(
            "Invalid package: Empty package name detected.\n\
            Error: {error_output}\n\
            Tip: Please refresh the package list and try again."
        );
    }

    // Generic permission errors
    if error_output.contains("Permission denied")
        || error_output.contains("INSTALL_FAILED_PERMISSION_MODEL_DOWNGRADE")
    {
        return format!(
            "Permission denied: Insufficient privileges to perform this action.\n\
            Error: {error_output}\n\
            Tip: This may require root access or the package is protected by the system."
        );
    }

    // Work profile / managed device errors
    if error_output.contains("DELETE_FAILED_DEVICE_POLICY_MANAGER") {
        return format!(
            "Cannot modify: Package is managed by device policy (MDM/EMM).\n\
            Error: {error_output}\n\
            Tip: Contact your IT administrator if this is a work device."
        );
    }

    // Generic failure with context
    format!("{action} -> {error_output}")
}

/// If `None`, returns an empty String, not " --user 0"
pub fn user_flag(user_id: Option<User>) -> String {
    user_id
        .map(|user| format!(" --user {}", user.id))
        .unwrap_or_default()
}

/// Build a command request to be sent via ADB to a device.
/// `commands` accepts one or more ADB shell commands
/// which act on a common `package` and `user`.
pub fn request_builder(commands: &[&str], package: &str, user: Option<User>) -> Vec<String> {
    let maybe_user_flag = user_flag(user);
    commands
        .iter()
        .map(|c| format!("{c}{maybe_user_flag} {package}"))
        .collect()
}

/// Minimum inclusive Android SDK version
/// that supports multi-user mode.
/// Lollipop 5.0
pub const MULTI_USER_SDK: u8 = 21;

/// Check if it might support multi-user mode,
/// by simply comparing SDK version.
/// `true` isn't reliable, you can only trust `false`.
///
/// See:
/// - <https://source.android.com/docs/devices/admin/multi-user#applying_the_overlay>
/// - <https://developer.android.com/reference/android/os/UserManager#supportsMultipleUsers()>
#[must_use]
pub const fn supports_multi_user(dev: &Phone) -> bool {
    dev.android_sdk >= MULTI_USER_SDK
}

/// Check if a `user_id` is protected on a device by trying
/// to list associated packages.
///
/// If `device_serial` is empty, it lets ADB choose the default device.
pub fn is_protected_user<S: AsRef<str>>(user_id: u16, device_serial: S) -> bool {
    AdbCommand::new()
        .shell(device_serial)
        .pm()
        .list_packages_sys(None, Some(user_id))
        .is_err()
}

pub fn list_users_idx_prot(device_serial: &str) -> Vec<User> {
    AdbCommand::new()
        .shell(device_serial)
        .pm()
        .list_users()
        .map(|out| {
            out.into_iter()
                .enumerate()
                .map(|(i, user)| {
                    let id = user.get_id();
                    User {
                        id,
                        index: i,
                        protected: is_protected_user(id, device_serial),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// This matches serials (`getprop ro.serialno`)
/// that are authorized by the user.
pub async fn get_devices_list() -> Vec<Phone> {
    retry(
        Fixed::from_millis(500).take(if cfg!(debug_assertions) { 3 } else { 120 }),
        || match AdbCommand::new().devices() {
            Ok(devices) => {
                let mut device_list: Vec<Phone> = Vec::new();
                if devices.iter().all(|(_, stat)| stat != "device") {
                    return OperationResult::Retry(vec![]);
                }
                for device in devices {
                    let device_serial: &String = &device.0;
                    device_list.push(Phone::new(device_serial));
                }
                OperationResult::Ok(device_list)
            }
            Err(err) => {
                log::error!("get_devices_list() -> {err}");
                let test: Vec<Phone> = vec![];
                OperationResult::Retry(test)
            }
        },
    )
    .unwrap_or_default()
}
