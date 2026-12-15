//! Windows registry read helpers for Chaos V Ray 7 For Unreal.

pub const APP_KEY: &str = "Software\\Chaos\\Chaos V Ray 7 For Unreal";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chaos V Ray 7 For Unreal";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chaos V Ray 7 For Unreal") },
        RegValue { name: "Version",     value: String::from("v1.3.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chaos V Ray 7 For Unreal") },
        RegValue { name: "Publisher",       value: String::from("Chaos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chaos V Ray 7 For Unreal\\uninstall.exe\"") },
    ]
}
