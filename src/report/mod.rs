use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSection {
    pub title: String,
    pub rows: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleReport {
    pub module: String,
    pub target: String,
    pub risk_level: String,
    pub summary: String,
    pub sections: Vec<ReportSection>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

impl ModuleReport {
    pub fn new(module: impl Into<String>, target: impl Into<String>) -> Self {
        Self {
            module: module.into(),
            target: target.into(),
            risk_level: "INFO".to_string(),
            summary: String::new(),
            sections: Vec::new(),
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }

    pub fn add_section(&mut self, title: impl Into<String>, rows: Vec<(&str, String)>) {
        self.sections.push(ReportSection {
            title: title.into(),
            rows: rows.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        });
    }

    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self).context("Failed to serialize report to JSON")
    }

    pub fn print_colored(&self) {
        println!("[1;36m[*] Module: {} | Target: {}[0m", self.module, self.target);
        println!("{}", "=".repeat(64));

        for sec in &self.sections {
            println!("
[1;34m[{}] [0m", sec.title);
            for (k, v) in &sec.rows {
                println!("  {:<22} : {}", k, v);
            }
        }

        for w in &self.warnings {
            println!("[1;33m[!] {}[0m", w);
        }
        for e in &self.errors {
            println!("[1;31m[-] {}[0m", e);
        }

        println!("{}", "-".repeat(64));
        let color = match self.risk_level.as_str() {
            "HIGH" | "CRITICAL" => "1;31",
            "MEDIUM" => "1;33",
            "LOW" => "1;32",
            _ => "1;36",
        };
        println!(
            "[{}m[+] Risk: {} | Summary: {}[0m",
            color, self.risk_level, self.summary
        );
    }

    pub fn save_to_file(&self, path: &str, as_json: bool) -> Result<()> {
        let content = if as_json {
            self.to_json()?
        } else {
            self.to_plain_text()
        };
        let p = Path::new(path);
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).ok();
            }
        }
        fs::write(p, content).with_context(|| format!("Failed to write report to {}", path))?;
        Ok(())
    }

    pub fn to_plain_text(&self) -> String {
        let mut out = format!("Module: {} | Target: {}
", self.module, self.target);
        for sec in &self.sections {
            out.push_str(&format!("
[{}]
", sec.title));
            for (k, v) in &sec.rows {
                out.push_str(&format!("  {:<22} : {}
", k, v));
            }
        }
        for w in &self.warnings {
            out.push_str(&format!("[!] {}
", w));
        }
        for e in &self.errors {
            out.push_str(&format!("[-] {}
", e));
        }
        out.push_str(&format!("Risk: {} | Summary: {}
", self.risk_level, self.summary));
        out
    }
}
