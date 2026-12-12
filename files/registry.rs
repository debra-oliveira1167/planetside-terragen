//! Windows registry read helpers for Planetside Terragen.

pub const APP_KEY: &str = "Software\\Planetside\\Planetside Terragen";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Planetside Terragen";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Planetside Terragen") },
        RegValue { name: "Version",     value: String::from("v4.1.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Planetside Terragen") },
        RegValue { name: "Publisher",       value: String::from("Planetside") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Planetside Terragen\\uninstall.exe\"") },
    ]
}
