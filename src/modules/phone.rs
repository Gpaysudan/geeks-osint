use crate::modules::{ModuleOption, OsintModule};
use crate::report::ModuleReport;
use anyhow::Result;
use std::collections::BTreeMap;

pub struct PhoneModule;

impl OsintModule for PhoneModule {
    fn name(&self) -> &'static str {
        "phone"
    }

    fn description(&self) -> &'static str {
        "Offline prefix country/region lookup, E.164 formatting, and WhatsApp/Telegram links"
    }

    fn default_options(&self) -> Vec<ModuleOption> {
        vec![ModuleOption {
            name: "target",
            description: "Phone number in international format (e.g. +249912345678)",
            required: true,
            value: String::new(),
        }]
    }

    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport> {
        let raw = options.get("target").cloned().unwrap_or_default();
        let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
        let mut report = ModuleReport::new(self.name(), &raw);

        if digits.len() < 7 {
            report.errors.push("Phone number too short".to_string());
            return Ok(report);
        }

        let prefixes = [
            ("249", "Sudan"),
            ("20", "Egypt"),
            ("966", "Saudi Arabia"),
            ("971", "United Arab Emirates"),
            ("90", "Turkey"),
            ("44", "United Kingdom"),
            ("49", "Germany"),
            ("1", "United States / Canada"),
        ];

        let country = prefixes
            .iter()
            .find(|(code, _)| digits.starts_with(code))
            .map(|(_, c)| *c)
            .unwrap_or("Unknown / Offline prefix not listed");

        let e164 = format!("+{}", digits);

        report.add_section(
            "Phone Analysis",
            vec![
                ("E.164", e164.clone()),
                ("Country / Region", country.to_string()),
                ("Length", digits.len().to_string()),
                ("WhatsApp Link", format!("https://wa.me/{}", digits)),
                ("Telegram Link", format!("https://t.me/{}", e164)),
            ],
        );

        report.risk_level = "INFO".to_string();
        report.summary = format!("Prefix lookup: {} ({})", country, e164);
        Ok(report)
    }
}
