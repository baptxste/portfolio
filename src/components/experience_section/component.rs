use dioxus::prelude::*;
use crate::i18n::{tr, Language};

#[derive(Clone, PartialEq)]
pub struct ExperienceEntry {
    /// Optionnel: chemin vers une image de logo (ex: "/assets/company-logo.svg")
    pub logo: Option<String>,
    /// Texte court de fallback pour le logo (ex: "AC", "RT", "ST")
    pub logo_fallback: &'static str,
    /// Titre du poste / Rôle
    pub role_fr: &'static str,
    pub role_en: &'static str,
    /// Nom de l'entreprise ou organisme
    pub company: &'static str,
    /// Lien externe ou interne optionnel pour l'entreprise
    pub company_url: Option<&'static str>,
    /// Période / Dates (ex: "Sept. 2024 — Présent")
    pub period_fr: &'static str,
    pub period_en: &'static str,
    /// Localisation optionnelle (ex: "Paris, France" ou "Télétravail")
    pub location: Option<&'static str>,
    /// Description détaillée (5-10 lignes, supporte les liens [label](url), le gras **texte** et puces -)
    pub description_fr: &'static str,
    pub description_en: &'static str,
    /// Tags de compétences / technologies
    pub tags: Vec<&'static str>,
}

#[derive(PartialEq)]
enum InlineToken {
    Text(String),
    Bold(String),
    Link { label: String, url: String },
}

fn parse_inline(input: &str) -> Vec<InlineToken> {
    let mut tokens = Vec::new();
    let mut remaining = input;

    while !remaining.is_empty() {
        if let Some(open_bracket) = remaining.find('[') {
            if let Some(close_bracket) = remaining[open_bracket..].find(']') {
                let close_bracket_idx = open_bracket + close_bracket;
                if remaining[close_bracket_idx..].starts_with("](") {
                    if let Some(close_paren) = remaining[close_bracket_idx + 2..].find(')') {
                        let close_paren_idx = close_bracket_idx + 2 + close_paren;
                        let before = &remaining[..open_bracket];
                        if !before.is_empty() {
                            parse_bold_into(before, &mut tokens);
                        }
                        let label = &remaining[open_bracket + 1..close_bracket_idx];
                        let url = &remaining[close_bracket_idx + 2..close_paren_idx];
                        tokens.push(InlineToken::Link {
                            label: label.to_string(),
                            url: url.to_string(),
                        });
                        remaining = &remaining[close_paren_idx + 1..];
                        continue;
                    }
                }
            }
        }

        parse_bold_into(remaining, &mut tokens);
        break;
    }

    tokens
}

fn parse_bold_into(input: &str, tokens: &mut Vec<InlineToken>) {
    for (i, part) in input.split("**").enumerate() {
        if !part.is_empty() {
            if i % 2 == 1 {
                tokens.push(InlineToken::Bold(part.to_string()));
            } else {
                tokens.push(InlineToken::Text(part.to_string()));
            }
        }
    }
}

fn render_inline(input: &str) -> Element {
    let tokens = parse_inline(input);
    rsx! {
        for token in tokens {
            match token {
                InlineToken::Text(t) => rsx! { "{t}" },
                InlineToken::Bold(b) => rsx! { strong { "{b}" } },
                InlineToken::Link { label, url } => {
                    let is_external = url.starts_with("http");
                    rsx! {
                        a {
                            href: "{url}",
                            target: if is_external { "_blank" } else { "_self" },
                            rel: if is_external { "noopener noreferrer" } else { "" },
                            "{label}"
                            if is_external { " ↗" }
                        }
                    }
                }
            }
        }
    }
}

enum DescBlock {
    Paragraph(String),
    BulletList(Vec<String>),
}

fn parse_desc_blocks(desc: &str) -> Vec<DescBlock> {
    let mut blocks = Vec::new();
    let mut current_bullets = Vec::new();
    let mut current_para = Vec::new();

    for line in desc.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current_para.is_empty() {
                blocks.push(DescBlock::Paragraph(current_para.join(" ")));
                current_para.clear();
            }
            continue;
        }

        if let Some(item) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            if !current_para.is_empty() {
                blocks.push(DescBlock::Paragraph(current_para.join(" ")));
                current_para.clear();
            }
            current_bullets.push(item.to_string());
        } else {
            if !current_bullets.is_empty() {
                blocks.push(DescBlock::BulletList(std::mem::take(&mut current_bullets)));
            }
            current_para.push(trimmed.to_string());
        }
    }

    if !current_para.is_empty() {
        blocks.push(DescBlock::Paragraph(current_para.join(" ")));
    }
    if !current_bullets.is_empty() {
        blocks.push(DescBlock::BulletList(current_bullets));
    }

    blocks
}

fn render_rich_desc(desc: &str) -> Element {
    let blocks = parse_desc_blocks(desc);

    rsx! {
        for block in blocks {
            match block {
                DescBlock::Paragraph(p) => rsx! {
                    p { {render_inline(&p)} }
                },
                DescBlock::BulletList(items) => rsx! {
                    ul { class: "experience-bullet-list",
                        for item in items {
                            li { class: "experience-bullet-item",
                                {render_inline(&item)}
                            }
                        }
                    }
                },
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ExperienceSectionProps {
    pub l: Language,
    #[props(default = "Expérience")]
    pub title_fr: &'static str,
    #[props(default = "Experience")]
    pub title_en: &'static str,
    pub entries: Vec<ExperienceEntry>,
}

#[component]
pub fn ExperienceSection(props: ExperienceSectionProps) -> Element {
    let l = props.l;

    rsx! {
        section { class: "experience-section",
            div { class: "experience-header",
                h3 {
                    {tr(l, props.title_fr, props.title_en)}
                }
            }

            div { class: "experience-list",
                for entry in props.entries.iter() {
                    div { class: "experience-card",
                        // Colonne Logo (Logo image ou badge d'initiales)
                        div { class: "experience-logo-box",
                            if let Some(ref logo_src) = entry.logo {
                                img {
                                    class: "experience-logo-img",
                                    src: "{logo_src}",
                                    alt: "{entry.company} logo",
                                }
                            } else {
                                span { class: "experience-logo-fallback", "{entry.logo_fallback}" }
                            }
                        }

                        // Colonne Contenu Principal
                        div { class: "experience-content",
                            div { class: "experience-top-row",
                                div { class: "experience-title-group",
                                    h4 { class: "experience-role",
                                        {tr(l, entry.role_fr, entry.role_en)}
                                    }
                                    div { class: "experience-company-row",
                                        if let Some(url) = entry.company_url {
                                            a {
                                                href: "{url}",
                                                target: if url.starts_with("http") { "_blank" } else { "_self" },
                                                rel: if url.starts_with("http") { "noopener noreferrer" } else { "" },
                                                class: "experience-company",
                                                "{entry.company}"
                                                if url.starts_with("http") { " ↗" }
                                            }
                                        } else {
                                            span { class: "experience-company", "{entry.company}" }
                                        }

                                        if let Some(loc) = entry.location {
                                            span { class: "experience-location", "• {loc}" }
                                        }
                                    }
                                }

                                span { class: "experience-period-badge",
                                    {tr(l, entry.period_fr, entry.period_en)}
                                }
                            }

                            // Description (5 à 10 lignes avec liens et formatage)
                            div { class: "experience-desc",
                                {render_rich_desc(tr(l, entry.description_fr, entry.description_en))}
                            }

                            // Tags technologiques
                            if !entry.tags.is_empty() {
                                div { class: "experience-tags",
                                    for tag in &entry.tags {
                                        span { class: "experience-tag-pill", "{tag}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
