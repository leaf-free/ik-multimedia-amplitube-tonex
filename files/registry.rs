//! Windows registry read helpers for Ik Multimedia Amplitube Tonex.

pub const APP_KEY: &str = "Software\\Ik\\Ik Multimedia Amplitube Tonex";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ik Multimedia Amplitube Tonex";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ik Multimedia Amplitube Tonex") },
        RegValue { name: "Version",     value: String::from("v1.0.24") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ik Multimedia Amplitube Tonex") },
        RegValue { name: "Publisher",       value: String::from("Ik") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ik Multimedia Amplitube Tonex\\uninstall.exe\"") },
    ]
}
