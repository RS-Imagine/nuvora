use dioxus::prelude::*;
use nuvora_core::{Image, Note, Post, Site, markdown, plain_text, post_path};
use nuvora_ui::{EmptyState, Glyph, Icon, NavItem, NavigationDock};

use crate::{Page, SitePlan, group_path, select_mode};

pub const NOTES_PER_PAGE: usize = 8;
pub const SITE_ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><rect x="1" y="1" width="46" height="46" rx="14" fill="#285744"/><path fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M11 31h26M14 26l7-12 6 8 4-5 6 9M24 34v-4"/></svg>"##;

pub fn render(plan: &SitePlan<'_>, route: &str, page: &Page) -> String {
    let site = &plan.data.site;
    let name = match page {
        Page::Home => site.title.clone(),
        Page::Posts => "Articles".into(),
        Page::Archive => "Archive".into(),
        Page::Notes(_) => "Field notes".into(),
        Page::Post(slug) => plan.data.posts[slug].title.clone(),
        Page::About => "About".into(),
        Page::Search => "Search".into(),
        Page::Tags => "Tags".into(),
        Page::Tag(name) | Page::Category(name) | Page::Author(name) => name.clone(),
        _ => "Page not found".into(),
    };
    let description = match page {
        Page::Post(slug) if !plan.data.posts[slug].summary.is_empty() => {
            &plan.data.posts[slug].summary
        }
        _ => &site.tagline,
    };
    let title = if route == "/" {
        name.clone()
    } else {
        format!("{name} · {}", site.title)
    };
    let canonical = format!("{}{route}", site.origin);
    let mode = select_mode(site.mode);
    let fragment = dioxus_ssr::render_element(rsx! {
        head {
            meta { charset: "utf-8" }
            meta { name: "viewport", content: "width=device-width,initial-scale=1" }
            meta { name: "description", content: "{description}" }
            if matches!(page, Page::Search | Page::NotFound) { meta { name: "robots", content: "noindex" } }
            meta { property: "og:title", content: "{title}" }
            meta { property: "og:description", content: "{description}" }
            meta { property: "og:url", content: "{canonical}" }
            title { "{title}" }
            link { rel: "canonical", href: "{canonical}" }
            link { rel: "icon", href: "/favicon.svg", r#type: "image/svg+xml" }
            link { rel: "alternate", r#type: "application/rss+xml", href: "/feed.xml", title: "RSS" }
            link { rel: "manifest", href: "/manifest.webmanifest" }
            link { rel: "stylesheet", href: "{plan.css_route}" }
            script { src: "{plan.js_route}" }
        }
        body { class: "reader",
            a { href: "#main-content", class: "nv-skip", "Skip to content" }
            {header(site, route)}
            main { id: "main-content", class: "reader-shell", tabindex: "-1",
                {body(plan, page, &name)}
            }
            footer { class: "reader-footer reader-shell",
                span { "{site.title}" }
                nav { aria_label: "Footer navigation",
                    a { href: "/feed.xml", "RSS" }
                    a { href: "/about/", "About" }
                }
            }
            NavigationDock { items: navigation(route).into_iter().filter(|item| item.href != "/about/").collect() }
        }
    });
    format!(
        "<!doctype html><html lang=\"{}\" data-theme=\"{mode}\" data-default-theme=\"{mode}\">{fragment}</html>",
        site.language
    )
}

fn navigation(route: &str) -> Vec<NavItem> {
    [
        ("Home", "/", Glyph::Home),
        ("Articles", "/post/", Glyph::Book),
        ("Notes", "/shorts/", Glyph::Note),
        ("Archive", "/archive/", Glyph::Archive),
        ("About", "/about/", Glyph::User),
    ]
    .into_iter()
    .map(|(label, href, glyph)| NavItem {
        label: label.into(),
        href: href.into(),
        glyph,
        current: route == href || href != "/" && route.starts_with(href),
    })
    .collect()
}

fn header(site: &Site, route: &str) -> Element {
    let items = navigation(route);
    rsx! {
        header { class: "reader-header",
            div { class: "reader-header-inner reader-shell",
                a { class: "reader-brand", href: "/",
                    span { class: "reader-brand-mark", Icon { glyph: Glyph::Mountain, size: 24 } }
                    span { "{site.title}" }
                }
                nav { class: "reader-nav", aria_label: "Primary navigation",
                    for link in items {
                        a { href: "{link.href}", aria_current: link.current.then_some("page"), "{link.label}" }
                    }
                }
                div { class: "reader-tools",
                    a { href: "/search/", class: "nv-button nv-quiet nv-icon-button", aria_label: "Search", title: "Search",
                        Icon { glyph: Glyph::Search } }
                    details { class: "nv-dropdown reader-preferences",
                        summary { class: "nv-button nv-quiet nv-icon-button", aria_label: "Reading settings", title: "Reading settings",
                            Icon { glyph: Glyph::Sliders } }
                        div { class: "nv-menu nv-glass",
                            label { class: "nv-field", span { "Appearance" }
                                select { id: "reader-theme", aria_label: "Appearance",
                                    option { value: "system", "System" }
                                    option { value: "light", "Light" }
                                    option { value: "dark", "Dark" }
                                }
                            }
                            label { class: "nv-field", span { "Reading font" }
                                select { id: "reader-font", aria_label: "Reading font",
                                    option { value: "serif", "Serif" }
                                    option { value: "sans", "Sans serif" }
                                }
                            }
                            label { class: "nv-field", span { "Text size" }
                                select { id: "reader-size", aria_label: "Text size",
                                    option { value: "regular", "Regular" }
                                    option { value: "large", "Large" }
                                }
                            }
                            label { class: "nv-check",
                                input { id: "reader-solid", r#type: "checkbox" }
                                "Solid panels"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn body(plan: &SitePlan<'_>, page: &Page, name: &str) -> Element {
    let site = &plan.data.site;
    match page {
        Page::Home => home(plan),
        Page::Post(slug) => {
            let post = &plan.data.posts[slug];
            let cover = post.cover.as_ref().and_then(|id| plan.data.images.get(id));
            article(post, site, cover, false)
        }
        Page::Notes(page) => {
            let mut notes: Vec<_> = plan.data.notes.values().collect();
            notes.sort_unstable_by(|first, second| {
                second
                    .date
                    .cmp(&first.date)
                    .then_with(|| first.slug.cmp(&second.slug))
            });
            let pages = notes.len().div_ceil(NOTES_PER_PAGE);
            let back = match page {
                0 => None,
                1 => Some("/shorts/".into()),
                prior => Some(format!("/shorts/page/{prior}/")),
            };
            let forward = (page + 1 < pages).then(|| format!("/shorts/page/{}/", page + 2));
            rsx! {
                {page_heading(name)}
                if notes.is_empty() {
                    EmptyState { title: "No field notes yet", detail: "Published notes will appear here.", icon: Glyph::Note }
                } else {
                    div { class: "notes-flow",
                        for note in notes.into_iter().skip(page * NOTES_PER_PAGE).take(NOTES_PER_PAGE) {
                            {note_body(note, site)}
                        }
                    }
                }
                nav { class: "reader-pagination", aria_label: "Field note pages",
                    if let Some(href) = back { a { href, "Newer notes" } }
                    if let Some(href) = forward { a { href, "Older notes" } }
                }
            }
        }
        Page::Archive => archive(plan),
        Page::Tags => rsx! {
            {page_heading(name)}
            ul { class: "reader-tags",
                for tag in plan.tags() {
                    li { a { href: group_path("tags", tag), class: "nv-badge", "{tag}" } }
                }
            }
            if plan.tags().is_empty() { p { class: "nv-muted", "No tags yet." } }
        },
        Page::About => {
            let about = markdown(&site.about, false);
            rsx! { {page_heading(name)}
                div { class: "reader-prose",
                    if site.about.is_empty() { p { "{site.tagline}" } }
                    else { div { dangerous_inner_html: about.html().to_owned() } }
                }
            }
        }
        Page::Search => rsx! {
            {page_heading(name)}
            form { id: "reader-search", role: "search", method: "get", action: "/search/",
                label { class: "nv-field", span { "Search published articles" },
                    input { name: "q", id: "search-query", r#type: "search", maxlength: "180", placeholder: "Try a title, tag, or phrase" }
                }
                button { class: "nv-button nv-primary", r#type: "submit", "Search" }
            }
            p { id: "search-status", role: "status", class: "nv-muted" }
            ul { id: "search-results", class: "reader-results" }
            noscript { p { "Browse the " a { href: "/archive/", "archive" } " to find an article." } }
        },
        Page::NotFound => rsx! {
            {page_heading(name)}
            p { "This page is unavailable. " a { href: "/", "Return home" } }
        },
        Page::Posts | Page::Tag(_) | Page::Category(_) | Page::Author(_) => {
            let posts: Vec<_> = plan
                .sorted
                .iter()
                .copied()
                .filter(|post| match page {
                    Page::Tag(tag) => post.tags.contains(tag),
                    Page::Category(category) => &post.category == category,
                    Page::Author(author) => post.byline(site).contains(&author.as_str()),
                    _ => true,
                })
                .collect();
            let author_notes: Vec<_> = if let Page::Author(name) = page {
                plan.data
                    .notes
                    .values()
                    .filter(|note| {
                        if note.author.is_empty() {
                            &site.author == name
                        } else {
                            &note.author == name
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            };
            rsx! {
                {page_heading(name)}
                {post_list(&posts)}
                if !author_notes.is_empty() {
                    h2 { class: "reader-subheading", "Field notes" }
                    div { class: "notes-flow",
                        for note in author_notes { {note_body(note, site)} }
                    }
                }
            }
        }
        _ => rsx! {},
    }
}

pub fn article(post: &Post, site: &Site, cover: Option<&Image>, private_media: bool) -> Element {
    let markup = markdown(&post.markdown, private_media);
    let read_time = plain_text(&post.markdown)
        .split_whitespace()
        .count()
        .div_ceil(230)
        .max(1);
    let media = if private_media {
        "/api/media/"
    } else {
        "/media/"
    };
    rsx! {
        article { class: "reader-article",
            header { class: "article-header",
                div { class: "reader-meta",
                    time { datetime: "{post.date}", "{post.date}" }
                    span { aria_hidden: "true", "·" }
                    span { "{read_time} min read" }
                    if !post.category.is_empty() {
                        a { href: group_path("category", &post.category), "{post.category}" }
                    }
                }
                h1 { "{post.title}" }
                if !post.summary.is_empty() { p { class: "article-deck", "{post.summary}" } }
                div { class: "article-byline",
                    for author in post.byline(site) {
                        a { href: group_path("author", author), Icon { glyph: Glyph::User, size: 16 } "{author}" }
                    }
                }
            }
            if let Some(image) = cover {
                img { class: "article-cover", src: "{media}{image.id}", width: "{image.width}", height: "{image.height}", alt: "{image.name}" }
            }
            if !markup.headings.is_empty() {
                nav { class: "article-contents", aria_label: "Table of contents",
                    strong { "On this page" }
                    ul {
                        for heading in &markup.headings {
                            li { "data-level": "{heading.level}", a { href: "#{heading.id}", "{heading.title}" } }
                        }
                    }
                }
            }
            div { class: "reader-prose", dangerous_inner_html: markup.html().to_owned() }
            if !post.tags.is_empty() {
                ul { class: "reader-tags",
                    for tag in &post.tags {
                        li { a { class: "nv-badge", href: group_path("tags", tag), "{tag}" } }
                    }
                }
            }
        }
    }
}

fn page_heading(title: &str) -> Element {
    rsx! { header { class: "reader-page-heading", h1 { "{title}" } } }
}

fn home(plan: &SitePlan<'_>) -> Element {
    let site = &plan.data.site;
    let latest = plan.data.notes.values().max_by(|first, second| {
        first
            .date
            .cmp(&second.date)
            .then_with(|| first.slug.cmp(&second.slug))
    });
    let feature = plan.sorted.first().copied();
    let image = feature
        .and_then(|entry| entry.cover.as_ref())
        .and_then(|id| plan.data.images.get(id));
    rsx! {
        header { class: "reader-intro",
            div {
                h1 { if site.tagline.is_empty() { "{site.title}" } else { "{site.tagline}" } }
                a { class: "nv-button nv-secondary", href: "/post/", Icon { glyph: Glyph::Book, size: 18 } "Explore articles" }
            }
            if let Some(image) = image {
                figure { class: "reader-intro-image",
                    img { src: "/media/{image.id}", width: "{image.width}", height: "{image.height}", alt: "{image.name}", fetchpriority: "high" }
                }
            }
        }
        div { class: "reader-home-grid",
            section { class: "reader-home-section",
                header { h2 { "Latest articles" } a { href: "/archive/", "Archive" Icon { glyph: Glyph::ArrowUpRight, size: 16 } } }
                {post_list(&plan.sorted[..plan.sorted.len().min(4)])}
            }
            section { class: "reader-home-section reader-journal",
                header { h2 { "Field notes" } a { href: "/shorts/", "All notes" Icon { glyph: Glyph::ArrowUpRight, size: 16 } } }
                if let Some(note) = latest { {note_body(note, site)} }
                else { p { class: "nv-muted", "No field notes published yet." } }
            }
        }
    }
}

fn post_list(posts: &[&Post]) -> Element {
    if posts.is_empty() {
        return rsx! { EmptyState { title: "No articles yet", detail: "Published writing will appear here.", icon: Glyph::Book } };
    }
    rsx! {
        div { class: "reader-entries",
            for post in posts.iter().copied() {
                article { key: "{post.slug}", class: "reader-entry",
                    time { datetime: "{post.date}", "{post.date}" }
                    h3 { a { href: post_path(&post.slug), "{post.title}" } }
                    if !post.summary.is_empty() { p { "{post.summary}" } }
                    div { class: "reader-entry-tags",
                        for tag in post.tags.iter().take(3) {
                            a { href: group_path("tags", tag), class: "nv-badge", "{tag}" }
                        }
                    }
                }
            }
        }
    }
}

fn note_body(note: &Note, site: &Site) -> Element {
    let markup = markdown(&note.markdown, false);
    let author = if note.author.is_empty() {
        &site.author
    } else {
        &note.author
    };
    let date = note.date.replace(' ', "T");
    rsx! {
        article { class: "reader-note", id: "note-{note.slug}",
            div { class: "reader-meta",
                time { datetime: "{date}", "{note.date}" }
                a { href: group_path("author", author), "{author}" }
            }
            div { class: "reader-prose", dangerous_inner_html: markup.html().to_owned() }
        }
    }
}

fn archive(plan: &SitePlan<'_>) -> Element {
    let years: Vec<_> = plan
        .sorted
        .chunk_by(|a, b| a.date.get(..4) == b.date.get(..4))
        .collect();
    rsx! {
        {page_heading("Archive")}
        a { class: "nv-button nv-secondary", href: "/tags/", "Browse tags" }
        div { class: "reader-archive",
            for group in years {
                section {
                    h2 { "{group[0].date.get(..4).unwrap_or_default()}" }
                    {post_list(group)}
                }
            }
            if plan.sorted.is_empty() { p { class: "nv-muted", "No articles are archived yet." } }
        }
    }
}
