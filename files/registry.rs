//! Windows registry read helpers for Valhalla Shimmer.

pub const APP_KEY: &str = "Software\\Valhalla\\Valhalla Shimmer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Valhalla Shimmer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Valhalla Shimmer") },
        RegValue { name: "Version",     value: String::from("v4.7.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Valhalla Shimmer") },
        RegValue { name: "Publisher",       value: String::from("Valhalla") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Valhalla Shimmer\\uninstall.exe\"") },
    ]
}
