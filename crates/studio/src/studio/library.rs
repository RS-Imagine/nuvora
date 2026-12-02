use dioxus::prelude::*;
use dioxus::router::Link;
use nuvora_core::{DraftChange, MAX_IMAGE_BYTES};
use nuvora_ui::{
    Badge, Button, Card, EmptyState, Glyph, Icon, ListGroup, SearchField, Tone, Variant,
};

use super::{Route, Studio, api};

#[component]
pub fn Overview() -> Element {
    let studio = use_context::<Studio>();
    let library = studio.drafts.read();
    let live = studio.publication.read();
    let article_count = library.value.posts.len();
    let published = live
        .current
        .as_ref()
        .map_or(0, |current| current.articles.len());
    let notes = library.value.notes.len();
    let images = library.value.images.len();
    let mut recent: Vec<_> = library.value.posts.values().collect();
    recent.sort_unstable_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));
    rsx! {
        div { class: "studio-heading",
            div { h1 { "Overview" } p { "Your writing, field notes, and live site." } }
            Link { to: Route::NewArticle {}, class: "nv-button nv-primary",
                Icon { glyph: Glyph::Plus, size: 18 } "New article"
            }
        }
        div { class: "studio-stats",
            Stat { label: "Articles", count: article_count, glyph: Glyph::File }
            Stat { label: "Published", count: published, glyph: Glyph::Check }
            Stat { label: "Field notes", count: notes, glyph: Glyph::Note }
            Stat { label: "Images", count: images, glyph: Glyph::Image }
        }
        div { class: "studio-overview",
            section { class: "studio-card",
                div { class: "studio-section-heading", h2 { "Recent writing" }
                    Link { to: Route::Articles {}, "All articles" }
                }
                if recent.is_empty() {
                    EmptyState {
                        title: "Start with a first article",
                        detail: "Save a draft and preview it before sharing it.",
                        icon: Glyph::Pen,
                        actions: rsx! { Link { to: Route::NewArticle {}, class: "nv-button nv-secondary", "Start writing" } }
                    }
                } else {
                    ListGroup {
                        for post in recent.into_iter().take(5) {
                            Link {
                                to: Route::EditArticle { slug: post.slug.clone() },
                                class: "nv-list-row studio-entry",
                                Icon { glyph: Glyph::File }
                                strong { "{post.title}" }
                                time { datetime: "{post.date}", "{post.date}" }
                            }
                        }
                    }
                }
            }
            Card { class: "studio-card studio-edition",
                Icon { glyph: Glyph::Book, size: 25 }
                h2 { "Live site" }
                if live.current.is_some() {
                    p { "Your latest edition is online." }
                    a { href: "/", class: "nv-button nv-secondary", "Open site" Icon { glyph: Glyph::ArrowUpRight, size: 17 } }
                } else {
                    p { "The first publication will make your site available." }
                    Link { to: Route::PublicationPage {}, class: "nv-button nv-secondary", "Publishing" }
                }
            }
        }
    }
}

#[component]
fn Stat(label: String, count: usize, glyph: Glyph) -> Element {
    rsx! {
        Card { class: "studio-stat",
            span { class: "studio-stat-icon", Icon { glyph } }
            strong { "{count}" }
            span { "{label}" }
        }
    }
}

