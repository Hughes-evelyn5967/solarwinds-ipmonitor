//! Windows registry read helpers for Solarwinds Ipmonitor.

pub const APP_KEY: &str = "Software\\Solarwinds\\Solarwinds Ipmonitor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Solarwinds Ipmonitor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Solarwinds Ipmonitor") },
        RegValue { name: "Version",     value: String::from("v3.0.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Solarwinds Ipmonitor") },
        RegValue { name: "Publisher",       value: String::from("Solarwinds") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Solarwinds Ipmonitor\\uninstall.exe\"") },
    ]
}
