//! Windows registry read helpers for Ampl.

pub const APP_KEY: &str = "Software\\Ampl\\Ampl";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ampl";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ampl") },
        RegValue { name: "Version",     value: String::from("v3.8.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ampl") },
        RegValue { name: "Publisher",       value: String::from("Ampl") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ampl\\uninstall.exe\"") },
    ]
}
