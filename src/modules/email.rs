use crate::modules::{http_client, ModuleOption, OsintModule};
use crate::report::ModuleReport;
use anyhow::Result;
use std::collections::{BTreeMap, HashSet};
use trust_dns_resolver::config::{ResolverConfig, ResolverOpts};
use trust_dns_resolver::Resolver;

pub struct EmailModule;

impl OsintModule for EmailModule {
    fn name(&self) -> &'static str {
        "email"
    }

    fn description(&self) -> &'static str {
        "Email validation, MX/SPF/DMARC DNS checks, disposable/role detection, Gravatar, XposedOrNot & manual links"
    }

    fn default_options(&self) -> Vec<ModuleOption> {
        vec![ModuleOption {
            name: "target",
            description: "Email address to investigate",
            required: true,
            value: String::new(),
        }]
    }

    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport> {
        let target = options.get("target").cloned().unwrap_or_default().trim().to_lowercase();
        let mut report = ModuleReport::new(self.name(), &target);

        let parts: Vec<&str> = target.split('@').collect();
        if parts.len() != 2 || parts[0].is_empty() || !parts[1].contains('.') {
            report.errors.push("Invalid email format".to_string());
            report.risk_level = "LOW".to_string();
            report.summary = "Invalid email address".to_string();
            return Ok(report);
        }

        let local = parts[0];
        let domain = parts[1];

        let disposable: HashSet<&str> = [
            "mailinator.com", "tempmail.com", "10minutemail.com", "guerrillamail.com",
            "throwaway.email", "yopmail.com", "trashmail.com",
        ].into_iter().collect();
        let roles: HashSet<&str> = [
            "admin", "info", "support", "sales", "contact", "security", "postmaster", "abuse",
        ].into_iter().collect();

        let is_disposable = disposable.contains(domain);
        let is_role = roles.contains(local);

        let resolver = Resolver::new(ResolverConfig::default(), ResolverOpts::default()).ok();
        let mut mx_list = Vec::new();
        let mut provider = "Unknown / Other".to_string();

        if let Some(res) = &resolver {
            if let Ok(mx_resp) = res.mx_lookup(domain) {
                for mx in mx_resp.iter() {
                    let exchange = mx.exchange().to_utf8().to_lowercase();
                    if exchange.contains("google") || exchange.contains("gmail") {
                        provider = "Google Workspace / Gmail".to_string();
                    } else if exchange.contains("outlook") || exchange.contains("microsoft") {
                        provider = "Microsoft 365 / Outlook".to_string();
                    } else if exchange.contains("proton") {
                        provider = "ProtonMail".to_string();
                    }
                    mx_list.push(exchange);
                }
            }
        }

        let mut spf_found = false;
        let mut dmarc_found = false;
        if let Some(res) = &resolver {
            if let Ok(txt) = res.txt_lookup(domain) {
                for record in txt.iter() {
                    let s = record.to_string();
                    if s.contains("v=spf1") {
                        spf_found = true;
                    }
                }
            }
            if let Ok(txt) = res.txt_lookup(&format!("_dmarc.{}", domain)) {
                for record in txt.iter() {
                    if record.to_string().contains("v=DMARC1") {
                        dmarc_found = true;
                    }
                }
            }
        }

        let md5_hash = format!("{:x}", md5::compute(target.as_bytes()));
        let gravatar_url = format!("https://www.gravatar.com/avatar/{}?d=404", md5_hash);
        let client = http_client();
        let gravatar_exists = client.get(&gravatar_url).send().map(|r| r.status().is_success()).unwrap_or(false);

        let mut breach_status = "Checked (no breaches or unreachable)".to_string();
        let xon_url = format!("https://api.xposedornot.com/v1/check-email/{}", target);
        if let Ok(resp) = client.get(&xon_url).send() {
            if resp.status().is_success() {
                if let Ok(body) = resp.text() {
                    if body.contains("breaches") && !body.contains("Not found") {
                        breach_status = "Potential breach found on XposedOrNot".to_string();
                        report.warnings.push("Email appeared in XposedOrNot response".to_string());
                    } else {
                        breach_status = "No breaches reported by XposedOrNot".to_string();
                    }
                }
            }
        }

        if let Ok(key) = std::env::var("EMAILREP_API_KEY") {
            if !key.is_empty() {
                let _ = client.get(format!("https://emailrep.io/{}", target)).header("Key", key).send();
            }
        }

        report.add_section(
            "Email Analysis",
            vec![
                ("Format", "Valid".to_string()),
                ("Domain", domain.to_string()),
                ("Disposable", is_disposable.to_string()),
                ("Role Account", is_role.to_string()),
                ("Provider", provider),
                ("MX Records", if mx_list.is_empty() { "None".to_string() } else { mx_list.join(", ") }),
                ("SPF", if spf_found { "Present".to_string() } else { "Missing".to_string() }),
                ("DMARC", if dmarc_found { "Present".to_string() } else { "Missing".to_string() }),
                ("Gravatar", if gravatar_exists { format!("Found ({})", gravatar_url) } else { "Not found".to_string() }),
                ("XposedOrNot", breach_status),
            ],
        );

        report.add_section(
            "Manual Investigation Links",
            vec![
                ("Epieos", "https://epieos.com/".to_string()),
                ("Hunter", format!("https://hunter.io/email-verifier/{}", target)),
                ("HIBP", "https://haveibeenpwned.com/".to_string()),
            ],
        );

        report.risk_level = if is_disposable || !report.warnings.is_empty() {
            "MEDIUM".to_string()
        } else {
            "LOW".to_string()
        };
        report.summary = format!("Email check complete for {}", target);
        Ok(report)
    }
}
