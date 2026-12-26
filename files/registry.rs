//! Windows registry read helpers for Lumion 2026 Pro.

pub const APP_KEY: &str = "Software\\Lumion\\Lumion 2026 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lumion 2026 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lumion 2026 Pro") },
        RegValue { name: "Version",     value: String::from("v2.9.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lumion 2026 Pro") },
        RegValue { name: "Publisher",       value: String::from("Lumion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lumion 2026 Pro\\uninstall.exe\"") },
    ]
}
