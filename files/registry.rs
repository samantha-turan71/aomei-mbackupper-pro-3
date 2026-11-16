//! Windows registry read helpers for Aomei Mbackupper Pro 3.

pub const APP_KEY: &str = "Software\\Aomei\\Aomei Mbackupper Pro 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Aomei Mbackupper Pro 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Aomei Mbackupper Pro 3") },
        RegValue { name: "Version",     value: String::from("v2.4.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Aomei Mbackupper Pro 3") },
        RegValue { name: "Publisher",       value: String::from("Aomei") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Aomei Mbackupper Pro 3\\uninstall.exe\"") },
    ]
}
