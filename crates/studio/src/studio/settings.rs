use dioxus::prelude::*;
use dioxus::router::Link;
use nuvora_client::{AccountChange, MAX_BACKUP_BYTES};
use nuvora_core::{DraftChange, PaletteStyle, PublishAction, ThemeMode};
use nuvora_ui::{Button, Choice, Glyph, Select, Switch, TextArea, TextField, Variant};

use super::{Gate, Route, Studio, api, platform};

#[component]
pub fn SettingsPage() -> Element {
    rsx! {
        div { class: "studio-heading",
            div { h1 { "Settings" } p { "Manage site details, appearance, and backups." } }
            Link { to: Route::AccountPage {}, class: "nv-button nv-secondary", "Account" }
        }
        div { class: "studio-settings",
            SiteSettings {}
            div { class: "studio-card", Appearance {} BackupSettings {} }
        }
    }
}

#[component]
fn SiteSettings() -> Element {
    let studio = use_context::<Studio>();
    let mut site = use_signal(|| studio.drafts.peek().value.site.clone());
    let mut busy = use_signal(|| false);
    let value = site();
    let changed = value != studio.drafts.read().value.site;
    let pending = studio.operation.read().is_some() || studio.publication.read().pending.is_some();
    let palette = match value.palette {
        PaletteStyle::Vivid => "vivid",
        PaletteStyle::Tinted => "tinted",
        PaletteStyle::Soft => "soft",
        PaletteStyle::Monochrome => "monochrome",
    };
    rsx! {
        section { class: "nv-card studio-card",
            h2 { "Site and theme" }
            form { class: "studio-fields",
                onsubmit: move |event| async move {
                    event.prevent_default();
                    if busy() { return; }
                    busy.set(true);
                    match studio.edit(&DraftChange::SaveSite { site: site() }).await {
                        Ok(()) => studio.inform("Site settings saved as a draft."),
                        Err(error) => studio.error(error.to_string()),
                    }
                    busy.set(false);
                },
                TextField { label: "Site name", required: true, value: value.title, oninput: move |text: String| site.write().title = text }
                TextField { label: "Tagline", value: value.tagline, oninput: move |text: String| site.write().tagline = text }
                TextField { label: "Default author", value: value.author, oninput: move |text: String| site.write().author = text }
                TextField { label: "Canonical origin", required: true, kind: "url", value: value.origin, oninput: move |text: String| site.write().origin = text }
                TextField { label: "Language", required: true, value: value.language, oninput: move |text: String| site.write().language = text }
                TextArea { label: "About Markdown", value: value.about, rows: 5, oninput: move |text: String| site.write().about = text }
                label { class: "nv-field",
                    span { "Theme seed · {value.seed}" }
                    input { r#type: "color", value: "{value.seed}", oninput: move |event| site.write().seed = event.value() }
                }
                div { class: "studio-presets",
                    for (label, seed) in nuvora_ui::PRESETS {
                        Button { key: "{label}", variant: Variant::Quiet, size: nuvora_ui::Size::Small,
                            onclick: move |_| site.write().seed = seed.into(), "{label}" }
                    }
                }
                Select { label: "Palette", value: palette,
                    choices: options(&[("soft", "Soft"), ("vivid", "Vivid"), ("tinted", "Tinted"), ("monochrome", "Monochrome")]),
                    onchange: move |style: String| site.write().palette = match style.as_str() {
                        "vivid" => PaletteStyle::Vivid, "tinted" => PaletteStyle::Tinted,
                        "monochrome" => PaletteStyle::Monochrome, _ => PaletteStyle::Soft,
                    }
                }
                Select { label: "Reader appearance", value: nuvora_render::select_mode(value.mode),
                    choices: mode_options(),
                    onchange: move |mode: String| site.write().mode = match mode.as_str() {
                        "light" => ThemeMode::Light, "dark" => ThemeMode::Dark, _ => ThemeMode::System,
                    }
                }
                div { class: "studio-actions",
                    Button { variant: Variant::Secondary, kind: "submit", disabled: !changed, loading: busy(), "Save settings" }
                    Button { icon: Glyph::Upload, disabled: changed || pending || busy(),
                        onclick: move |_| studio.start_publication(Some(PublishAction::Site)), "Publish site settings"
                    }
                }
            }
        }
    }
}

#[component]
fn Appearance() -> Element {
    let mut mode = use_signal(|| platform::preference("mode").unwrap_or_else(|| "system".into()));
    let mut solid = use_signal(|| platform::preference("transparency").as_deref() == Some("solid"));
    rsx! {
        section { class: "nv-card studio-card",
            h2 { "Studio appearance" }
            Select { label: "Appearance", value: mode(), choices: mode_options(),
                onchange: move |value: String| { platform::set_preference("mode", &value); mode.set(value); }
            }
            Switch { label: "Solid panels", checked: solid(),
                onchange: move |value| { solid.set(value); platform::set_preference("transparency", if value { "solid" } else { "auto" }); }
            }
        }
    }
}

#[component]
fn BackupSettings() -> Element {
    let mut studio = use_context::<Studio>();
    let mut busy = use_signal(|| false);
    let mut file = use_signal(|| None::<dioxus::html::FileData>);
    rsx! {
        section { class: "nv-card studio-card",
            h2 { "Backup and restore" }
            p { class: "nv-muted", "Back up drafts, site settings, and images. Restored entries are saved as drafts." }
            Button { variant: Variant::Secondary, loading: busy(),
                onclick: move |_| async move {
                    if busy() { return; }
                    busy.set(true);
                    match api().backup().await {
                        Ok(bytes) => match platform::download(&bytes) {
                            Ok(()) => studio.inform("Backup downloaded."),
                            Err(error) => studio.error(error),
                        },
                        Err(error) => studio.error(error.to_string()),
                    }
                    busy.set(false);
                }, "Download backup"
            }
            label { class: "nv-field",
                span { "Backup file" }
                input { r#type: "file", accept: ".json,application/json", disabled: busy(),
                    onchange: move |event| file.set(event.files().into_iter().next()) }
            }
            Button { variant: Variant::Secondary, disabled: file.read().is_none() || busy(),
                onclick: move |_| async move {
                    if busy() { return; }
                    let Some(selected) = file.peek().clone() else { return; };
                    if selected.size() > MAX_BACKUP_BYTES as u64 {
                        studio.error("The backup is too large.");
                        return;
                    }
                    busy.set(true);
                    let etag = studio.drafts.peek().etag.clone();
                    match selected.read_bytes().await {
                        Ok(bytes) => match api().restore(&studio.session(), &etag, bytes.to_vec()).await {
                            Ok(drafts) => { studio.drafts.set(drafts); studio.inform("Backup restored to drafts."); file.set(None); }
                            Err(error) => studio.error(error.to_string()),
                        },
                        Err(_) => studio.error("Could not read the backup file."),
                    }
                    busy.set(false);
                }, "Restore drafts"
            }
        }
    }
}

#[component]
pub fn AccountPage() -> Element {
    let mut studio = use_context::<Studio>();
    let mut email = use_signal(|| studio.session().email);
    let mut current = use_signal(String::new);
    let mut new = use_signal(String::new);
    let mut busy = use_signal(|| false);
    rsx! {
        div { class: "studio-heading", div { h1 { "Account" } p { "Update your email or password." } } }
        section { class: "nv-card studio-card studio-account-card",
            form { class: "studio-fields",
                onsubmit: move |event| async move {
                    event.prevent_default();
                    if busy() || studio.operation.read().is_some() { return; }
                    busy.set(true);
                    let input = AccountChange { email: email(), current_password: current(), new_password: new() };
                    match api().update_account(&studio.session(), &input).await {
                        Ok(session) => {
                            current.set(String::new());
                            new.set(String::new());
                            studio.gate.set(Gate::SignedIn(session));
                            studio.inform("Account updated.");
                        }
                        Err(error) => studio.error(error.to_string()),
                    }
                    busy.set(false);
                },
                TextField { label: "Email", kind: "email", required: true, value: email(), autocomplete: "username", oninput: move |value| email.set(value) }
                TextField { label: "Current password", kind: "password", required: true, value: current(), autocomplete: "current-password", oninput: move |value| current.set(value) }
                TextField { label: "New password", kind: "password", value: new(), autocomplete: "new-password", oninput: move |value| new.set(value) }
                Button { kind: "submit", loading: busy(), disabled: studio.operation.read().is_some(), "Save account" }
            }
            Button { variant: Variant::Quiet, disabled: studio.operation.read().is_some(),
                onclick: move |_| async move { studio.sign_out().await; }, "Sign out"
            }
        }
    }
}

fn options(values: &[(&str, &str)]) -> Vec<Choice> {
    values
        .iter()
        .map(|(value, label)| Choice::new(*value, *label))
        .collect()
}

fn mode_options() -> Vec<Choice> {
    options(&[
        ("system", "Follow system"),
        ("light", "Light"),
        ("dark", "Dark"),
    ])
}
