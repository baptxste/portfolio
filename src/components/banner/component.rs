use dioxus::prelude::*;

#[component]
pub fn Banner(
    #[props(default)] class: String,
    on_close: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: if class.is_empty() { "app-banner".to_string() } else { format!("app-banner {class}") },
            role: "alert",
            div { class: "app-banner-content",
                {children}
            }
            button {
                r#type: "button",
                class: "app-banner-close",
                aria_label: "Fermer la bannière",
                onclick: move |evt| on_close.call(evt),
                svg {
                    width: "16",
                    height: "16",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2.5",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    line { x1: "18", y1: "6", x2: "6", y2: "18" }
                    line { x1: "6", y1: "6", x2: "18", y2: "18" }
                }
            }
        }
    }
}
