//! Windows registry read helpers for Demul Arcade.

pub const APP_KEY: &str = "Software\\Demul\\Demul Arcade";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Demul Arcade";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Demul Arcade") },
        RegValue { name: "Version",     value: String::from("v3.0.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Demul Arcade") },
        RegValue { name: "Publisher",       value: String::from("Demul") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Demul Arcade\\uninstall.exe\"") },
    ]
}
