//! Windows registry read helpers for Gap.

pub const APP_KEY: &str = "Software\\Gap\\Gap";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gap";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gap") },
        RegValue { name: "Version",     value: String::from("v3.8.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gap") },
        RegValue { name: "Publisher",       value: String::from("Gap") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gap\\uninstall.exe\"") },
    ]
}
