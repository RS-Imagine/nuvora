use dioxus::prelude::*;

use crate::{Button, Variant};

#[component]
pub fn Dialog(
    id: String,
    title: String,
    children: Element,
    #[props(default)] class: String,
    #[props(default)] urgent: bool,
) -> Element {
    let title_id = format!("{id}-title");
    rsx! {
        dialog { id, class: "nv-dialog nv-glass {class}", aria_labelledby: "{title_id}",
            role: urgent.then_some("alertdialog"),
            div { class: "nv-dialog-content",
                h2 { id: "{title_id}", "{title}" }
                {children}
                form { method: "dialog", Button { variant: Variant::Secondary, kind: "submit", "Close" } }
            }
        }
    }
}

/// Invokes the WebView's native modal behavior from a Dioxus event. The ID is
/// sent as data. The native dialog handles inertness, Escape and restoration.
pub fn open_dialog(id: &str) {
    let script = dioxus::document::eval(include_str!("../assets/dialog.js"));
    let _ = script.send(id);
}

#[component]
pub fn AlertDialog(id: String, title: String, children: Element) -> Element {
    rsx! { Dialog { id, title, urgent: true, {children} } }
}

#[component]
pub fn BottomSheet(id: String, title: String, children: Element) -> Element {
    rsx! { Dialog { id, title, class: "nv-bottom-sheet", {children} } }
}

#[component]
pub fn SideSheet(id: String, title: String, children: Element) -> Element {
    rsx! { Dialog { id, title, class: "nv-side-sheet", {children} } }
}

#[component]
pub fn SnapSheet(id: String, title: String, children: Element) -> Element {
    let expanded = use_signal(|| false);
    rsx! {
        Dialog { id, title, class: if expanded() { "nv-bottom-sheet nv-expanded" } else { "nv-bottom-sheet nv-snapped" },
            SheetHandle { expanded }
            {children}
        }
    }
}

#[component]
fn SheetHandle(mut expanded: Signal<bool>) -> Element {
    let mut start = use_signal(|| None::<f64>);
    let mut dragged = use_signal(|| false);
    rsx! {
        button {
            class: "nv-sheet-handle", r#type: "button", aria_label: "Change sheet height",
            aria_expanded: expanded(),
            onclick: move |_| {
                if !dragged() { expanded.toggle(); }
                dragged.set(false);
            },
            onpointerdown: move |event| {
                dragged.set(false);
                start.set(Some(event.client_coordinates().y));
            },
            onpointerup: move |event| {
                if let Some(previous) = start.take() {
                    let distance = event.client_coordinates().y - previous;
                    if distance.abs() >= 30.0 { dragged.set(true); expanded.set(distance < 0.0); }
                }
            },
            onpointercancel: move |_| start.set(None),
            span {}
        }
    }
}

#[component]
pub fn DropdownMenu(label: String, children: Element) -> Element {
    rsx! {
        details { class: "nv-dropdown",
            summary { class: "nv-button nv-secondary", "{label}" }
            div { class: "nv-menu nv-glass", {children} }
        }
    }
}

#[component]
pub fn ContextMenu(label: String, items: Element, children: Element) -> Element {
    let mut opened = use_signal(|| false);
    rsx! {
        div { class: "nv-context-anchor",
            oncontextmenu: move |event| { event.prevent_default(); opened.set(true); },
            onkeydown: move |event| { if event.key() == Key::Escape { opened.set(false); } },
            {children}
            button { class: "nv-button nv-quiet", r#type: "button", aria_expanded: opened(),
                onclick: move |_| opened.toggle(), "{label}" }
            if opened() { div { class: "nv-menu nv-glass", {items} } }
        }
    }
}

#[component]
pub fn Toast(message: String) -> Element {
    rsx! { div { class: "nv-toast nv-glass", role: "status", "{message}" } }
}

#[component]
pub fn Snackbar(message: String, action: Element) -> Element {
    rsx! { div { class: "nv-toast nv-glass", role: "status", "{message}" {action} } }
}
