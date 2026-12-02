use dioxus::prelude::*;
use dioxus::router::{Link, use_navigator};
use gloo_timers::future::TimeoutFuture;
use nuvora_core::{DraftChange, Post, PublishAction, slug_from_title};
use nuvora_ui::{
    Badge, Button, Choice, ErrorState, Glyph, Icon, Select, TextArea, TextField, Tone, Variant,
};

use super::{Route, Studio, platform};

#[component]
pub fn NewArticle() -> Element {
    rsx! { Editor { initial: Post { date: platform::today(), ..Post::default() }, original: None } }
}

#[component]
pub fn EditArticle(slug: String) -> Element {
    let studio = use_context::<Studio>();
    match studio.drafts.read().value.posts.get(&slug).cloned() {
        Some(post) => rsx! { Editor { key: "{slug}", initial: post, original: slug } },
        None => rsx! {
            ErrorState { title: "Article unavailable", detail: "This article may have moved or been deleted.",
                actions: rsx! { Link { to: Route::Articles {}, "Back to articles" } }
            }
        },
    }
}

#[component]
fn Editor(initial: Post, original: Option<String>) -> Element {
    let studio = use_context::<Studio>();
    let navigator = use_navigator();
    let is_new = original.is_none();
    let mut authors = use_signal(|| initial.authors.join(", "));
    let mut tags = use_signal(|| initial.tags.join(", "));
    let mut editor = use_signal(|| initial.clone());
    let mut persisted = use_signal(|| initial);
    let mut saving = use_signal(|| false);
    let mut problem = use_signal(|| None::<String>);
    let mut show_preview = use_signal(|| true);
    let mut touched_slug = use_signal(|| false);
    let mut image_picker = use_signal(String::new);
    let old = original.clone();
    use_future(move || {
        let old = old.clone();
        async move {
            let Some(old) = old else {
                return;
            };
            loop {
                TimeoutFuture::new(1800).await;
                if saving() || problem.peek().is_some() {
                    continue;
                }
                let candidate = editor.peek().clone();
                if candidate.slug != old
                    || candidate == *persisted.peek()
                    || candidate.validate().is_err()
                {
                    continue;
                }
                let change = DraftChange::SavePost {
                    original: Some(old.clone()),
                    post: candidate.clone(),
                };
                saving.set(true);
                match studio.edit(&change).await {
                    Ok(()) => persisted.set(candidate),
                    Err(error) => problem.set(Some(error.to_string())),
                }
                saving.set(false);
            }
        }
    });

    let delayed = use_resource(move || {
        let value = editor();
        async move {
            TimeoutFuture::new(135).await;
            value
        }
    });
    let value = editor();
    let incoming_slug = value.slug.clone();
    let site = studio.drafts.read().value.site.clone();
    let choices = image_choices(studio);
    let previous = studio.publication.read().current.clone();
    let active = previous.as_ref().and_then(|live| {
        std::iter::once(&value.slug)
            .chain(&value.aliases)
            .find(|slug| live.articles.contains(*slug))
            .cloned()
    });
    let clean = !is_new && value == *persisted.read();
    let pending = studio.publication.read().pending.is_some() || studio.operation.read().is_some();
    let withdrawn = active.clone();
    let route_slug = original.clone();
    rsx! {
        div { class: "studio-heading studio-editor-heading",
            div {
                Link { to: Route::Articles {}, class: "studio-back", Icon { glyph: Glyph::ArrowLeft, size: 16 } "Articles" }
                h1 { if is_new { "New article" } else { "Edit article" } }
            }
            div { class: "studio-actions",
                Badge { tone: if active.is_some() { Tone::Success } else { Tone::Neutral },
                    if active.is_some() { "Published" } else { "Draft" } }
                Button { variant: Variant::Secondary, kind: "submit", loading: saving(), disabled: clean,
                    onclick: move |_| {
                        if saving() { return; }
                        let candidate = editor.peek().clone();
                        let route_slug = route_slug.clone();
                        if let Err(error) = candidate.validate() { problem.set(Some(error.to_string())); return; }
                        saving.set(true);
                        problem.set(None);
                        spawn(async move {
                            let change = DraftChange::SavePost { original: route_slug.clone(), post: candidate.clone() };
                            match studio.edit(&change).await {
                                Ok(()) => {
                                    persisted.set(candidate.clone());
                                    studio.inform("Draft saved.");
                                    if route_slug.as_deref() != Some(candidate.slug.as_str()) {
                                        navigator.replace(Route::EditArticle { slug: candidate.slug });
                                    }
                                }
                                Err(error) => problem.set(Some(error.to_string())),
                            }
                            saving.set(false);
                        });
                    },
                    "Save draft"
                }
                Button { icon: Glyph::Upload, disabled: !clean || saving() || pending,
                    onclick: move |_| studio.start_publication(Some(PublishAction::Article { slug: incoming_slug.clone() })),
                    "Publish article"
                }
            }
        }
        if let Some(message) = problem() {
            p { class: "studio-notice nv-error", role: "alert", "{message}" }
        }
        div { class: "studio-editor",
            section { class: "nv-card studio-card editor-form",
                TextField { label: "Title", required: true, value: value.title.clone(), placeholder: "An article title",
                    oninput: move |title: String| {
                        let mut article = editor.write();
                        if is_new && !touched_slug() { article.slug = slug_from_title(&title); }
                        article.title = title;
                    }
                }
                TextField { label: "Summary", value: value.summary.clone(), placeholder: "An optional introduction",
                    oninput: move |text: String| editor.write().summary = text }
                TextArea { label: "Markdown", code: true, rows: 16, value: value.markdown.clone(), placeholder: "Start writing…",
                    oninput: move |text: String| editor.write().markdown = text }
                span { class: "studio-editor-status", role: "status",
                    if saving() { "Saving draft…" } else if clean { "All changes saved" } else { "Unsaved changes" }
                }
                if choices.len() > 1 {
                    div { class: "studio-image-insert",
                        Select { label: "Image from library", value: image_picker(), choices: choices.clone(), onchange: move |id| image_picker.set(id) }
                        Button { variant: Variant::Secondary, disabled: image_picker().is_empty(),
                            onclick: move |_| {
                                let id = image_picker();
                                let label = studio.drafts.peek().value.images.get(&id)
                                    .map(|image| image.name.replace(['[', ']', '\\'], " ")).unwrap_or_default();
                                editor.write().markdown.push_str(&format!("\n\n![{label}](/media/{id})\n"));
                            },
                            "Insert image"
                        }
                    }
                }
                details { class: "studio-details",
                    summary { "Article details" }
                    div { class: "studio-fields",
                        TextField { label: "Address", required: true, value: value.slug.clone(),
                            oninput: move |text: String| { touched_slug.set(true); editor.write().slug = text; } }
                        TextField { label: "Date", kind: "date", required: true, value: value.date.clone(),
                            oninput: move |text: String| editor.write().date = text }
                        TextField { label: "Authors", value: authors(), placeholder: "{site.author}",
                            oninput: move |text: String| { editor.write().authors = labels(&text); authors.set(text); } }
                        TextField { label: "Tags", value: tags(), placeholder: "Separate with commas",
                            oninput: move |text: String| { editor.write().tags = labels(&text); tags.set(text); } }
                        TextField { label: "Category", value: value.category.clone(),
                            oninput: move |text: String| editor.write().category = text }
                        Select { label: "Cover image", value: value.cover.clone().unwrap_or_default(), choices,
                            onchange: move |id: String| editor.write().cover = (!id.is_empty()).then_some(id) }
                    }
                }
                if let Some(slug) = withdrawn {
                    Button { variant: Variant::Danger, disabled: pending,
                        onclick: move |_| studio.start_publication(Some(PublishAction::WithdrawArticle { slug: slug.clone() })),
                        "Withdraw article"
                    }
                }
            }
            section { class: "nv-card studio-card studio-preview",
                header {
                    h2 { "Preview" }
                    Button { variant: Variant::Quiet, size: nuvora_ui::Size::Small, onclick: move |_| show_preview.toggle(),
                        if show_preview() { "Hide" } else { "Show" }
                    }
                }
                if show_preview() {
                    if let Some(snapshot) = delayed.read().as_ref() {
                        if snapshot.title.is_empty() && snapshot.markdown.is_empty() {
                            p { class: "nv-muted", "Your preview will appear as you write." }
                        } else {
                            {
                                let library = studio.drafts.read();
                                let cover = snapshot.cover.as_ref().and_then(|id| library.value.images.get(id));
                                rsx! { div { class: "studio-preview-content", {nuvora_render::preview(snapshot, &site, cover)} } }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn labels(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

fn image_choices(studio: Studio) -> Vec<Choice> {
    std::iter::once(Choice::new("", "None"))
        .chain(
            studio
                .drafts
                .read()
                .value
                .images
                .values()
                .map(|image| Choice::new(&image.id, &image.name)),
        )
        .collect()
}
