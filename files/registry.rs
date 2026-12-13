//! Windows registry read helpers for Syntheyes.

pub const APP_KEY: &str = "Software\\Syntheyes\\Syntheyes";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Syntheyes";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Syntheyes") },
        RegValue { name: "Version",     value: String::from("v4.1.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Syntheyes") },
        RegValue { name: "Publisher",       value: String::from("Syntheyes") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Syntheyes\\uninstall.exe\"") },
    ]
}
