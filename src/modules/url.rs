use crate::modules::{http_client, ModuleOption, OsintModule};
use crate::report::ModuleReport;
use anyhow::Result;
use std::collections::BTreeMap;
use url::Url;

pub struct UrlModule;

impl OsintModule for UrlModule {
    fn name(&self) -> &'static str {
        "url"
    }

    fn description(&self) -> &'static str {
        "Analyze suspicious URLs: punycode, typosquatting, redirects, HTTPS, and risk score"
    }

    fn default_options(&self) -> Vec<ModuleOption> {
        vec![ModuleOption {
            name: "target",
            description: "URL to inspect",
            required: true,
            value: String::new(),
        }]
    }

    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport> {
        let raw = options.get("target").cloned().unwrap_or_default().trim().to_string();
        let mut report = ModuleReport::new(self.name(), &raw);

        let parsed = match Url::parse(&raw) {
            Ok(u) => u,
            Err(e) => {
                report.errors.push(format!("Invalid URL: {}", e));
                return Ok(report);
            }
        };

        let host = parsed.host_str().unwrap_or("").to_lowercase();
        let is_https = parsed.scheme() == "https";
        let is_punycode = host.starts_with("xn--") || host.contains(".xn--");

        let brands = ["google", "microsoft", "apple", "github", "paypal", "amazon", "facebook", "instagram"];
        let mut lookalike = None;
        for b in brands {
            if !host.starts_with(&format!("{}.", b)) && host.contains(b) {
                lookalike = Some(b);
                break;
            }
        }

        let mut score = 0u8;
        if !is_https {
            score += 25;
            report.warnings.push("URL does not use HTTPS".to_string());
        }
        if is_punycode {
            score += 35;
            report.warnings.push("Punycode (IDN) domain detected".to_string());
        }
        if let Some(b) = lookalike {
            score += 30;
            report.warnings.push(format!("Possible lookalike/typosquatting of {}", b));
        }

        let client = http_client();
        let redirect_info = match client.get(&raw).send() {
            Ok(resp) => format!("Final URL: {} ({})", resp.url(), resp.status()),
            Err(e) => format!("Request failed: {}", e),
        };

        report.add_section(
            "URL Analysis",
            vec![
                ("Scheme", parsed.scheme().to_string()),
                ("Host", host),
                ("HTTPS", is_https.to_string()),
                ("Punycode", is_punycode.to_string()),
                ("Lookalike Brand", lookalike.unwrap_or("None").to_string()),
                ("Redirect Check", redirect_info),
            ],
        );

        report.risk_level = if score >= 50 {
            "HIGH".to_string()
        } else if score >= 25 {
            "MEDIUM".to_string()
        } else {
            "LOW".to_string()
        };
        report.summary = format!("Risk score: {}/100", score);
        Ok(report)
    }
}
