use crate::modules::{http_client, ModuleOption, OsintModule};
use crate::report::ModuleReport;
use anyhow::Result;
use std::collections::BTreeMap;

pub struct HeadersModule;

impl OsintModule for HeadersModule {
    fn name(&self) -> &'static str {
        "headers"
    }

    fn description(&self) -> &'static str {
        "Fetch HTTP response headers and grade security headers (A-F) with remediation advice"
    }

    fn default_options(&self) -> Vec<ModuleOption> {
        vec![ModuleOption {
            name: "target",
            description: "Domain or URL to inspect",
            required: true,
            value: String::new(),
        }]
    }

    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport> {
        let raw = options.get("target").cloned().unwrap_or_default();
        let target = raw.trim();
        let mut report = ModuleReport::new(self.name(), target);

        if target.is_empty() {
            report.errors.push("Missing required option: target".to_string());
            report.summary = "No target provided".to_string();
            return Ok(report);
        }

        let url = if target.starts_with("http://") || target.starts_with("https://") {
            target.to_string()
        } else {
            format!("https://{}", target)
        };

        let client = http_client();
        let resp = match client.get(&url).send() {
            Ok(r) => r,
            Err(e) => {
                report.errors.push(format!("HTTP request failed: {}", e));
                report.summary = "Unable to fetch headers".to_string();
                return Ok(report);
            }
        };

        let status = resp.status().to_string();
        let headers = resp.headers().clone();

        let checks = [
            ("Strict-Transport-Security", "Enable HSTS with max-age>=31536000; includeSubDomains"),
            ("Content-Security-Policy", "Define a strict CSP to mitigate XSS and injection"),
            ("X-Frame-Options", "Set DENY or SAMEORIGIN to prevent clickjacking"),
            ("X-Content-Type-Options", "Set nosniff to prevent MIME sniffing"),
            ("Referrer-Policy", "Set strict-origin-when-cross-origin or no-referrer"),
        ];

        let mut rows = vec![("Status", status), ("Final URL", resp.url().to_string())];
        let mut present = 0usize;
        let mut fixes = Vec::new();

        for (name, fix) in checks {
            if let Some(val) = headers.get(name).and_then(|v| v.to_str().ok()) {
                present += 1;
                rows.push((name, format!("PRESENT ({})", val)));
            } else {
                rows.push((name, "MISSING".to_string()));
                fixes.push((name, fix.to_string()));
            }
        }

        report.add_section("Security Headers", rows);
        if !fixes.is_empty() {
            report.add_section("Remediation Suggestions", fixes);
        }

        let grade = match present {
            5 => "A",
            4 => "B",
            3 => "C",
            2 => "D",
            _ => "F",
        };
        report.risk_level = match grade {
            "A" | "B" => "LOW",
            "C" | "D" => "MEDIUM",
            _ => "HIGH",
        }
        .to_string();
        report.summary = format!("Security Headers Grade: {} ({}/5 present)", grade, present);
        Ok(report)
    }
}
