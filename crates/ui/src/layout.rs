use dioxus::prelude::*;

use crate::{Glyph, Icon};

#[component]
pub fn AppBar(children: Element) -> Element {
    rsx! { header { class: "nv-appbar", {children} } }
}

#[component]
pub fn Scaffold(
    children: Element,
    navigation: Option<Element>,
    #[props(default)] class: String,
) -> Element {
    rsx! {
        div { class: "nv-scaffold {class}",
            {navigation}
            main { id: "main-content", class: "nv-scaffold-main", {children} }
        }
    }
}

#[component]
pub fn Section(title: String, children: Element, actions: Option<Element>) -> Element {
    rsx! {
        section { class: "nv-section",
            header { class: "nv-section-header", h2 { "{title}" } {actions} }
            {children}
        }
    }
}

#[component]
pub fn ListGroup(children: Element) -> Element {
    rsx! { div { class: "nv-list-group", {children} } }
}

#[component]
pub fn ListRow(
    title: String,
    detail: Option<String>,
    icon: Option<Glyph>,
    trailing: Option<Element>,
) -> Element {
    rsx! {
        div { class: "nv-list-row",
            if let Some(glyph) = icon { Icon { glyph } }
            div { class: "nv-row-label",
                strong { "{title}" }
                if let Some(detail) = detail { small { "{detail}" } }
            }
            {trailing}
        }
    }
}

#[component]
pub fn SettingsGroup(title: String, children: Element) -> Element {
    rsx! { Section { title, ListGroup { {children} } } }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavItem {
    pub label: String,
    pub href: String,
    pub glyph: Glyph,
    pub current: bool,
}

#[component]
pub fn NavigationDock(
    items: Vec<NavItem>,
    #[props(default = "Quick navigation".to_owned())] label: String,
) -> Element {
    rsx! {
        nav { class: "nv-dock nv-glass", aria_label: label,
            for item in items {
                a { key: "{item.href}", href: "{item.href}", aria_current: item.current.then_some("page"),
                    Icon { glyph: item.glyph }
                    span { "{item.label}" }
                }
            }
        }
    }
}

#[component]
pub fn NavigationRail(items: Vec<NavItem>) -> Element {
    rsx! {
        nav { class: "nv-navigation-rail", aria_label: "Primary navigation",
            for item in items {
                a { key: "{item.href}", href: "{item.href}", aria_current: item.current.then_some("page"),
                    Icon { glyph: item.glyph }
                    span { "{item.label}" }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar(children: Element) -> Element {
    rsx! { aside { class: "nv-sidebar", {children} } }
}

#[component]
pub fn TabBar(items: Vec<NavItem>) -> Element {
    rsx! {
        nav { class: "nv-tabs", aria_label: "Sections",
            for item in items {
                a { key: "{item.href}", href: "{item.href}", aria_current: item.current.then_some("page"), "{item.label}" }
            }
        }
    }
}

#[component]
pub fn EmptyState(
    title: String,
    detail: String,
    icon: Option<Glyph>,
    actions: Option<Element>,
) -> Element {
    rsx! {
        div { class: "nv-empty",
            if let Some(glyph) = icon { Icon { glyph, size: 28 } }
            h2 { "{title}" }
            p { "{detail}" }
            {actions}
        }
    }
}

#[component]
pub fn ErrorState(title: String, detail: String, actions: Option<Element>) -> Element {
    rsx! {
        div { class: "nv-empty nv-error-state", role: "alert", h2 { "{title}" } p { "{detail}" } {actions} }
    }
}
