use crate::config::AppConfig;
use crate::models::{DatasetMeta, FlatNode, OsintNode};
use anyhow::{Context, Result};
use chrono::Local;
use std::fs;
use std::time::Duration;
use thiserror::Error;

/// Embedded offline fallback copy of `arf.json`.
pub const EMBEDDED_ARF_JSON: &str = include_str!("../../data/arf.json");

/// Official raw GitHub URL for OSINT Framework's `arf.json`.
pub const ARF_REMOTE_URL: &str =
    "https://raw.githubusercontent.com/lockfale/OSINT-Framework/master/public/arf.json";

#[derive(Error, Debug)]
pub enum DataError {
    #[error("فشل تحليل ملف JSON / Failed to parse arf.json: {0}")]
    ParseError(#[from] serde_json::Error),
    #[error("فشل تحميل البيانات من الإنترنت / Network error: {0}")]
    NetworkError(#[from] reqwest::Error),
}

/// Loads `arf.json` from the user's config directory if updated locally,
/// otherwise falls back to the embedded offline copy.
pub fn load_dataset(config: &AppConfig) -> Result<(OsintNode, DatasetMeta)> {
    let local_path = AppConfig::local_arf_file()?;
    let (raw, source) = if local_path.exists() {
        let content = fs::read_to_string(&local_path)
            .with_context(|| "فشل قراءة النسخة المحلية من arf.json")?;
        (content, "Local Cache".to_string())
    } else {
        (EMBEDDED_ARF_JSON.to_string(), "Embedded Offline".to_string())
    };

    let root: OsintNode = serde_json::from_str(&raw).map_err(DataError::ParseError)?;
    let (tools, cats) = count_nodes(&root);
    let last_updated = config
        .last_updated
        .clone()
        .unwrap_or_else(|| "Offline Snapshot".to_string());

    Ok((
        root,
        DatasetMeta {
            source,
            last_updated,
            total_tools: tools,
            total_categories: cats,
        },
    ))
}

/// Downloads the latest `arf.json` from GitHub and saves it locally.
pub fn update_dataset(config: &mut AppConfig) -> Result<DatasetMeta> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("geeks-osint/0.1.0")
        .build()?;

    let resp = client
        .get(ARF_REMOTE_URL)
        .send()
        .map_err(DataError::NetworkError)?
        .error_for_status()
        .map_err(DataError::NetworkError)?;

    let body = resp.text().map_err(DataError::NetworkError)?;
    // Validate JSON before overwriting
    let root: OsintNode = serde_json::from_str(&body).map_err(DataError::ParseError)?;

    let path = AppConfig::local_arf_file()?;
    fs::write(&path, &body)
        .with_context(|| format!("فشل حفظ arf.json في {:?}", path))?;

    let now = Local::now().format("%Y-%m-%d %H:%M").to_string();
    config.last_updated = Some(now.clone());
    config.save()?;

    let (tools, cats) = count_nodes(&root);
    Ok(DatasetMeta {
        source: "GitHub (Updated)".to_string(),
        last_updated: now,
        total_tools: tools,
        total_categories: cats,
    })
}

/// Flattens the tree into a list of tools and folders.
pub fn flatten_all(root: &OsintNode) -> Vec<FlatNode> {
    let mut out = Vec::new();
    if let Some(children) = &root.children {
        for child in children {
            flatten_recursive(child, 0, "", &mut out);
        }
    }
    out
}

fn flatten_recursive(node: &OsintNode, depth: usize, parent_path: &str, out: &mut Vec<FlatNode>) {
    let path = if parent_path.is_empty() {
        node.name.clone()
    } else {
        format!("{} > {}", parent_path, node.name)
    };
    out.push(FlatNode {
        id: path.clone(),
        depth,
        category_path: parent_path.to_string(),
        node: node.clone(),
    });
    if let Some(children) = &node.children {
        for child in children {
            flatten_recursive(child, depth + 1, &path, out);
        }
    }
}

fn count_nodes(node: &OsintNode) -> (usize, usize) {
    let mut tools = 0;
    let mut cats = 0;
    if node.is_folder() {
        cats += 1;
        if let Some(children) = &node.children {
            for c in children {
                let (t, k) = count_nodes(c);
                tools += t;
                cats += k;
            }
        }
    } else {
        tools += 1;
    }
    (tools, cats)
}
