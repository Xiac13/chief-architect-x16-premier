//! Windows registry read helpers for Chief Architect X16 Premier.

pub const APP_KEY: &str = "Software\\Chief\\Chief Architect X16 Premier";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chief Architect X16 Premier";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chief Architect X16 Premier") },
        RegValue { name: "Version",     value: String::from("v2.9.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chief Architect X16 Premier") },
        RegValue { name: "Publisher",       value: String::from("Chief") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chief Architect X16 Premier\\uninstall.exe\"") },
    ]
}
