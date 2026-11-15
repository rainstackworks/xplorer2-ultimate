//! Windows registry read helpers for Xplorer2 Ultimate.

pub const APP_KEY: &str = "Software\\Xplorer2\\Xplorer2 Ultimate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xplorer2 Ultimate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xplorer2 Ultimate") },
        RegValue { name: "Version",     value: String::from("v2.9.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xplorer2 Ultimate") },
        RegValue { name: "Publisher",       value: String::from("Xplorer2") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xplorer2 Ultimate\\uninstall.exe\"") },
    ]
}
