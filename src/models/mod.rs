use serde::{Deserialize, Serialize};

/// Represents a node in the OSINT Framework `arf.json` tree.
/// Supports all standard and extended metadata fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsintNode {
    pub name: String,
    #[serde(rename = "type", default = "default_node_type")]
    pub node_type: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub pricing: Option<String>,
    #[serde(rename = "bestFor", default)]
    pub best_for: Option<String>,
    #[serde(default)]
    pub input: Option<String>,
    #[serde(default)]
    pub output: Option<String>,
    #[serde(default)]
    pub opsec: Option<String>,
    #[serde(rename = "opsecNote", default)]
    pub opsec_note: Option<String>,
    #[serde(rename = "localInstall", default)]
    pub local_install: Option<String>,
    #[serde(rename = "googleDork", default)]
    pub google_dork: Option<String>,
    #[serde(default)]
    pub registration: Option<bool>,
    #[serde(rename = "editUrl", default)]
    pub edit_url: Option<String>,
    #[serde(default)]
    pub children: Option<Vec<OsintNode>>,
}

fn default_node_type() -> String {
    "url".to_string()
}

impl OsintNode {
    pub fn is_folder(&self) -> bool {
        self.node_type == "folder" || self.children.as_ref().is_some_and(|c| !c.is_empty())
    }

    pub fn is_local_tool(&self) -> bool {
        self.name.contains("(T)") || self.local_install.is_some()
    }

    pub fn requires_registration(&self) -> bool {
        self.name.contains("(R)") || self.registration == Some(true)
    }

    pub fn is_google_dork(&self) -> bool {
        self.name.contains("(D)") || self.google_dork.is_some()
    }

    pub fn is_manual(&self) -> bool {
        self.name.contains("(M)")
    }

    pub fn is_free(&self) -> bool {
        match self.pricing.as_deref() {
            Some(p) => p.to_lowercase().contains("free") && !p.to_lowercase().contains("paid"),
            None => true,
        }
    }

    /// Returns a list of marker tags present on this tool: (T), (R), (D), (M).
    pub fn badges(&self) -> Vec<&'static str> {
        let mut b = Vec::new();
        if self.is_local_tool() {
            b.push("(T)");
        }
        if self.requires_registration() {
            b.push("(R)");
        }
        if self.is_google_dork() {
            b.push("(D)");
        }
        if self.is_manual() {
            b.push("(M)");
        }
        b
    }
}

/// Flattened representation of a node for fast rendering and searching.
#[derive(Debug, Clone)]
pub struct FlatNode {
    /// Unique path key built from ancestor names.
    pub id: String,
    pub depth: usize,
    pub category_path: String,
    pub node: OsintNode,
}

/// Metadata accompanying the loaded dataset.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetMeta {
    pub source: String,
    pub last_updated: String,
    pub total_tools: usize,
    pub total_categories: usize,
}
