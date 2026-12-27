use crate::models::FlatNode;
use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    All,
    FreeOnly,
    LocalTools,   // (T)
    Registration, // (R)
    GoogleDorks,  // (D)
    Favorites,
}

impl FilterMode {
    pub fn label(&self) -> &'static str {
        match self {
            FilterMode::All => "الكل / All",
            FilterMode::FreeOnly => "مجاني / Free",
            FilterMode::LocalTools => "محلي (T)",
            FilterMode::Registration => "تسجيل (R)",
            FilterMode::GoogleDorks => "Dorks (D)",
            FilterMode::Favorites => "المفضلة ★",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            FilterMode::All => FilterMode::FreeOnly,
            FilterMode::FreeOnly => FilterMode::LocalTools,
            FilterMode::LocalTools => FilterMode::Registration,
            FilterMode::Registration => FilterMode::GoogleDorks,
            FilterMode::GoogleDorks => FilterMode::Favorites,
            FilterMode::Favorites => FilterMode::All,
        }
    }
}

/// Filters and fuzzy-searches flattened nodes.
pub fn filter_nodes(
    all_nodes: &[FlatNode],
    query: &str,
    mode: FilterMode,
    favorites: &HashSet<String>,
) -> Vec<FlatNode> {
    let matcher = SkimMatcherV2::default();
    let trimmed = query.trim();

    let mut scored: Vec<(i64, FlatNode)> = all_nodes
        .iter()
        .filter(|item| {
            // Skip folders when filtering or searching
            if (mode != FilterMode::All || !trimmed.is_empty()) && item.node.is_folder() {
                return false;
            }
            match mode {
                FilterMode::All => true,
                FilterMode::FreeOnly => item.node.is_free(),
                FilterMode::LocalTools => item.node.is_local_tool(),
                FilterMode::Registration => item.node.requires_registration(),
                FilterMode::GoogleDorks => item.node.is_google_dork(),
                FilterMode::Favorites => favorites.contains(&item.id),
            }
        })
        .filter_map(|item| {
            if trimmed.is_empty() {
                return Some((0, item.clone()));
            }
            let haystack = format!(
                "{} {} {} {}",
                item.node.name,
                item.node.description.as_deref().unwrap_or(""),
                item.category_path,
                item.node.url.as_deref().unwrap_or("")
            );
            matcher
                .fuzzy_match(&haystack, trimmed)
                .map(|score| (score, item.clone()))
        })
        .collect();

    if !trimmed.is_empty() {
        scored.sort_by(|a, b| b.0.cmp(&a.0));
    }

    scored.into_iter().map(|(_, n)| n).collect()
}
