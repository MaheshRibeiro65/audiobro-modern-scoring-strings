//! Windows registry read helpers for Audiobro Modern Scoring Strings.

pub const APP_KEY: &str = "Software\\Audiobro\\Audiobro Modern Scoring Strings";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audiobro Modern Scoring Strings";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audiobro Modern Scoring Strings") },
        RegValue { name: "Version",     value: String::from("v1.4.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audiobro Modern Scoring Strings") },
        RegValue { name: "Publisher",       value: String::from("Audiobro") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audiobro Modern Scoring Strings\\uninstall.exe\"") },
    ]
}
