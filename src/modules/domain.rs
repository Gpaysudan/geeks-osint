use crate::modules::{http_client, ModuleOption, OsintModule};
use crate::report::ModuleReport;
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use trust_dns_resolver::config::{ResolverConfig, ResolverOpts};
use trust_dns_resolver::Resolver;

pub struct DomainModule;

impl OsintModule for DomainModule {
    fn name(&self) -> &'static str {
        "domain"
    }

    fn description(&self) -> &'static str {
        "DNS records, crt.sh subdomains, Wayback archive count, SSL check, and security headers"
    }

    fn default_options(&self) -> Vec<ModuleOption> {
        vec![ModuleOption {
            name: "target",
            description: "Domain name (e.g. example.com)",
            required: true,
            value: String::new(),
        }]
    }

    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport> {
        let domain = options.get("target").cloned().unwrap_or_default().trim().to_lowercase();
        let mut report = ModuleReport::new(self.name(), &domain);

        if domain.is_empty() {
            report.errors.push("Missing required option: target".to_string());
            return Ok(report);
        }

        let resolver = Resolver::new(ResolverConfig::default(), ResolverOpts::default()).ok();
        let mut a_recs = Vec::new();
        let mut aaaa_recs = Vec::new();
        let mut mx_recs = Vec::new();
        let mut ns_recs = Vec::new();
        let mut txt_recs = Vec::new();

        if let Some(res) = &resolver {
            if let Ok(r) = res.ipv4_lookup(&domain) {
                a_recs = r.iter().map(|i| i.to_string()).collect();
            }
            if let Ok(r) = res.ipv6_lookup(&domain) {
                aaaa_recs = r.iter().map(|i| i.to_string()).collect();
            }
            if let Ok(r) = res.mx_lookup(&domain) {
                mx_recs = r.iter().map(|m| m.exchange().to_utf8()).collect();
            }
            if let Ok(r) = res.ns_lookup(&domain) {
                ns_recs = r.iter().map(|n| n.to_utf8()).collect();
            }
            if let Ok(r) = res.txt_lookup(&domain) {
                txt_recs = r.iter().map(|t| t.to_string()).collect();
            }
        }

        report.add_section(
            "DNS Records",
            vec![
                ("A", if a_recs.is_empty() { "-".to_string() } else { a_recs.join(", ") }),
                ("AAAA", if aaaa_recs.is_empty() { "-".to_string() } else { aaaa_recs.join(", ") }),
                ("MX", if mx_recs.is_empty() { "-".to_string() } else { mx_recs.join(", ") }),
                ("NS", if ns_recs.is_empty() { "-".to_string() } else { ns_recs.join(", ") }),
                ("TXT", if txt_recs.is_empty() { "-".to_string() } else { txt_recs.join(" | ") }),
            ],
        );

        let client = http_client();
        let mut subs = BTreeSet::new();
        let crt_url = format!("https://crt.sh/?q=%25.{}&output=json", domain);
        if let Ok(resp) = client.get(&crt_url).send() {
            if let Ok(json_val) = resp.json::<serde_json::Value>() {
                if let Some(arr) = json_val.as_array() {
                    for entry in arr.iter().take(200) {
                        if let Some(name) = entry.get("name_value").and_then(|v| v.as_str()) {
                            for line in name.lines() {
                                let clean = line.trim().trim_start_matches("*.").to_lowercase();
                                if clean.ends_with(&domain) {
                                    subs.insert(clean);
                                }
                            }
                        }
                    }
                }
            }
        } else {
            report.warnings.push("crt.sh lookup timed out or failed".to_string());
        }

        let wayback_url = format!("https://web.archive.org/cdx/search/cdx?url=*.{}/*&output=json&limit=500", domain);
        let wayback_count = client
            .get(&wayback_url)
            .send()
            .and_then(|r| r.json::<Vec<Vec<String>>>())
            .map(|v| v.len().saturating_sub(1))
            .unwrap_or(0);

        let tls_url = format!("https://{}", domain);
        let headers_status = match client.get(&tls_url).send() {
            Ok(resp) => {
                let h = resp.headers();
                let count = [
                    "strict-transport-security",
                    "content-security-policy",
                    "x-frame-options",
                    "x-content-type-options",
                    "referrer-policy",
                ]
                .iter()
                .filter(|k| h.contains_key(**k))
                .count();
                format!("HTTPS reachable ({}), {}/5 security headers", resp.status(), count)
            }
            Err(e) => {
                report.warnings.push(format!("HTTPS/TLS check issue: {}", e));
                "Unreachable or TLS error".to_string()
            }
        };

        report.add_section(
            "Reconnaissance",
            vec![
                ("Subdomains (crt.sh)", format!("{} found", subs.len())),
                ("Sample Subdomains", subs.into_iter().take(10).collect::<Vec<_>>().join(", ")),
                ("Wayback Captures", format!("{} (sampled)", wayback_count)),
                ("TLS & Headers", headers_status),
            ],
        );

        report.risk_level = "INFO".to_string();
        report.summary = format!("Domain recon finished for {}", domain);
        Ok(report)
    }
}
