//! Windows registry read helpers for Only Office Desktop Editors 9.

pub const APP_KEY: &str = "Software\\Only\\Only Office Desktop Editors 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Only Office Desktop Editors 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Only Office Desktop Editors 9") },
        RegValue { name: "Version",     value: String::from("v1.7.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Only Office Desktop Editors 9") },
        RegValue { name: "Publisher",       value: String::from("Only") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Only Office Desktop Editors 9\\uninstall.exe\"") },
    ]
}
