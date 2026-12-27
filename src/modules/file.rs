use crate::modules::{ModuleOption, OsintModule};
use crate::report::ModuleReport;
use anyhow::Result;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub struct FileModule;

impl OsintModule for FileModule {
    fn name(&self) -> &'static str {
        "file"
    }

    fn description(&self) -> &'static str {
        "Magic-byte file type, MD5/SHA256 hashes, image EXIF metadata, and VirusTotal hash link"
    }

    fn default_options(&self) -> Vec<ModuleOption> {
        vec![ModuleOption {
            name: "target",
            description: "Path to local file",
            required: true,
            value: String::new(),
        }]
    }

    fn run(&self, options: &BTreeMap<String, String>) -> Result<ModuleReport> {
        let path_str = options.get("target").cloned().unwrap_or_default().trim().to_string();
        let mut report = ModuleReport::new(self.name(), &path_str);

        let path = Path::new(&path_str);
        let bytes = match fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                report.errors.push(format!("Failed to read file: {}", e));
                return Ok(report);
            }
        };

        let magic = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
            "PNG Image"
        } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            "JPEG Image"
        } else if bytes.starts_with(b"%PDF-") {
            "PDF Document"
        } else if bytes.starts_with(b"PK") {
            "ZIP / Office Archive"
        } else if bytes.starts_with(b"MZ") {
            "PE / Windows Executable"
        } else {
            "Unknown / Binary"
        };

        let md5_hex = format!("{:x}", md5::compute(&bytes));
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let sha256_hex = format!("{:x}", hasher.finalize());

        let mut exif_summary = "N/A".to_string();
        if magic.contains("JPEG") {
            let mut cursor = std::io::Cursor::new(&bytes);
            if let Ok(exif_data) = exif::Reader::new().read_from_container(&mut cursor) {
                let mut fields = Vec::new();
                for field in exif_data.fields() {
                    let tag = format!("{:?}", field.tag);
                    if tag.contains("Model") || tag.contains("DateTime") || tag.contains("GPS") {
                        fields.push(format!("{}={}", tag, field.display_value().with_unit(&exif_data)));
                    }
                }
                if !fields.is_empty() {
                    exif_summary = fields.join(" | ");
                }
            }
        }

        report.add_section(
            "File Metadata",
            vec![
                ("Size (bytes)", bytes.len().to_string()),
                ("Magic Type", magic.to_string()),
                ("MD5", md5_hex),
                ("SHA-256", sha256_hex.clone()),
                ("EXIF", exif_summary),
                ("VirusTotal", format!("https://www.virustotal.com/gui/file/{}", sha256_hex)),
            ],
        );

        report.risk_level = if magic.contains("Executable") {
            "MEDIUM".to_string()
        } else {
            "INFO".to_string()
        };
        report.summary = format!("Analyzed {} ({} bytes)", magic, bytes.len());
        Ok(report)
    }
}
