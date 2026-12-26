//! Windows registry read helpers for Bitdefender Premium Security Plus.

pub const APP_KEY: &str = "Software\\Bitdefender\\Bitdefender Premium Security Plus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bitdefender Premium Security Plus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bitdefender Premium Security Plus") },
        RegValue { name: "Version",     value: String::from("v2.1.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bitdefender Premium Security Plus") },
        RegValue { name: "Publisher",       value: String::from("Bitdefender") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bitdefender Premium Security Plus\\uninstall.exe\"") },
    ]
}
