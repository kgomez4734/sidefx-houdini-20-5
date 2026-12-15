//! Windows registry read helpers for Sidefx Houdini 20 5.

pub const APP_KEY: &str = "Software\\Sidefx\\Sidefx Houdini 20 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sidefx Houdini 20 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sidefx Houdini 20 5") },
        RegValue { name: "Version",     value: String::from("v3.3.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sidefx Houdini 20 5") },
        RegValue { name: "Publisher",       value: String::from("Sidefx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sidefx Houdini 20 5\\uninstall.exe\"") },
    ]
}
