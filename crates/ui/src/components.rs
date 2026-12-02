use dioxus::prelude::*;

use crate::{Glyph, Icon};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Primary,
    Secondary,
    Quiet,
    Danger,
}

impl Variant {
    pub fn class(self) -> &'static str {
        match self {
            Self::Primary => "nv-primary",
            Self::Secondary => "nv-secondary",
            Self::Quiet => "nv-quiet",
            Self::Danger => "nv-danger",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    fn class(self) -> &'static str {
        match self {
            Self::Small => "nv-small",
            Self::Medium => "",
            Self::Large => "nv-large",
        }
    }
}

#[component]
pub fn Button(
    #[props(default)] variant: Variant,
    #[props(default)] size: Size,
    #[props(default)] disabled: bool,
    #[props(default)] loading: bool,
    #[props(default = "button".to_owned())] kind: String,
    icon: Option<Glyph>,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let class = format!("nv-button {} {}", variant.class(), size.class());
    rsx! {
        button {
            class, r#type: kind, disabled: disabled || loading, aria_busy: loading,
            onclick: move |event| { if let Some(handler) = onclick { handler.call(event); } },
            if loading { Spinner {} } else if let Some(glyph) = icon { Icon { glyph, size: 17 } }
            {children}
        }
    }
}

#[component]
pub fn IconButton(
    label: String,
    glyph: Glyph,
    onclick: EventHandler<MouseEvent>,
    #[props(default)] disabled: bool,
    #[props(default)] selected: bool,
) -> Element {
    rsx! {
        button {
            class: "nv-button nv-quiet nv-icon-button", r#type: "button",
            aria_label: "{label}", title: "{label}", aria_pressed: selected, disabled, onclick,
            Icon { glyph }
        }
    }
}

#[component]
pub fn Heading(children: Element, #[props(default = 2)] level: u8) -> Element {
    match level {
        1 => rsx! { h1 { class: "nv-heading", {children} } },
        3 => rsx! { h3 { class: "nv-heading", {children} } },
        _ => rsx! { h2 { class: "nv-heading", {children} } },
    }
}

#[component]
pub fn Text(children: Element, #[props(default)] muted: bool) -> Element {
    let class = if muted { "nv-muted" } else { "" };
    rsx! { p { class, {children} } }
}

#[component]
pub fn Card(children: Element, #[props(default)] class: String) -> Element {
    rsx! { div { class: "nv-card {class}", {children} } }
}

#[component]
pub fn Surface(children: Element) -> Element {
    rsx! { div { class: "nv-surface", {children} } }
}

#[component]
pub fn GlassSurface(children: Element, #[props(default)] solid: bool) -> Element {
    rsx! { div { class: "nv-glass", "data-solid": solid.then_some("true"), {children} } }
}

#[component]
pub fn Divider() -> Element {
    rsx! { hr { class: "nv-divider" } }
}

#[component]
pub fn Badge(children: Element, #[props(default)] tone: Tone) -> Element {
    let class = tone.class();
    rsx! { span { class: "nv-badge {class}", {children} } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Success,
    Warning,
    Error,
}

impl Tone {
    fn class(self) -> &'static str {
        match self {
            Self::Neutral => "nv-neutral",
            Self::Success => "nv-success",
            Self::Warning => "nv-warning",
            Self::Error => "nv-error",
        }
    }
}

#[component]
pub fn Chip(label: String, selected: bool, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button { class: "nv-chip", r#type: "button", aria_pressed: selected, onclick, "{label}" }
    }
}

#[component]
pub fn Avatar(name: String, src: Option<String>) -> Element {
    let initials: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect();
    rsx! {
        span { class: "nv-avatar", role: "img", aria_label: "{name}",
            if let Some(source) = src { img { src: source, alt: "" } } else { "{initials}" }
        }
    }
}

#[component]
pub fn TextField(
    label: String,
    value: String,
    oninput: EventHandler<String>,
    #[props(default = "text".to_owned())] kind: String,
    #[props(default)] placeholder: String,
    #[props(default)] disabled: bool,
    #[props(default)] required: bool,
    autocomplete: Option<String>,
    error: Option<String>,
) -> Element {
    rsx! {
        label { class: "nv-field",
            span { "{label}" }
            input {
                r#type: kind, value, placeholder, autocomplete, disabled, required,
                aria_invalid: error.is_some(),
                oninput: move |event| oninput.call(event.value())
            }
            if let Some(ref message) = error { small { class: "nv-error", role: "alert", "{message}" } }
        }
    }
}

