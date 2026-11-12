//! Windows registry read helpers for Parallels Desktop 19 Pro.

pub const APP_KEY: &str = "Software\\Parallels\\Parallels Desktop 19 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Parallels Desktop 19 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Parallels Desktop 19 Pro") },
        RegValue { name: "Version",     value: String::from("v1.5.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Parallels Desktop 19 Pro") },
        RegValue { name: "Publisher",       value: String::from("Parallels") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Parallels Desktop 19 Pro\\uninstall.exe\"") },
    ]
}
