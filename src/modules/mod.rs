pub mod domain;
pub mod email;
pub mod file;
pub mod headers;
pub mod password;
pub mod phone;
pub mod url;
pub mod username;

use crate::report::ModuleReport;
use anyhow::Result;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ModuleOption {
    pub name: &'static str,
    pub description: &'static str,
    pub required: bool,
    pub value: String,
}

pub trait OsintModule: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn default_options(&self) -> Vec<ModuleOption>;
    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport>;
}

pub fn all_modules() -> Vec<Box<dyn OsintModule>> {
    vec![
        Box::new(email::EmailModule),
        Box::new(domain::DomainModule),
        Box::new(headers::HeadersModule),
        Box::new(url::UrlModule),
        Box::new(username::UsernameModule),
        Box::new(password::PasswordModule),
        Box::new(file::FileModule),
        Box::new(phone::PhoneModule),
    ]
}

pub fn find_module(name: &str) -> Option<Box<dyn OsintModule>> {
    let lower = name.to_lowercase();
    all_modules().into_iter().find(|m| m.name() == lower)
}

pub fn http_client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .user_agent("geeks-osint/2.0.0 (+authorized-security-research)")
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new())
}
