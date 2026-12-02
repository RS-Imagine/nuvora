use dioxus::prelude::*;
use nuvora_ui::*;

fn choice_pairs(pairs: &[(&str, &str)]) -> Vec<Choice> {
    pairs
        .iter()
        .map(|(value, label)| Choice::new(*value, *label))
        .collect()
}

#[component]
pub fn Gallery() -> Element {
    let mut mode = use_signal(|| "system".to_owned());
    let mut style = use_signal(|| "soft".to_owned());
    let mut seed = use_signal(|| "#386a55".to_owned());
    let mut solid = use_signal(|| false);
    let mut text = use_signal(String::new);
    let mut toggle = use_signal(|| true);
    let mut size = use_signal(|| 63);
    let mut tab = use_signal(|| "one".to_owned());
    let mut status = use_signal(|| None::<String>);
    let preference = match style().as_str() {
        "vivid" => Style::Vivid,
        "tinted" => Style::Tinted,
        "monochrome" => Style::Monochrome,
        _ => Style::Soft,
    };
    let css = Theme::from_hex(&seed(), preference)
        .unwrap_or_default()
        .css();
    let navigate = vec![
        NavItem {
            label: "Actions".into(),
            href: "#actions".into(),
            glyph: Glyph::Grid,
            current: true,
        },
        NavItem {
            label: "Forms".into(),
            href: "#forms".into(),
            glyph: Glyph::Pen,
            current: false,
        },
        NavItem {
            label: "Overlays".into(),
            href: "#overlays".into(),
            glyph: Glyph::Menu,
            current: false,
        },
    ];
    rsx! {
        style { "{STYLESHEET}{css}{GALLERY_CSS}" }
        div { class: "gallery", "data-theme": mode(), "data-transparency": if solid() { "solid" } else { "auto" },
            AppBar {
                div { Heading { level: 1, "Nuvora UI" } Text { muted: true, "Component gallery" } }
                Avatar { name: "Nuvora UI" }
            }
            Scaffold { class: "gallery-scaffold",
                navigation: rsx! { Sidebar { NavigationRail { items: navigate.clone() } } },
                section { class: "gallery-theme",
                    Select { label: "Appearance", value: mode(), choices: choice_pairs(&[("system","System"),("light","Light"),("dark","Dark")]), onchange: move |value| mode.set(value) }
                    Select { label: "Theme", value: style(), choices: choice_pairs(&[("soft","Soft"),("vivid","Vivid"),("tinted","Tinted"),("monochrome","Monochrome")]), onchange: move |value| style.set(value) }
                    label { class: "nv-field", span { "Seed" } input { r#type: "color", value: seed(), oninput: move |event| seed.set(event.value()) } }
                    Switch { label: "Solid panels", checked: solid(), onchange: move |value| solid.set(value) }
                }
                section { id: "actions",
                    Section { title: "Actions and surfaces",
                        Card { class: "gallery-demo",
                            div { class: "gallery-row",
                                Button { icon: Glyph::Check, onclick: move |_| status.set(Some("Action completed.".into())), "Primary" }
                                Button { variant: Variant::Secondary, size: Size::Large, "Large secondary" }
                                Button { variant: Variant::Quiet, size: Size::Small, "Small quiet" }
                                Button { variant: Variant::Danger, "Destructive" }
                                Button { disabled: true, "Disabled" }
                                Button { loading: true, "Loading" }
                                Tooltip { label: "Adjust preferences", IconButton { label: "Preferences", glyph: Glyph::Sliders, selected: toggle(), onclick: move |_| toggle.toggle() } }
                            }
                            Divider {}
                            div { class: "gallery-row",
                                Badge { "Neutral" } Badge { tone: Tone::Success, "Success" }
                                Badge { tone: Tone::Warning, "Warning" } Badge { tone: Tone::Error, "Error" }
                                Chip { label: "Selected chip", selected: toggle(), onclick: move |_| toggle.toggle() }
                            }
                        }
                        div { class: "gallery-grid",
                            Surface { Text { "Surface" } }
                            GlassSurface { Text { "Glass surface" } }
                        }
                        SettingsGroup { title: "List group",
                            ListRow { title: "Storage", detail: "Available", icon: Glyph::Archive, trailing: rsx! { Icon { glyph: Glyph::ArrowRight } } }
                            ListRow { title: "Reading", detail: "System theme", icon: Glyph::Book }
                        }
                    }
                }
                section { id: "forms",
                    Section { title: "Forms and feedback",
                        div { class: "gallery-grid",
                            Card { class: "gallery-demo",
                                SearchField { label: "Search", value: text(), oninput: move |value| text.set(value) }
                                TextField { label: "Invalid field", value: String::new(), error: "A title is required.", oninput: move |value| text.set(value) }
                                TextArea { label: "Markdown", value: text(), rows: 3, oninput: move |value| text.set(value) }
                                Checkbox { label: "Checkbox", checked: toggle(), onchange: move |value| toggle.set(value) }
                                Radio { name: "gallery", label: "Option one", checked: tab() == "one", onchange: move |_| tab.set("one".into()) }
                                Radio { name: "gallery", label: "Option two", checked: tab() == "two", onchange: move |_| tab.set("two".into()) }
                            }
                            Card { class: "gallery-demo",
                                SegmentedControl { label: "View", name: "gallery-segments", selected: tab(),
                                    choices: choice_pairs(&[("one","First"),("two","Second")]),
                                    onchange: move |value| tab.set(value)
                                }
                                Slider { label: "Value", min: 0, max: 100, value: size(), onchange: move |value| size.set(value) }
                                Progress { label: "Progress", value: Some(size() as u32) }
                                Skeleton {}
                                div { class: "gallery-row", Spinner {} "Loading" }
                            }
                        }
                        EmptyState { title: "No items", detail: "Add an item to see it here.", icon: Glyph::File }
                        ErrorState { title: "Unable to load items", detail: "Try again to refresh the list." }
                    }
                }
                section { id: "overlays",
                    Section { title: "Overlays and navigation",
                        TabBar { items: navigate.clone() }
                        div { class: "gallery-row",
                            Button { onclick: move |_| open_dialog("demo-dialog"), "Dialog" }
                            Button { variant: Variant::Secondary, onclick: move |_| open_dialog("demo-alert"), "Alert dialog" }
                            Button { variant: Variant::Secondary, onclick: move |_| open_dialog("demo-snap"), "Snap sheet" }
                            Button { variant: Variant::Secondary, onclick: move |_| open_dialog("demo-bottom"), "Bottom sheet" }
                            Button { variant: Variant::Secondary, onclick: move |_| open_dialog("demo-side"), "Side sheet" }
                            DropdownMenu { label: "More options",
                                a { href: "#forms", "Forms" }
                                a { href: "#actions", "Actions" }
                            }
                            ContextMenu { label: "Context options", items: rsx! { a { href: "#actions", "Actions" } } }
                        }
                        Dialog { id: "demo-dialog", title: "Keyboard and focus",
                            Text { "Use Tab to move through the dialog and Escape to close it." }
                            TextField { label: "Focusable field", value: text(), oninput: move |value| text.set(value) }
                        }
                        AlertDialog { id: "demo-alert", title: "Review changes", Text { "Your edits are saved as a draft." } }
                        SnapSheet { id: "demo-snap", title: "Change sheet height", Text { "Drag the handle or activate it using the keyboard." } }
                        BottomSheet { id: "demo-bottom", title: "Bottom sheet", Text { "A panel anchored to the bottom." } }
                        SideSheet { id: "demo-side", title: "Side sheet", Text { "A panel anchored to the side." } }
                        if let Some(message) = status() {
                            Snackbar { message, action: rsx! { Button { variant: Variant::Quiet, onclick: move |_| status.set(None), "Dismiss" } } }
                        }
                    }
                }
                NavigationDock { items: navigate }
            }
        }
    }
}

const GALLERY_CSS: &str = include_str!("../assets/gallery.css");
