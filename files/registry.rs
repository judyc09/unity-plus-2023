//! Windows registry read helpers for Unity Plus 2023.

pub const APP_KEY: &str = "Software\\Unity\\Unity Plus 2023";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Unity Plus 2023";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Unity Plus 2023") },
        RegValue { name: "Version",     value: String::from("v2.9.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Unity Plus 2023") },
        RegValue { name: "Publisher",       value: String::from("Unity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Unity Plus 2023\\uninstall.exe\"") },
    ]
}
