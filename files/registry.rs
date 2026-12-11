//! Windows registry read helpers for Capstone.

pub const APP_KEY: &str = "Software\\Capstone\\Capstone";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Capstone";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Capstone") },
        RegValue { name: "Version",     value: String::from("v3.8.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Capstone") },
        RegValue { name: "Publisher",       value: String::from("Capstone") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Capstone\\uninstall.exe\"") },
    ]
}
