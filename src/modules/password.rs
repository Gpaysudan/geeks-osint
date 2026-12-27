use crate::modules::{http_client, ModuleOption, OsintModule};
use crate::report::ModuleReport;
use anyhow::Result;
use sha2::{Digest, Sha1};
use std::collections::BTreeMap;

pub struct PasswordModule;

impl OsintModule for PasswordModule {
    fn name(&self) -> &'static str {
        "password"
    }

    fn description(&self) -> &'static str {
        "Check password breach count via HIBP k-anonymity (SHA-1 prefix only) and strength rating"
    }

    fn default_options(&self) -> Vec<ModuleOption> {
        vec![ModuleOption {
            name: "password",
            description: "Optional password (if empty, prompts with hidden input)",
            required: false,
            value: String::new(),
        }]
    }

    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport> {
        let pwd = match options.get("password") {
            Some(v) if !v.is_empty() => v.clone(),
            _ => rpassword::prompt_password("Enter password to check (hidden): ")?,
        };

        let mut report = ModuleReport::new(self.name(), "<hidden>");

        let mut hasher = Sha1::new();
        hasher.update(pwd.as_bytes());
        let hash_hex = format!("{:X}", hasher.finalize());
        let (prefix, suffix) = hash_hex.split_at(5);

        let mut breach_count: Option<u64> = None;
        let url = format!("https://api.pwnedpasswords.com/range/{}", prefix);
        if let Ok(resp) = http_client().get(&url).send() {
            if let Ok(body) = resp.text() {
                for line in body.lines() {
                    if let Some((h, count)) = line.split_once(':') {
                        if h.trim().eq_ignore_ascii_case(suffix) {
                            breach_count = count.trim().parse::<u64>().ok();
                            break;
                        }
                    }
                }
            }
        } else {
            report.warnings.push("HIBP range API unreachable".to_string());
        }

        let has_upper = pwd.chars().any(|c| c.is_ascii_uppercase());
        let has_lower = pwd.chars().any(|c| c.is_ascii_lowercase());
        let has_digit = pwd.chars().any(|c| c.is_ascii_digit());
        let has_sym = pwd.chars().any(|c| !c.is_ascii_alphanumeric());
        let score = (pwd.len() >= 12) as u8 + has_upper as u8 + has_lower as u8 + has_digit as u8 + has_sym as u8;
        let strength = match score {
            5 => "STRONG",
            3..=4 => "MODERATE",
            _ => "WEAK",
        };

        let count_str = match breach_count {
            Some(c) => format!("{} times", c),
            None => "0 (not found in range)".to_string(),
        };

        report.add_section(
            "Password Audit",
            vec![
                ("Length", pwd.len().to_string()),
                ("Strength", strength.to_string()),
                ("SHA-1 Prefix", prefix.to_string()),
                ("HIBP Breaches", count_str),
            ],
        );

        report.risk_level = if breach_count.unwrap_or(0) > 0 || strength == "WEAK" {
            "HIGH".to_string()
        } else {
            "LOW".to_string()
        };
        report.summary = format!("Strength: {} | Breaches: {}", strength, breach_count.unwrap_or(0));
        Ok(report)
    }
}
