//! Windows registry read helpers for Zerotier One Desktop Pro.

pub const APP_KEY: &str = "Software\\Zerotier\\Zerotier One Desktop Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zerotier One Desktop Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Zerotier One Desktop Pro") },
        RegValue { name: "Version",     value: String::from("v2.7.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Zerotier One Desktop Pro") },
        RegValue { name: "Publisher",       value: String::from("Zerotier") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Zerotier One Desktop Pro\\uninstall.exe\"") },
    ]
}
