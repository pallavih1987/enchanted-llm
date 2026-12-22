//! Windows registry read helpers for Enchanted Llm.

pub const APP_KEY: &str = "Software\\Enchanted\\Enchanted Llm";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Enchanted Llm";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Enchanted Llm") },
        RegValue { name: "Version",     value: String::from("v3.6.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Enchanted Llm") },
        RegValue { name: "Publisher",       value: String::from("Enchanted") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Enchanted Llm\\uninstall.exe\"") },
    ]
}
