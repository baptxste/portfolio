use dioxus::prelude::*;
use crate::i18n::{tr, Language};
use crate::views::projects::all_projects;
use crate::components::graph_view::ObsidianGraphView;
use crate::Route;

#[component]
pub fn Home() -> Element {
    let lang: Signal<Language> = use_context();
    let l = lang();

    let mut projects = all_projects();
    projects.truncate(2);

    rsx! {
        div { class: "home-container",
            // Hero Section
            section { class: "home-hero",
                div { class: "hero-status-badge",
                    span { class: "status-dot" }
                    {tr(l, "Disponible — Ingénieur IA & Software", "Available — AI & Software Engineer")}
                }

                h1 { class: "hero-title",
                    "Baptiste Chachura"
                }

                p { class: "hero-role",
                    {tr(l, "Intelligence Artificielle • Systèmes Rust • MLOps & Production", "Artificial Intelligence • Rust Systems • MLOps & Production")}
                }

                p { class: "hero-subtitle",
                    {tr(
                        l,
                        "Diplômé de Centrale Marseille et du Master IAAA. Je conçois des agents autonomes, optimise des modèles de fondation et déploie des architectures logicielles distribuées et résilientes.",
                        "Graduate of Centrale Marseille and MSc in AI (IAAA). I build autonomous agents, optimize foundation models, and deploy resilient, distributed software architectures.",
                    )}
                }

                div { class: "hero-actions",
                    Link {
                        to: Route::CvPage {},
                        class: "sb-pill-green",
                        {tr(l, "Consulter mon CV", "View Resume")}
                    }
                    Link {
                        to: Route::ProjectsHome {},
                        class: "sb-pill-outline",
                        {tr(l, "Découvrir mes projets", "Explore Projects")}
                    }
                }

                div { class: "hero-socials",
                    a {
                        href: "https://github.com/baptxste",
                        target: "_blank",
                        "GitHub ↗"
                    }
                    span { "•" }
                    a {
                        href: "https://www.linkedin.com/in/baptiste-chachura",
                        target: "_blank",
                        "LinkedIn ↗"
                    }
                    span { "•" }
                    a {
                        href: "mailto:baptiste.chachura@gmail.com",
                        "Email ↗"
                    }
                }
            }

            // Expertise & Core Competencies (3 Pillars)
            section {
                div { class: "section-header",
                    div {
                        div { class: "section-eyebrow", {tr(l, "Domaines d'expertise", "Core Pillars")} }
                        h2 { class: "section-title", {tr(l, "Ce que je conçois & déploie", "Engineering & Focus Areas")} }
                    }
                    p { class: "section-desc", {tr(l, "De la recherche fondamentale à l'industrialisation à grande échelle", "From fundamental research to enterprise-scale deployment")} }
                }

                div { class: "expertise-grid",
                    // Pillar 1: AI & Agents
                    div { class: "expertise-card",
                        div {
                            span { class: "expertise-num", "01 / ARTIFICIAL INTELLIGENCE" }
                            h3 { {tr(l, "Agents IA & LLMs", "AI Agents & LLMs")} }
                            p {
                                {tr(
                                    l,
                                    "Développement d'agents autonomes, implémentation de serveurs MCP, fine-tuning de modèles compacts en local et architectures RAG adaptées aux données d'entreprise complexes.",
                                    "Autonomous agent development, MCP server implementations, local on-premise fine-tuning, and robust RAG architectures tailored for complex enterprise data.",
                                )}
                            }
                        }
                        div { class: "tech-pills",
                            span { class: "tech-pill", "PyTorch" }
                            span { class: "tech-pill", "Transformers" }
                            span { class: "tech-pill", "LangChain" }
                            span { class: "tech-pill", "MCP" }
                            span { class: "tech-pill", "PEFT" }
                        }
                    }

                    // Pillar 2: Systems & Rust
                    div { class: "expertise-card",
                        div {
                            span { class: "expertise-num", "02 / SYSTEMS & SOFTWARE" }
                            h3 { {tr(l, "Rust & Systèmes Temps Réel", "Rust & Real-Time Systems")} }
                            p {
                                {tr(
                                    l,
                                    "Conception de pipelines audio et d'inférence en Rust pour systèmes embarqués contraints (offline, faible latence), micro-services Docker avec support GPU et architectures fiables.",
                                    "Real-time audio and inference pipelines in Rust for constrained embedded systems (offline, low latency), GPU-accelerated Docker microservices, and reliable architectures.",
                                )}
                            }
                        }
                        div { class: "tech-pills",
                            span { class: "tech-pill", "Rust" }
                            span { class: "tech-pill", "Python" }
                            span { class: "tech-pill", "C++" }
                            span { class: "tech-pill", "Docker" }
                            span { class: "tech-pill", "PostgreSQL" }
                        }
                    }

                    // Pillar 3: MLOps & Production
                    div { class: "expertise-card",
                        div {
                            span { class: "expertise-num", "03 / MLOPS & PRODUCTION" }
                            h3 { {tr(l, "Production & AIOps", "Production & AIOps")} }
                            p {
                                {tr(
                                    l,
                                    "Industrialisation sur Kubernetes, observabilité avancée des agents (Langfuse, MLflow), monitoring des coûts et latences, et sécurisation applicative continue (SecDev).",
                                    "Production rollouts on Kubernetes, multi-agent observability (Langfuse, MLflow), cost and latency tracking, and continuous application security (SecDev).",
                                )}
                            }
                        }
                        div { class: "tech-pills",
                            span { class: "tech-pill", "Kubernetes" }
                            span { class: "tech-pill", "Langfuse" }
                            span { class: "tech-pill", "MLflow" }
                            span { class: "tech-pill", "CI/CD" }
                            span { class: "tech-pill", "Sysdig" }
                        }
                    }
                }
            }

            // Experience Highlights Band
            section { class: "highlight-band",
                div { class: "highlight-band-header",
                    div {
                        div { class: "highlight-badge", {tr(l, "Parcours Récent", "Recent Milestones")} }
                        h2 { {tr(l, "Impact en production & R&D", "Production Impact & Industry R&D")} }
                    }
                    Link {
                        to: Route::CvPage {},
                        class: "sb-pill-white",
                        style: "padding: 0.65rem 1.4rem; font-size: 0.8125rem; font-weight: 600; text-decoration: none;",
                        {tr(l, "Voir tout le parcours (CV) →", "View full resume →")}
                    }
                }

                div { class: "highlight-items-grid",
                    div { class: "highlight-item",
                        div {
                            div { class: "highlight-item-company", "Amundi — Fund Channel" }
                            div { class: "highlight-item-role", {tr(l, "Ingénieur IA & Innovation", "AI & Innovation Engineer")} }
                            p { class: "highlight-item-desc",
                                {tr(
                                    l,
                                    "Lead dev de la plateforme d'extraction de données de prospectus financiers (>1 000 pages) sur Kubernetes. Déploiement de serveurs MCP et d'une plateforme interne d'hébergement rapide de POCs IA.",
                                    "Lead developer for a fund prospectus data extraction platform (>1,000 pages) deployed on Kubernetes. Built MCP servers and an internal rapid AI POC hosting infrastructure.",
                                )}
                            }
                        }
                    }

                    div { class: "highlight-item",
                        div {
                            div { class: "highlight-item-company", "Airbus Helicopters" }
                            div { class: "highlight-item-role", {tr(l, "Ingénieur Machine Learning", "Machine Learning Engineer")} }
                            p { class: "highlight-item-desc",
                                {tr(
                                    l,
                                    "Pipeline audio temps réel en Rust (Whisper, wake-word) et agent conversationnel générant des requêtes SQL sur LLM on-premise sans accès internet pour systèmes embarqués.",
                                    "Real-time audio pipeline in Rust (Whisper, wake-word) and conversational agent generating SQL queries using an on-premise LLM without internet access for embedded systems.",
                                )}
                            }
                        }
                    }
                }
            }

            // Obsidian Knowledge Graph View
            section {
                div { class: "section-header",
                    div {
                        div { class: "section-eyebrow", {tr(l, "Cartographie Interactive", "Interactive Mapping")} }
                        h2 { class: "section-title", {tr(l, "Graphe de Connaissances Obsidian", "Obsidian Knowledge Graph")} }
                    }
                    p { class: "section-desc",
                        {tr(
                            l,
                            "Explorez les connexions entre les concepts et notes (zoomez, glissez les nœuds ou cliquez pour ouvrir une note).",
                            "Explore real-time connections between concepts and notes (drag nodes, zoom, or click to open a note).",
                        )}
                    }
                }
                ObsidianGraphView {}
            }

            // Featured Projects Section
            if !projects.is_empty() {
                section {
                    div { class: "section-header",
                        div {
                            div { class: "section-eyebrow", {tr(l, "Réalisations", "Portfolio")} }
                            h2 { class: "section-title", {tr(l, "Projets Sélectionnés", "Featured Projects")} }
                        }
                        Link {
                            to: Route::ProjectsHome {},
                            class: "section-more-link",
                            {tr(l, "Tous les projets →", "All projects →")}
                        }
                    }

                    div { class: "projects-preview-grid",
                        for project in &projects {
                            Link {
                                to: Route::ProjectPage { slug: project.slug.clone() },
                                class: "featured-project-card",
                                div {
                                    div { class: "project-card-header",
                                        h3 { "{project.title}" }
                                        span { class: "project-card-arrow", "→" }
                                    }
                                    p { class: "project-card-tagline", "{project.tageline}" }
                                    p { class: "project-card-desc", "{project.summary}" }
                                }
                                if !project.tags.is_empty() {
                                    div { class: "tech-pills",
                                        for tag in &project.tags {
                                            span { class: "tech-pill", "#{tag}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Contact & Conversation CTA
            section { class: "home-contact-card",
                h2 { {tr(l, "Échangeons sur vos projets", "Let's Connect")} }
                p {
                    {tr(
                        l,
                        "Vous travaillez sur des sujets d'IA appliquée, d'architecture logicielle ou souhaitez explorer des opportunités de collaboration ? N'hésitez pas à me contacter.",
                        "Working on applied AI, software architecture, or looking to collaborate on high-impact systems? Feel free to reach out.",
                    )}
                }
                div { class: "contact-actions",
                    a {
                        href: "mailto:baptiste.chachura@gmail.com",
                        class: "sb-pill-green",
                        {tr(l, "Envoyer un email", "Send an Email")}
                    }
                    a {
                        href: "https://www.linkedin.com/in/baptiste-chachura",
                        target: "_blank",
                        class: "sb-pill-outline",
                        "LinkedIn ↗"
                    }
                    a {
                        href: "https://github.com/baptxste",
                        target: "_blank",
                        class: "sb-pill-outline",
                        "GitHub ↗"
                    }
                }
            }
        }
    }
}
