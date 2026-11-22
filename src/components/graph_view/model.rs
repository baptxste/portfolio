use std::collections::{HashMap, HashSet};
use crate::content::VaultIndex;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct GraphNode {
    pub id: String,
    pub title: String,
    pub folder: String,
    pub tags: Vec<String>,
    pub degree: usize,
    pub group: String,  // primary tag name (for tooltip)
    pub color: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct GraphLink {
    pub source: String,
    pub target: String,
    pub kind: String, // "backlink", "tag", "folder"
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct TagColor {
    pub tag: String,
    pub color: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct GraphData {
    pub nodes: Vec<GraphNode>,
    pub links: Vec<GraphLink>,
    pub tag_colors: Vec<TagColor>,
}

/// Tags à ignorer pour la coloration (trop génériques ou meta)
const IGNORED_TAGS: &[&str] = &["todo", "liens", "index"];

/// Palette de couleurs pour les tags (8 couleurs distinctes)
const PALETTE: &[&str] = &[
    "#00754A", // Starbucks green
    "#cba258", // Gold
    "#e06c75", // Coral
    "#3b82f6", // Blue
    "#0ea5e9", // Cyan
    "#8b5cf6", // Purple
    "#f59e0b", // Amber
    "#10b981", // Emerald
];

pub fn generate_graph_data(index: &VaultIndex) -> GraphData {
    let mut links = Vec::new();
    let mut link_set = HashSet::new();
    let mut degrees: HashMap<String, usize> = HashMap::new();

    // 1. Liens explicites (Backlinks créés par build.rs)
    for (slug, note) in index.iter() {
        for bl in &note.backlinks {
            let key = if slug < &bl.slug {
                format!("{}:{}", slug, bl.slug)
            } else {
                format!("{}:{}", bl.slug, slug)
            };
            if link_set.insert(key) {
                links.push(GraphLink {
                    source: bl.slug.clone(),
                    target: slug.clone(),
                    kind: "backlink".to_string(),
                });
                *degrees.entry(slug.clone()).or_insert(0) += 1;
                *degrees.entry(bl.slug.clone()).or_insert(0) += 1;
            }
        }
    }

    // 2. Connexions par tags partagés (constellations thématiques Obsidian)
    let mut tag_to_slugs: HashMap<&str, Vec<&str>> = HashMap::new();
    for (slug, note) in index.iter() {
        for tag in &note.tags {
            if !IGNORED_TAGS.contains(&tag.as_str()) {
                tag_to_slugs.entry(tag.as_str()).or_default().push(slug.as_str());
            }
        }
    }

    for (_tag, slugs) in &tag_to_slugs {
        if slugs.len() >= 2 && slugs.len() <= 7 {
            for i in 0..slugs.len() {
                for j in (i + 1)..slugs.len() {
                    let s1 = slugs[i];
                    let s2 = slugs[j];
                    let key = if s1 < s2 {
                        format!("{}:{}", s1, s2)
                    } else {
                        format!("{}:{}", s2, s1)
                    };
                    if link_set.insert(key) {
                        links.push(GraphLink {
                            source: s1.to_string(),
                            target: s2.to_string(),
                            kind: "tag".to_string(),
                        });
                        *degrees.entry(s1.to_string()).or_insert(0) += 1;
                        *degrees.entry(s2.to_string()).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    // 3. Connexions par sous-dossiers spécifiques
    let mut folder_to_slugs: HashMap<&str, Vec<&str>> = HashMap::new();
    for (slug, note) in index.iter() {
        if !note.folder.is_empty() && note.folder != "Divers" {
            folder_to_slugs.entry(note.folder.as_str()).or_default().push(slug.as_str());
        }
    }

    for (_folder, slugs) in folder_to_slugs {
        if slugs.len() >= 2 && slugs.len() <= 6 {
            for i in 0..slugs.len() {
                for j in (i + 1)..slugs.len() {
                    let s1 = slugs[i];
                    let s2 = slugs[j];
                    let key = if s1 < s2 {
                        format!("{}:{}", s1, s2)
                    } else {
                        format!("{}:{}", s2, s1)
                    };
                    if link_set.insert(key) {
                        links.push(GraphLink {
                            source: s1.to_string(),
                            target: s2.to_string(),
                            kind: "folder".to_string(),
                        });
                        *degrees.entry(s1.to_string()).or_insert(0) += 1;
                        *degrees.entry(s2.to_string()).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    // --- Coloration par tags ---
    // Fréquence de chaque tag (hors ignorés)
    let mut tag_freq: HashMap<&str, usize> = HashMap::new();
    for (_, note) in index.iter() {
        for tag in &note.tags {
            if !IGNORED_TAGS.contains(&tag.as_str()) {
                *tag_freq.entry(tag.as_str()).or_insert(0) += 1;
            }
        }
    }

    // Tri des tags par fréquence décroissante
    let mut sorted_tags: Vec<(&str, usize)> = tag_freq.into_iter().collect();
    sorted_tags.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

    // Association tag -> couleur de palette
    let tag_color_map: HashMap<&str, &str> = sorted_tags
        .iter()
        .enumerate()
        .map(|(i, (tag, _))| (*tag, PALETTE[i % PALETTE.len()]))
        .collect();

    // tag_colors pour la légende : uniquement les tags présents dans le graphe
    // (au moins 2 notes ou liés par tag)
    let used_tags: HashSet<&str> = tag_to_slugs
        .iter()
        .filter(|(_, slugs)| slugs.len() >= 2)
        .map(|(tag, _)| *tag)
        .collect();

    let tag_colors: Vec<TagColor> = sorted_tags
        .iter()
        .filter(|(tag, _)| used_tags.contains(*tag))
        .map(|(tag, _)| TagColor {
            tag: tag.to_string(),
            color: tag_color_map.get(*tag).unwrap_or(&"#64748b").to_string(),
        })
        .collect();

    // Construction des nœuds
    let mut nodes = Vec::new();
    for (slug, note) in index.iter() {
        // Couleur et groupe basés sur le tag primaire (1er tag non ignoré)
        let primary_tag = note.tags.iter()
            .find(|t| !IGNORED_TAGS.contains(&t.as_str()));

        let (group, color) = match primary_tag {
            Some(tag) => {
                let color = tag_color_map.get(tag.as_str()).unwrap_or(&"#64748b");
                (tag.as_str(), *color)
            }
            None => ("other", "#64748b"),
        };

        nodes.push(GraphNode {
            id: slug.clone(),
            title: note.title.clone(),
            folder: note.folder.clone(),
            tags: note.tags.clone(),
            degree: *degrees.get(slug).unwrap_or(&0),
            group: group.to_string(),
            color: color.to_string(),
        });
    }

    // Tri stable pour consistance
    nodes.sort_by(|a, b| a.id.cmp(&b.id));

    GraphData { nodes, links, tag_colors }
}
