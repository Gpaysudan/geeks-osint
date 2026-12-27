use crate::modules::{http_client, ModuleOption, OsintModule};
use crate::report::ModuleReport;
use anyhow::Result;
use std::collections::BTreeMap;
use std::thread;

pub struct UsernameModule;

impl OsintModule for UsernameModule {
    fn name(&self) -> &'static str {
        "username"
    }

    fn description(&self) -> &'static str {
        "Concurrent HTTP status checks for a username across major platforms"
    }

    fn default_options(&self) -> Vec<ModuleOption> {
        vec![ModuleOption {
            name: "target",
            description: "Username to search",
            required: true,
            value: String::new(),
        }]
    }

    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport> {
        let user = options.get("target").cloned().unwrap_or_default().trim().to_string();
        let mut report = ModuleReport::new(self.name(), &user);

        if user.is_empty() {
            report.errors.push("Missing required option: target".to_string());
            return Ok(report);
        }

        let platforms = [
            ("GitHub", format!("https://github.com/{}", user)),
            ("GitLab", format!("https://gitlab.com/{}", user)),
            ("Reddit", format!("https://www.reddit.com/user/{}", user)),
            ("X", format!("https://x.com/{}", user)),
            ("Instagram", format!("https://www.instagram.com/{}/", user)),
            ("TikTok", format!("https://www.tiktok.com/@{}", user)),
            ("YouTube", format!("https://www.youtube.com/@{}", user)),
            ("Telegram", format!("https://t.me/{}", user)),
        ];

        let mut handles = Vec::new();
        for (name, url) in platforms {
            handles.push(thread::spawn(move || {
                let client = http_client();
                let status = match client.get(&url).send() {
                    Ok(r) => {
                        let code = r.status().as_u16();
                        if (200..300).contains(&code) {
                            format!("FOUND ({}) - {}", code, url)
                        } else if code == 404 {
                            format!("NOT FOUND (404) - {}", url)
                        } else {
                            format!("CHECK ({}) - {}", code, url)
                        }
                    }
                    Err(_) => format!("TIMEOUT/ERR - {}", url),
                };
                (name, status)
            }));
        }

        let mut rows = Vec::new();
        let mut found_count = 0usize;
        for h in handles {
            if let Ok((name, status)) = h.join() {
                if status.starts_with("FOUND") {
                    found_count += 1;
                }
                rows.push((name, status));
            }
        }

        report.add_section("Platform Checks", rows);
        report.risk_level = "INFO".to_string();
        report.summary = format!("Found {} positive HTTP hits for '{}'", found_count, user);
        Ok(report)
    }
}
