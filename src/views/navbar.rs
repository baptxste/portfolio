use dioxus::prelude::*;
use crate::components::banner::Banner;
use crate::components::file_tree::FileTree;
use crate::components::popover::PopoverContent;
use crate::components::popover::PopoverTrigger;
use crate::components::popover::PopoverRoot;
use crate::content::VaultIndex;
use crate::i18n::{tr, Language};
use crate::Route;
use crate::Theme;

#[component]
pub fn Navbar() -> Element {
    let index: VaultIndex = use_context();
    let notes: Vec<_> = index.values().cloned().collect();

    let mut lang: Signal<Language> = use_context();
    let l = lang();
    let mut theme: Signal<Theme> = use_context();
    let current_route = use_route::<Route>();

    let is_notes_route = matches!(
        current_route,
        Route::NotesHome {} | Route::NotePage { .. } | Route::TagPage { .. }
    );

    let link_class = |is_active: bool| -> &'static str {
        if is_active {
            "nav-link active"
        } else {
            "nav-link"
        }
    };
    let mut open = use_signal(|| false);
    let mut mobile_open = use_signal(|| false);
    let mut vault_open = use_signal(|| false);
    let mut banner_dismissed = use_signal(|| false);

    // Reset dismissed state when language is French so it shows up again if switched back to English
    use_effect(move || {
        if lang() == Language::Fr {
            banner_dismissed.set(false);
        }
    });

    // Auto-close mobile drawers when route changes
    let route_str = current_route.to_string();
    use_effect(use_reactive!(|(route_str,)| {
        let _ = route_str;
        vault_open.set(false);
        mobile_open.set(false);
    }));
    
    rsx! {
        div {
            class: "app-container {theme().to_class()}",
            "data-theme": theme().to_class(),

            // Global Nav Header
            nav { class: "site-nav",
                div { class: "nav-inner",
                    // Brand / Logo
                    Link {
                        to: Route::Home {},
                        class: "brand-logo",
                        onclick: move |_| mobile_open.set(false),
                        span { class: "brand-avatar",
                            "BC"
                        }
                        span { class: "hidden-mobile",
                            "Baptiste Chachura"
                        }
                    }

                    // Main Nav Links + Theme & Language Settings Popover (Desktop)
                    div { class: "nav-links desktop-nav-links",
                        Link {
                            to: Route::Home {},
                            class: link_class(matches!(current_route, Route::Home {})),
                            {tr(l, "Accueil", "Home")}
                        }
                        Link {
                            to: Route::NotesHome {},
                            class: link_class(is_notes_route),
                            {tr(l, "Notes", "Notes")}
                        }
                        Link {
                            to: Route::CvPage {},
                            class: link_class(matches!(current_route, Route::CvPage {})),
                            {tr(l, "CV & Parcours", "Resume")}
                        }
                        Link {
                            to: Route::ProjectsHome {},
                            class: link_class(matches!(current_route, Route::ProjectsHome {} | Route::ProjectPage { .. })),
                            {tr(l, "Projets", "Projects")}
                        }
                        
                        PopoverRoot { open: open(), on_open_change: move |v| open.set(v),
                            PopoverTrigger { {tr(l,"Réglages", "Settings") }}
                            PopoverContent {
                                div { class: "popover-settings-group",
                                    // Theme Toggle Switcher Button
                                    button {
                                        class: "popover-option-btn",
                                        onclick: move |_| {
                                            theme.write().toggle();
                                            let class = theme().to_class();
                                            let _ = document::eval(&format!(
                                                "localStorage.setItem('portfolio_theme', '{class}'); document.documentElement.className = '{class}';"
                                            ));
                                        },
                                        span { "Thème" }
                                        span { class: "tag-pill", if theme().is_dark() { "Dark" } else { "Light" } }
                                    }

                                    // Language Toggle Switcher Button
                                    button {
                                        class: "popover-option-btn",
                                        onclick: move |_| {
                                            lang.write().toggle();
                                            let code = lang().code();
                                            let _ = document::eval(&format!(
                                                "localStorage.setItem('portfolio_lang', '{}');",
                                                code
                                            ));
                                        },
                                        span { "Langue" }
                                        span { class: "tag-pill", if lang() == Language::Fr { "FR" } else { "EN" } }
                                    }
                                }
                            }
                        }
                    }

                    // Mobile Actions (visible only on mobile)
                    div { class: "mobile-nav-actions",
                        button {
                            class: "mobile-icon-btn",
                            title: if theme().is_dark() { "Mode clair" } else { "Mode sombre" },
                            onclick: move |_| {
                                theme.write().toggle();
                                let class = theme().to_class();
                                let _ = document::eval(&format!(
                                    "localStorage.setItem('portfolio_theme', '{class}'); document.documentElement.className = '{class}';"
                                ));
                            },
                            if theme().is_dark() {
                                svg {
                                    width: "18",
                                    height: "18",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    circle { cx: "12", cy: "12", r: "5" }
                                    line { x1: "12", y1: "1", x2: "12", y2: "3" }
                                    line { x1: "12", y1: "21", x2: "12", y2: "23" }
                                    line { x1: "4.22", y1: "4.22", x2: "5.64", y2: "5.64" }
                                    line { x1: "18.36", y1: "18.36", x2: "19.78", y2: "19.78" }
                                    line { x1: "1", y1: "12", x2: "3", y2: "12" }
                                    line { x1: "21", y1: "12", x2: "23", y2: "12" }
                                    line { x1: "4.22", y1: "19.78", x2: "5.64", y2: "18.36" }
                                    line { x1: "18.36", y1: "5.64", x2: "19.78", y2: "4.22" }
                                }
                            } else {
                                svg {
                                    width: "18",
                                    height: "18",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    path { d: "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" }
                                }
                            }
                        }

                        button {
                            class: if mobile_open() { "mobile-menu-btn open" } else { "mobile-menu-btn" },
                            aria_label: "Menu",
                            onclick: move |_| mobile_open.toggle(),
                            span { class: "hamburger-bar" }
                            span { class: "hamburger-bar" }
                            span { class: "hamburger-bar" }
                        }
                    }
                }

                // Mobile Dropdown Panel
                if mobile_open() {
                    div {
                        class: "mobile-menu-backdrop",
                        onclick: move |_| mobile_open.set(false),
                    }
                    div { class: "mobile-menu-dropdown",
                        nav { class: "mobile-menu-links",
                            Link {
                                to: Route::Home {},
                                class: link_class(matches!(current_route, Route::Home {})),
                                onclick: move |_| mobile_open.set(false),
                                span { {tr(l, "Accueil", "Home")} }
                            }
                            Link {
                                to: Route::NotesHome {},
                                class: link_class(is_notes_route),
                                onclick: move |_| mobile_open.set(false),
                                span { {tr(l, "Notes & Vault", "Notes & Vault")} }
                            }
                            Link {
                                to: Route::CvPage {},
                                class: link_class(matches!(current_route, Route::CvPage {})),
                                onclick: move |_| mobile_open.set(false),
                                span { {tr(l, "CV & Parcours", "Resume")} }
                            }
                            Link {
                                to: Route::ProjectsHome {},
                                class: link_class(matches!(current_route, Route::ProjectsHome {} | Route::ProjectPage { .. })),
                                onclick: move |_| mobile_open.set(false),
                                span { {tr(l, "Projets", "Projects")} }
                            }
                        }

                        div { class: "mobile-menu-divider" }

                        div { class: "mobile-menu-settings",
                            button {
                                class: "mobile-setting-row-btn",
                                onclick: move |_| {
                                    theme.write().toggle();
                                    let class = theme().to_class();
                                    let _ = document::eval(&format!(
                                        "localStorage.setItem('portfolio_theme', '{class}'); document.documentElement.className = '{class}';"
                                    ));
                                },
                                span { class: "setting-label", "Thème" }
                                span { class: "tag-pill", if theme().is_dark() { "Dark" } else { "Light" } }
                            }

                            button {
                                class: "mobile-setting-row-btn",
                                onclick: move |_| {
                                    lang.write().toggle();
                                    let code = lang().code();
                                    let _ = document::eval(&format!(
                                        "localStorage.setItem('portfolio_lang', '{}');",
                                        code
                                    ));
                                },
                                span { class: "setting-label", "Langue" }
                                span { class: "tag-pill", if lang() == Language::Fr { "FR" } else { "EN" } }
                            }
                        }
                    }
                }
            }

            // Main Content Area with Conditional FileTree Sidebar for Notes
            if is_notes_route {
                div { class: "main-wrapper",
                    if lang() == Language::En && !banner_dismissed() {
                        Banner {
                            on_close: move |_| banner_dismissed.set(true),
                            div { class: "app-banner-icon",
                                svg {
                                    width: "20",
                                    height: "20",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    circle { cx: "12", cy: "12", r: "10" }
                                    line { x1: "12", y1: "8", x2: "12", y2: "12" }
                                    line { x1: "12", y1: "16", x2: "12.01", y2: "16" }
                                }
                            }
                            p { class: "app-banner-text",
                                strong { "Notice:" }
                                " The notes in this Obsidian vault are intentionally published in French only."
                            }
                        }
                    }

                    div { class: "notes-layout",
                        // Mobile trigger button to toggle the vault explorer
                        div { class: "mobile-vault-bar",
                            button {
                                class: "mobile-vault-toggle-btn",
                                onclick: move |_| vault_open.toggle(),
                                span { class: "mobile-vault-toggle-left",
                                    span { "📂" }
                                    span { {tr(l, "Explorateur du Vault", "Vault Explorer")} }
                                }
                                span { class: "mobile-vault-chevron", if vault_open() { "▲" } else { "▼" } }
                            }
                        }

                        // Backdrop overlay on mobile that masks note content when open
                        if vault_open() {
                            div {
                                class: "vault-drawer-backdrop",
                                onclick: move |_| vault_open.set(false),
                            }
                        }

                        // FileTree container: drawer on mobile, sticky sidebar on desktop
                        div {
                            class: if vault_open() { "file-tree-container open" } else { "file-tree-container" },
                            FileTree { notes }
                        }

                        main { class: "main-content-card",
                            Outlet::<Route> {}
                        }
                    }
                }
            } else {
                div { class: "main-wrapper",
                    main { class: "main-content-card",
                        Outlet::<Route> {}
                    }
                }
            }

            // Floating "Frap" Signature Circular CTA Button
            Link {
                to: Route::NotesHome {},
                class: "sb-frap-button",
                style: "position: fixed; bottom: 1.5rem; right: 1.5rem; z-index: 50;",
                title: tr(l, "Recherche rapide / Vault", "Quick Vault Search"),
                svg {
                    width: "24",
                    height: "24",
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2.5",
                        d: "M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                    }
                }
            }

            // Starbucks House Green Footer Bookend
            footer { class: "site-footer",
                div { class: "footer-inner",
                    div { class: "footer-top",
                        div { class: "space-y-1",
                            div { style: "display: flex; align-items: center; gap: 0.5rem;",
                                span { style: "width: 0.75rem; height: 0.75rem; border-radius: 50%; background-color: var(--gold);" }
                                span { style: "font-size: 0.75rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--gold);", "Baptiste Chachura — Portfolio" }
                            }
                        }

                        div { class: "footer-nav",
                            Link { to: Route::Home {}, {tr(l, "Accueil", "Home")} }
                            Link { to: Route::NotesHome {}, {tr(l, "Notes & Vault", "Notes & Vault")} }
                            Link { to: Route::CvPage {}, {tr(l, "CV & Expérience", "Resume")} }
                            Link { to: Route::ProjectsHome {}, {tr(l, "Projets", "Projects")} }
                        }
                    }

                    div { class: "footer-bottom",
                        p { "© 2026 Baptiste Chachura. Built in Rust." }
                        div { style: "display: flex; gap: 1rem;",
                            a { href: "https://github.com/baptxste", target: "_blank", "GitHub ↗" }
                            a { href: "mailto:baptiste.chachura@gmail.com", "Contact Email" }
                        }
                    }
                }
            }
        }
    }
}
