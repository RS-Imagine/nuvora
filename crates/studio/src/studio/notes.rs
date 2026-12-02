use dioxus::prelude::*;
use nuvora_core::{DraftChange, Note, PublishAction};
use nuvora_ui::{Badge, Button, EmptyState, Glyph, ListGroup, TextArea, TextField, Tone, Variant};

use super::{Studio, platform};

#[component]
pub fn NotesPage() -> Element {
    let studio = use_context::<Studio>();
    let mut selected = use_signal(|| None::<String>);
    let mut editing = use_signal(|| false);
    let library = studio.drafts.read();
    let publication = studio.publication.read();
    let mut rows: Vec<_> = library.value.notes.values().collect();
    rows.sort_unstable_by(|first, second| second.date.cmp(&first.date));
    let chosen = selected
        .read()
        .as_ref()
        .and_then(|id| library.value.notes.get(id))
        .cloned();
    rsx! {
        div { class: "studio-heading",
            div { h1 { "Field notes" } p { "Short entries for the public journal." } }
            Button { icon: Glyph::Plus, onclick: move |_| { selected.set(None); editing.set(true); }, "New field note" }
        }
        div { class: "studio-notes",
            section { class: "studio-card",
                if rows.is_empty() {
                    EmptyState { title: "No field notes yet", detail: "Write a short entry to begin.", icon: Glyph::Note }
                } else {
                    ListGroup {
                        for note in rows {
                            {
                                let id = note.slug.clone();
                                let is_live = publication.current.as_ref().is_some_and(|live| live.notes.contains(&id));
                                let title = note.markdown.lines().find(|line| !line.trim().is_empty()).unwrap_or(&id).chars().take(55).collect::<String>();
                                rsx! {
                                    button { key: "{id}", class: "nv-list-row studio-note-link",
                                        r#type: "button", aria_pressed: selected.read().as_deref() == Some(id.as_str()),
                                        onclick: move |_| { selected.set(Some(id.clone())); editing.set(true); },
                                        div { class: "nv-row-label", strong { "{title}" } small { "{note.date}" } }
                                        Badge { tone: if is_live { Tone::Success } else { Tone::Neutral }, if is_live { "Published" } else { "Draft" } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if editing() {
                if let Some(note) = chosen {
                    NoteEditor { key: "{note.slug}", initial: note, existing: true, selected, editing }
                } else {
                    NoteEditor { initial: Note { date: platform::now_minute(), ..Note::default() }, existing: false, selected, editing }
                }
            }
        }
    }
}

#[component]
fn NoteEditor(
    initial: Note,
    existing: bool,
    mut selected: Signal<Option<String>>,
    mut editing: Signal<bool>,
) -> Element {
    let studio = use_context::<Studio>();
    let mut value = use_signal(|| initial.clone());
    let mut saved = use_signal(|| initial);
    let mut busy = use_signal(|| false);
    let mut problem = use_signal(|| None::<String>);
    let mut deleting = use_signal(|| false);
    let note = value();
    let id = note.slug.clone();
    let withdraw = id.clone();
    let discard = id.clone();
    let clean = existing && note == *saved.read();
    let live = studio
        .publication
        .read()
        .current
        .as_ref()
        .is_some_and(|entry| entry.notes.contains(&id));
    let pending = studio.operation.read().is_some() || studio.publication.read().pending.is_some();
    rsx! {
        section { class: "nv-card studio-card",
            h2 { if existing { "Edit field note" } else { "New field note" } }
            form { class: "studio-fields",
                onsubmit: move |event| async move {
                    event.prevent_default();
                    if busy() { return; }
                    let candidate = value();
                    if candidate.markdown.trim().is_empty() {
                        problem.set(Some("Write a note before saving.".into()));
                        return;
                    }
                    busy.set(true);
                    problem.set(None);
                    match studio.edit(&DraftChange::SaveNote { note: candidate.clone(), existing }).await {
                        Ok(()) => {
                            saved.set(candidate.clone());
                            selected.set(Some(candidate.slug));
                            studio.inform("Field note saved.");
                        }
                        Err(error) => problem.set(Some(error.to_string())),
                    }
                    busy.set(false);
                },
                TextField { label: "Address", required: true, disabled: existing, value: note.slug,
                    oninput: move |text: String| value.write().slug = text }
                TextField { label: "Date and time (UTC)", required: true, value: note.date,
                    oninput: move |text: String| value.write().date = text }
                TextField { label: "Author", value: note.author, oninput: move |text: String| value.write().author = text }
                TextArea { label: "Note Markdown", value: note.markdown, rows: 7,
                    oninput: move |text: String| value.write().markdown = text }
                if let Some(problem) = problem() { p { role: "alert", class: "nv-error", "{problem}" } }
                div { class: "studio-actions",
                    Button { kind: "submit", variant: Variant::Secondary, loading: busy(), disabled: clean, "Save note" }
                    Button { disabled: !clean || pending || busy(), onclick: move |_| studio.start_publication(Some(PublishAction::Note { slug: id.clone() })), "Publish note" }
                }
            }
            if live {
                Button { variant: Variant::Danger, disabled: pending,
                    onclick: move |_| studio.start_publication(Some(PublishAction::WithdrawNote { slug: withdraw.clone() })), "Withdraw note" }
            } else if existing {
                if deleting() {
                    div { class: "studio-actions",
                        Button { variant: Variant::Danger, loading: busy(), onclick: move |_| {
                            if busy() { return; }
                            let slug = discard.clone();
                            busy.set(true);
                            spawn(async move {
                                match studio.edit(&DraftChange::DeleteNote { slug }).await {
                                    Ok(()) => {
                                        selected.set(None); editing.set(false); studio.inform("Field note deleted.");
                                    }
                                    Err(error) => studio.error(error.to_string()),
                                }
                                busy.set(false);
                            });
                        }, "Confirm deletion" }
                        Button { variant: Variant::Quiet, onclick: move |_| deleting.set(false), "Cancel" }
                    }
                } else {
                    Button { variant: Variant::Quiet, onclick: move |_| deleting.set(true), "Delete note" }
                }
            }
        }
    }
}
