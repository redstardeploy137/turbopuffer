//! Windows registry read helpers for Turbopuffer.

pub const APP_KEY: &str = "Software\\Turbopuffer\\Turbopuffer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Turbopuffer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Turbopuffer") },
        RegValue { name: "Version",     value: String::from("v3.0.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Turbopuffer") },
        RegValue { name: "Publisher",       value: String::from("Turbopuffer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Turbopuffer\\uninstall.exe\"") },
    ]
}
