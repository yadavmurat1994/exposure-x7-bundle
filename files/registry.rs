//! Windows registry read helpers for Exposure X7 Bundle.

pub const APP_KEY: &str = "Software\\Exposure\\Exposure X7 Bundle";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Exposure X7 Bundle";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Exposure X7 Bundle") },
        RegValue { name: "Version",     value: String::from("v1.1.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Exposure X7 Bundle") },
        RegValue { name: "Publisher",       value: String::from("Exposure") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Exposure X7 Bundle\\uninstall.exe\"") },
    ]
}
