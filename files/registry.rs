//! Windows registry read helpers for Sublime Text 5.

pub const APP_KEY: &str = "Software\\Sublime\\Sublime Text 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sublime Text 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sublime Text 5") },
        RegValue { name: "Version",     value: String::from("v1.3.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sublime Text 5") },
        RegValue { name: "Publisher",       value: String::from("Sublime") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sublime Text 5\\uninstall.exe\"") },
    ]
}