#[component]
pub fn TextArea(
    label: String,
    value: String,
    oninput: EventHandler<String>,
    #[props(default = 6)] rows: u32,
    #[props(default)] disabled: bool,
    #[props(default)] code: bool,
    #[props(default)] placeholder: String,
) -> Element {
    rsx! {
        label { class: "nv-field",
            span { "{label}" }
            textarea {
                class: if code { "nv-code-field" } else { "" }, value, rows, placeholder, disabled,
                spellcheck: !code, oninput: move |event| oninput.call(event.value()),
            }
        }
    }
}

#[component]
pub fn SearchField(label: String, value: String, oninput: EventHandler<String>) -> Element {
    rsx! { TextField { label, value, oninput, kind: "search" } }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

impl Choice {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

#[component]
pub fn Select(
    label: String,
    value: String,
    choices: Vec<Choice>,
    onchange: EventHandler<String>,
    #[props(default)] disabled: bool,
) -> Element {
    rsx! {
        label { class: "nv-field",
            span { "{label}" }
            select {
                aria_label: "{label}", value: "{value}", disabled, onchange: move |event| onchange.call(event.value()),
                for choice in choices {
                    option { key: "{choice.value}", value: "{choice.value}", selected: choice.value == value, "{choice.label}" }
                }
            }
        }
    }
}

#[component]
pub fn Checkbox(
    label: String,
    checked: bool,
    onchange: EventHandler<bool>,
    #[props(default)] disabled: bool,
) -> Element {
    rsx! {
        label { class: "nv-check",
            input { r#type: "checkbox", checked, disabled, onchange: move |event| onchange.call(event.checked()) }
            "{label}"
        }
    }
}

#[component]
pub fn Radio(
    label: String,
    name: String,
    checked: bool,
    onchange: EventHandler<()>,
    #[props(default)] disabled: bool,
) -> Element {
    rsx! {
        label { class: "nv-check",
            input { r#type: "radio", name, checked, disabled, onchange: move |_| onchange.call(()) }
            "{label}"
        }
    }
}

#[component]
pub fn Switch(
    label: String,
    checked: bool,
    onchange: EventHandler<bool>,
    #[props(default)] disabled: bool,
) -> Element {
    rsx! {
        label { class: "nv-switch",
            input { r#type: "checkbox", role: "switch", checked, disabled, onchange: move |event| onchange.call(event.checked()) }
            span { class: "nv-switch-track", aria_hidden: "true" }
            "{label}"
        }
    }
}

#[component]
pub fn Slider(
    label: String,
    min: i32,
    max: i32,
    value: i32,
    onchange: EventHandler<i32>,
) -> Element {
    rsx! {
        label { class: "nv-field",
            span { "{label} · {value}" }
            input { r#type: "range", min, max, value,
                oninput: move |event| { if let Ok(value) = event.value().parse() { onchange.call(value); } } }
        }
    }
}

#[component]
pub fn SegmentedControl(
    label: String,
    name: String,
    selected: String,
    choices: Vec<Choice>,
    onchange: EventHandler<String>,
) -> Element {
    rsx! {
        fieldset { class: "nv-field nv-segment-field",
            legend { "{label}" }
            div { class: "nv-segments",
                for choice in choices {
                    label { key: "{choice.value}",
                        input { r#type: "radio", name: "{name}", value: "{choice.value}", checked: choice.value == selected,
                            onchange: move |event| onchange.call(event.value()) }
                        span { "{choice.label}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Progress(label: String, value: Option<u32>, #[props(default = 100)] max: u32) -> Element {
    rsx! {
        label { class: "nv-field",
            span { "{label}" }
            progress { value, max }
        }
    }
}

#[component]
pub fn Skeleton() -> Element {
    rsx! { div { class: "nv-skeleton", aria_hidden: "true" } }
}

#[component]
pub fn Spinner() -> Element {
    rsx! { span { class: "nv-spinner", aria_hidden: "true" } }
}

#[component]
pub fn Tooltip(label: String, children: Element) -> Element {
    rsx! {
        span { class: "nv-tooltip-anchor",
            {children}
            span { class: "nv-tooltip", role: "tooltip", "{label}" }
        }
    }
}
