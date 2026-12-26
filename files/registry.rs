//! Windows registry read helpers for Hwmonitor Pro 1 57.

pub const APP_KEY: &str = "Software\\Hwmonitor\\Hwmonitor Pro 1 57";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hwmonitor Pro 1 57";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hwmonitor Pro 1 57") },
        RegValue { name: "Version",     value: String::from("v3.4.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hwmonitor Pro 1 57") },
        RegValue { name: "Publisher",       value: String::from("Hwmonitor") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hwmonitor Pro 1 57\\uninstall.exe\"") },
    ]
}
