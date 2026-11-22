use dioxus::prelude::*;
use crate::i18n::{tr, Language};
use crate::components::{
    experience_section::{ExperienceEntry, ExperienceSection},
    tag_list::TagList,
    timeline_section::{TimelineEntry, TimelineSection}
};

const LOGO_AIRBUS: Asset = asset!("/assets/images/logo_airbus_blue.png");
const LOGO_AMUNDI: Asset = asset!("/assets/images/logo_amundi.png");
const CV_FR: Asset = asset!("/resume/cv_chachura.pdf");
const CV_EN: Asset = asset!("/resume/resume_chachura.pdf");

fn cv_from_lang(l: Language) -> String {
    match l {
        Language::Fr => CV_FR.to_string(),
        Language::En => CV_EN.to_string(),
    }
}
#[component]
pub fn CvPage() -> Element {
    let lang: Signal<Language> = use_context();
    let l = lang();
    let mut show_pdf_embed = use_signal(|| true);

    let cv_url = cv_from_lang(l);
    let cv_filename = "CV-Baptiste-Chachura.pdf";

    rsx! {
        div { class: "cv-container",
            // Header Bar & Download Action
            header { class: "cv-header-card",
                div { class: "cv-header-title",
                    div { class: "hero-badge",
                        {tr(l, "Curriculum Vitae", "Curriculum Vitae")}
                    }
                    h1 { "Baptiste Chachura" }
                    p { {tr(l, "Visualisateur & Téléchargement du CV", "Resume Viewer & Download")} }
                }

                div { class: "cv-header-actions",
                    button {
                        class: "sb-pill-outline",
                        onclick: move |_| show_pdf_embed.set(!show_pdf_embed()),
                        if show_pdf_embed() {
                            {tr(l, "Masquer le lecteur PDF", "Hide PDF Reader")}
                        } else {
                            {tr(l, "Afficher le lecteur PDF", "Show PDF Reader")}
                        }
                    }

                    a {
                        href: "{cv_url}",
                        download: cv_filename,
                        target: "_blank",
                        class: "sb-pill-green",
                        style: "display: inline-flex; align-items: center; gap: 0.5rem;",
                        svg {
                            width: "16",
                            height: "16",
                            fill: "none",
                            stroke: "currentColor",
                            view_box: "0 0 24 24",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                                d: "M12 10v6m0 0l-3-3m3 3l3-3m2 8H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"
                            }
                        }
                        {tr(l, "Télécharger le PDF", "Download PDF")}
                    }
                }
            }

            // PDF Viewer Container (conservé dans le DOM avec display: none pour éviter le bug de rechargement du plugin PDF navigateur)
            div {
                class: "cv-pdf-embed-card",
                style: if show_pdf_embed() { "" } else { "display: none;" },

                div { class: "pdf-header",
                    span { {tr(l, "Aperçu du CV (PDF)", "Resume Preview (PDF)")} }
                    a {
                        href: "{cv_url}",
                        target: "_blank",
                        style: "color: var(--text-link); font-weight: 600;",
                        {tr(l, "Ouvrir dans un nouvel onglet ↗", "Open in new tab ↗")}
                    }
                }
                object {
                    data: "{cv_url}",
                    r#type: "application/pdf",
                    class: "pdf-object",
                    div { style: "text-align: center; padding: 5rem 1rem;",
                        p { style: "color: var(--text-soft); font-size: 0.875rem; margin-bottom: 1rem;",
                            {tr(l, "Votre navigateur ne peut pas afficher directement ce PDF.", "Your browser cannot display this PDF directly.")}
                        }
                        a {
                            href: "{cv_url}",
                            download: cv_filename,
                            class: "sb-pill-green",
                            style: "padding: 0.625rem 1.25rem; display: inline-block;",
                            {tr(l, "Télécharger le PDF", "Download PDF")}
                        }
                    }
                }
            }

            // Web Structured CV Presentation
            div { class: "cv-body-card",
                // Profile & Info Header
                div { class: "cv-profile-section",
                    div { class: "cv-profile-info",
                        h2 { "Baptiste Chachura" }
                        p { class: "cv-profile-role",
                            {tr(l, "Étudiant & Développeur Software / Web", "Student & Software / Web Developer")}
                        }
                        p { class: "cv-profile-desc",
                            {tr(l, "Passionné par l'architecture logicielle, le développement en Rust, les technologies web modernes et la modélisation mathématique.", "Passionate about software architecture, Rust development, modern web technologies, and mathematical modeling.")}
                        }
                    }
                    div { class: "cv-contact-box",
                        div { class: "contact-row",
                            span { class: "contact-label", "EMAIL:" }
                            a { href: "mailto:baptiste.chachura@gmail.com", style: "color: var(--text-link); font-weight: 600;", "baptiste.chachura@gmail.com" }
                        }
                        div { class: "contact-row",
                            span { class: "contact-label", {tr(l, "LOCALISATION:", "LOCATION:")} }
                            span { "France" }
                        }
                        div { class: "contact-row",
                            span { class: "contact-label", "STATUT:" }
                            span { style: "color: var(--text-link); font-weight: 700;", "Disponible" }
                        }
                    }
                }

                // Bloc Expérience (Pleine largeur sur ordinateur !)
                ExperienceSection {
                    l: l,
                    entries: vec![
                        ExperienceEntry {
                            logo: Some(LOGO_AMUNDI.to_string()),
                            logo_fallback: "AMUNDI",
                            role_fr: "Ingénieur IA et Innovation",
                            role_en: "Innovation and AI Engineer",
                            company: "Amundi - Fund Channel",
                            company_url: Some("https://amundi.com"),
                            period_fr: "10/2025 —",
                            period_en: "10/2025 —",
                            location: Some("Luxembourg, Luxembourg"),
                            description_fr: "Ingénieur IA et Innovation : étude des besoins métiers, création de POC (proof of concept) basés sur l'IA, industrialisation en production, formation des équipes IT et métiers aux outils d'IA, et accompagnement du changement au sein du service IT.\n\n**Étude des besoins et POC**\n- Développement d'un outil de recherche par similarité sémantique dans des documents non structurés (approche proche de GLiNER)\n- Développement d'un harnais pour agent IA de développement en ligne de commande (CLI)\n- Développement d'une application de profiling de prospects\n- Développement de plusieurs serveurs MCP\n\n**Mise en production**\n- Lead dev et mise en production d'une application d'extraction de données structurées depuis des prospectus (documents financiers PDF pouvant dépasser 1 000 pages) : application complète front/back avec panneau d'administration, panneau de monitoring, gestion multi-rôles (SSO) et déploiement sur **Kubernetes**\n- SecDev : suivi et correction des vulnérabilités des applications via plusieurs outils (Sysdig, Black Duck, etc.)\n- AIOps : monitoring de plusieurs agents avec Langfuse, suivi des coûts et versioning des agents\n- Lead dev et déploiement d'une plateforme IA fournissant un environnement complet pour héberger et livrer rapidement des POC aux équipes métiers, afin d'itérer vite avant de décider de la création d'une application\n\n**Formation**\n- Référent du « Genius Bar IA » : accompagnement des collaborateurs sur la création d'agents, l'utilisation du RAG et la connexion aux MCP, présentation des nouveaux outils\n- Accompagnement IT : déploiement de harnais pour les développeurs (Claude Code, Codex, OpenCode, etc.), connexion à plusieurs MCP et partage des bonnes pratiques de développement avec l'IA, mise en place de workflow pour les développeur pour automatiser certaines tâches \n\n**Transformation du service IT**\n- Mise en place de nouvelles pratiques de citizen development\n- Définition des besoins et de l'architecture d'un datalake\n- Mise en place d'une gouvernance IA",
                            description_en: "Innovation and AI Engineer: business needs analysis, AI-based proof-of-concept (POC) development, production rollout, training of IT and business teams on AI tools, and change management within the IT department.\n\n**Needs analysis and POCs**\n- Built a semantic similarity search tool for unstructured documents (GLiNER-like approach)\n- Built a harness for a command-line (CLI) AI coding agent\n- Built a prospect profiling application\n- Developed several MCP servers\n\n**Production**\n- Lead dev and production rollout of an application extracting structured data from fund prospectuses (financial PDF documents that can exceed 1,000 pages): full-stack application with an admin panel, a monitoring panel, multi-role management (SSO) and **Kubernetes** deployment\n- SecDev: monitored and fixed vulnerabilities across applications using several tools (Sysdig, Black Duck, etc.)\n- AIOps: monitored multiple agents with Langfuse, tracked costs and versioned agents\n- Lead dev and deployment of an AI platform providing a complete environment to host and quickly deliver POCs to business teams, so they can iterate fast before deciding to build a full application\n\n**Training**\n- 'AI Genius Bar' referent: supported employees on building agents, using RAG and connecting to MCPs, and presented new tools\n- IT support: deployed coding-agent harnesses for developers (Claude Code, Codex, OpenCode, etc.), connected them to several MCPs and shared best practices for AI-assisted development, Set up IT workflows to automate some tasks\n\n**IT department transformation**\n- Introduced new citizen development practices\n- Defined the requirements and architecture of a data lake\n- Set up an AI governance framework",
                            tags: vec!["Python (FastAPI, LangChain)", "TypeScript (Angular)", "CI/CD (Jenkins)", "SecDev", "Kubernetes", "AI Agents", "PostgreSQL", "Kafka"],
                        },
                        ExperienceEntry {
                            logo: Some(LOGO_AIRBUS.to_string()),
                            logo_fallback: "AIRBUS",
                            role_fr: "Ingénieur en Machine Learning",
                            role_en: "Machine Learning Engineer",
                            company: "Airbus",
                            company_url: Some("https://www.airbus.com/en"),
                            period_fr: "09/2023 — 10/2025",
                            period_en: "09/2023 — 10/2025",
                            location: Some("Marseille, France"),
                            description_fr: "Ingénieur en machine learning en alternance au sein du service Health and Usage Monitoring d'Airbus Helicopters. Réalisation de l'état de l'art sur la reconnaissance vocale, la diarisation et les LLM en environnement contraint (hors ligne, mémoire limitée), puis conception d'un agent conversationnel (vocal et textuel) capable de générer des dashboards en temps réel à partir de requêtes en langage naturel.\n\n**Traitement de la parole en temps réel**\n\n- Fine-tuning de modèles ASR sur un vocabulaire technique (Vosk, Kaldi, HMM)\n\n- Déploiement d'un pipeline audio serverless en **Rust** : détection de mot de réveil, filtrage audio et transcription (Whisper)\n\n- Déploiement de micro-services Docker de traitement audio en temps réel, avec support multi-GPU\n\n**Modèles de langage**\n\n- Fine-tuning de LLM on-premise, sans accès internet et avec des ressources mémoire limitées\n\n- Mise en place de MLflow, alternative open source à Weights & Biases, pour le suivi des expériences\n\n- Évaluation de LLM open source selon les contraintes de déploiement\n\n- Développement d'un agent de génération de requêtes SQL complexes basé sur un petit LLM (< 10B paramètres), adapté à l'environnement embarqué",
                            description_en: "Machine learning engineer (apprenticeship) in the Health and Usage Monitoring department at Airbus Helicopters. Surveyed the state of the art in speech recognition, diarization and LLMs for constrained environments (offline, limited memory), then designed a conversational agent (voice and text) able to generate dashboards in real time from natural-language queries.\n\n**Real-time speech processing**\n\n- Fine-tuned ASR models on a technical vocabulary (Vosk, Kaldi, HMM)\n\n- Deployed a serverless audio pipeline in **Rust**: wake-word detection, audio filtering and transcription (Whisper)\n\n- Deployed Docker microservices for real-time audio processing, with multi-GPU support\n\n**Language models**\n\n- Fine-tuned LLMs on-premise, with no internet access and limited memory resources\n\n- Set up MLflow, an open-source alternative to Weights & Biases, for experiment tracking\n\n- Evaluated open-source LLMs against deployment constraints\n\n- Developed an agent generating complex SQL queries, based on a small LLM (< 10B parameters) and tailored to the embedded environment",
                            tags: vec!["Rust", "Distributed Systems", "python (Torch, Accelerate, PEFT)", "PostgreSQL", "Docker", "MLOPS", "Real Time", "RAG", "Finetuning"],
                        },
                    ],
                }

                // Grid: Competences & Formations
                div { class: "cv-sections-grid",
                    // Competences
                    div { style: "display: flex; flex-direction: column; gap: 1rem;",
                        h3 { style: "font-size: 1.125rem; font-weight: 700; color: var(--text-heading); display: flex; align-items: center; gap: 0.5rem;",
                            {tr(l, "Compétences", "Skills")}
                        }
                        div { style: "display: flex; flex-direction: column; gap: 1rem;",
                            TagList {
                                l: l,
                                title_fr: "IA & Machine Learning",
                                title_en: "AI & Machine Learning",
                                tags: vec!["PyTorch", "TensorFlow", "Transformers", "PEFT", "Datasets", "Scikit-Learn", "LangChain", "LLM", "Fine-tuning", "RAG", "Reinforcement Learning"],
                            }
                            TagList {
                                l: l,
                                title_fr: "Langages de programmation",
                                title_en: "Programming Languages",
                                tags: vec!["Python", "Rust", "C++", "SQL", "Bash", "TypeScript"],
                            }
                            TagList {
                                l: l,
                                title_fr: "Data & Bases de données",
                                title_en: "Data & Databases",
                                tags: vec!["Polars", "Pandas", "PostgreSQL", "SQL Server", "MongoDB", "S3", "Dagster"],
                            }
                            TagList {
                                l: l,
                                title_fr: "Outils, DevOps & Systèmes",
                                title_en: "Tools, DevOps & Systems",
                                tags: vec!["Linux", "Docker", "Kubernetes", "CUDA", "Git", "CI/CD (Jenkins, GitHub Actions)", "Vim", "Jira"],
                            }
                            TagList {
                                l: l,
                                title_fr: "SecDev & AIOps / MLOps",
                                title_en: "SecDev & AIOps / MLOps",
                                tags: vec!["Sysdig", "SonarQube", "Black Duck", "Coverity", "Langfuse", "MLflow"],
                            }
                            TagList {
                                l: l,
                                title_fr: "Langues & Distinctions",
                                title_en: "Languages & Awards",
                                tags: vec!["Anglais C1 (TOEIC 980/990)", "Français (Natif)", "1ère place Hackathon IA Airbus (Swarm RL)"],
                            }
                        }
                    }
                    TimelineSection {
                        l: l,
                        title_fr: "Formation & Parcours",
                        title_en: "Education & Background",
                        entries: vec![
                            TimelineEntry {
                                date: Some("2024 — 2025"),
                                title_fr: "Master IAAA (Intelligence Artificielle)",
                                title_en: "Master's in AI & Machine Learning (IAAA)",
                                subtitle_fr: "Aix-Marseille Université, Marseille",
                                subtitle_en: "Aix-Marseille University, Marseille (France)",
                                description_fr: "- **Deep Learning** : réseaux convolutionnels, récurrents, Transformers, MLP, GAN...\n- **Apprentissage automatique** : SVM, forêts aléatoires, régression logistique, boosting, bagging, PCA...\n- **NLP** : modèles de Markov, Viterbi, NER, GNN, LLM...\n- **Apprentissage par renforcement** : Q-learning, Sarsa, MDP, Monte Carlo...",
                                description_en: "- **Deep Learning**: convolutional and recurrent networks, Transformers, MLP, GAN...\n- **Machine Learning**: SVM, random forests, logistic regression, boosting, bagging, PCA...\n- **NLP**: Markov models, Viterbi, NER, GNN, LLM...\n- **Reinforcement Learning**: Q-learning, SARSA, MDP, Monte Carlo...",
                            },
                            TimelineEntry {
                                date: Some("2022 — 2025"),
                                title_fr: "Diplôme d'Ingénieur Centralien",
                                title_en: "Centralien Engineering Degree (MSc level)",
                                subtitle_fr: "Centrale Marseille",
                                subtitle_en: "Centrale Marseille (France)",
                                description_fr: "- Gestion de projet, communication agile, management, leadership, stratégie\n- Économie, comptabilité, gestion, finance\n- **MLOps**, optimisation, programmation objet, gestion de bases de données",
                                description_en: "- Project management, agile communication, management, leadership, strategy\n- Economics, accounting, business administration, management\n- **MLOps**, optimization, object-oriented programming, database management",
                            },
                            TimelineEntry {
                                date: Some("2019 — 2022"),
                                title_fr: "Classe préparatoire CPGE (PCSI / PC*)",
                                title_en: "Preparatory Classes (CPGE) PCSI / PC*",
                                subtitle_fr: "Lycée Descartes, Tours",
                                subtitle_en: "Lycée Descartes, Tours (France)",
                                description_fr: "- Mathématiques, physique, chimie, informatique, sciences de l'ingénieur, anglais\n- Préparation intensive aux concours d'entrée des Grandes Écoles",
                                description_en: "- Mathematics, physics, chemistry, computer science, engineering sciences, English\n- Intensive preparation for competitive entrance exams to French 'Grandes Écoles'",
                            },
                            TimelineEntry {
                                date: Some("2019"),
                                title_fr: "Baccalauréat Scientifique (S)",
                                title_en: "Scientific Baccalauréat (S)",
                                subtitle_fr: "Lycée Marceau, Chartres",
                                subtitle_en: "Lycée Marceau, Chartres (France)",
                                description_fr: "- Mention Très Bien\n- Mention européenne (anglais / physique-chimie)\n- Sport-études Volley-Ball",
                                description_en: "- Highest honors (Mention Très Bien)\n- European section (English / Physics-Chemistry)\n- Student-athlete program in Volleyball",
                            },
                        ],
                    }
                }
            }


        }
    }
}