#[component]
pub fn Articles() -> Element {
    let studio = use_context::<Studio>();
    let mut query = use_signal(String::new);
    let mut deleting = use_signal(|| None::<String>);
    let value = query().to_lowercase();
    let drafts = studio.drafts.read();
    let publication = studio.publication.read();
    let mut articles: Vec<_> = drafts
        .value
        .posts
        .values()
        .filter(|post| {
            post.title.to_lowercase().contains(&value) || post.slug.to_lowercase().contains(&value)
        })
        .collect();
    articles.sort_unstable_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));
    rsx! {
        div { class: "studio-heading",
            div { h1 { "Articles" } p { "Draft and published writing." } }
            Link { to: Route::NewArticle {}, class: "nv-button nv-primary", Icon { glyph: Glyph::Plus, size: 18 } "New article" }
        }
        div { class: "studio-filter",
            SearchField { label: "Filter articles", value: query(), oninput: move |value| query.set(value) }
        }
        if articles.is_empty() {
            EmptyState { title: "No articles found", detail: "Write a new article or change your filter.", icon: Glyph::File }
        } else {
            ListGroup {
                for post in articles {
                    {
                        let slug = post.slug.clone();
                        let discard = slug.clone();
                        let live = publication.current.as_ref().is_some_and(|live| {
                            live.articles.contains(&post.slug) || post.aliases.iter().any(|old| live.articles.contains(old))
                        });
                        rsx! {
                            div { key: "{post.slug}", class: "nv-list-row studio-entry",
                                Icon { glyph: Glyph::File }
                                Link { to: Route::EditArticle { slug: slug.clone() }, "{post.title}" }
                                time { datetime: "{post.date}", "{post.date}" }
                                Badge { tone: if live { Tone::Success } else { Tone::Neutral },
                                    if live { "Published" } else { "Draft" }
                                }
                                if !live {
                                    if deleting().as_deref() == Some(slug.as_str()) {
                                        Button { size: nuvora_ui::Size::Small, variant: Variant::Danger,
                                            onclick: move |_| {
                                                let slug = discard.clone();
                                                spawn(async move {
                                                    match studio.edit(&DraftChange::DeletePost { slug }).await {
                                                        Ok(()) => { deleting.set(None); studio.inform("Draft deleted."); }
                                                        Err(error) => studio.error(error.to_string()),
                                                    }
                                                });
                                            }, "Confirm deletion" }
                                        Button { size: nuvora_ui::Size::Small, variant: Variant::Quiet,
                                            onclick: move |_| deleting.set(None), "Cancel" }
                                    } else {
                                        Button { size: nuvora_ui::Size::Small, variant: Variant::Quiet,
                                            onclick: move |_| deleting.set(Some(discard.clone())), "Delete" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn MediaPage() -> Element {
    let mut studio = use_context::<Studio>();
    let mut busy = use_signal(|| false);
    let mut removing = use_signal(|| None::<String>);
    let library = studio.drafts.read();
    rsx! {
        div { class: "studio-heading",
            div { h1 { "Images" } p { "Manage the images used in your writing." } }
        }
        div { class: "nv-card studio-card studio-upload",
            label { class: "nv-field",
                span { "Upload an image" }
                input {
                    r#type: "file", accept: "image/png,image/jpeg,image/gif,image/webp", disabled: busy(),
                    onchange: move |event| async move {
                        if busy() { return; }
                        let Some(file) = event.files().into_iter().next() else { return; };
                        if file.size() > MAX_IMAGE_BYTES as u64 {
                            studio.error("Images are limited to 5 MiB.");
                            return;
                        }
                        busy.set(true);
                        let revision = studio.drafts.peek().etag.clone();
                        let result = match file.read_bytes().await {
                            Ok(bytes) => api().upload_image(&studio.session(), &revision, &file.name(), bytes.to_vec()).await.map_err(|error| error.to_string()),
                            Err(_) => Err("Could not read the selected image.".into()),
                        };
                        match result {
                            Ok(_) => match api().drafts().await {
                                Ok(drafts) => { studio.drafts.set(drafts); studio.inform("Image added to the library."); }
                                Err(error) => studio.error(error.to_string()),
                            },
                            Err(error) => studio.error(error),
                        }
                        busy.set(false);
                    }
                }
            }
            if busy() { p { role: "status", "Uploading…" } }
        }
        if library.value.images.is_empty() {
            EmptyState { title: "No images yet", detail: "Upload a PNG, JPEG, GIF, or WebP file.", icon: Glyph::Image }
        } else {
            div { class: "studio-media-grid",
                for image in library.value.images.values() {
                    {
                        let id = image.id.clone();
                        rsx! {
                            Card { key: "{image.id}", class: "studio-card studio-media-card",
                                img { src: "/api/media/{image.id}", width: "{image.width}", height: "{image.height}", loading: "lazy", alt: "{image.name}" }
                                h2 { "{image.name}" }
                                small { class: "nv-muted", "{image.width} × {image.height} · {image.bytes.div_ceil(1024)} KiB" }
                                if removing().as_deref() == Some(id.as_str()) {
                                    div { class: "studio-actions",
                                        Button { variant: Variant::Danger, size: nuvora_ui::Size::Small, loading: busy(),
                                            onclick: move |_| {
                                                let id = id.clone();
                                                busy.set(true);
                                                spawn(async move {
                                                    let revision = studio.drafts.peek().etag.clone();
                                                    match api().delete_image(&studio.session(), &revision, &id).await {
                                                        Ok(value) => { studio.drafts.set(value); removing.set(None); studio.inform("Image removed from the library."); }
                                                        Err(error) => studio.error(error.to_string()),
                                                    }
                                                    busy.set(false);
                                                });
                                            }, "Confirm removal" }
                                        Button { variant: Variant::Quiet, size: nuvora_ui::Size::Small, onclick: move |_| removing.set(None), "Cancel" }
                                    }
                                } else {
                                    Button { variant: Variant::Quiet, size: nuvora_ui::Size::Small, onclick: move |_| removing.set(Some(id.clone())), "Remove" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
