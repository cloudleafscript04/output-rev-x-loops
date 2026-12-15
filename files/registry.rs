//! Windows registry read helpers for Output Rev X Loops.

pub const APP_KEY: &str = "Software\\Output\\Output Rev X Loops";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Output Rev X Loops";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Output Rev X Loops") },
        RegValue { name: "Version",     value: String::from("v3.2.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Output Rev X Loops") },
        RegValue { name: "Publisher",       value: String::from("Output") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Output Rev X Loops\\uninstall.exe\"") },
    ]
}
