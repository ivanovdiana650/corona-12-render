//! Windows registry read helpers for Corona 12 Render.

pub const APP_KEY: &str = "Software\\Corona\\Corona 12 Render";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Corona 12 Render";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Corona 12 Render") },
        RegValue { name: "Version",     value: String::from("v3.1.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Corona 12 Render") },
        RegValue { name: "Publisher",       value: String::from("Corona") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Corona 12 Render\\uninstall.exe\"") },
    ]
}
