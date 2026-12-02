mod catalog;
mod pages;

use std::collections::{BTreeMap, BTreeSet};

use dioxus::prelude::*;
use nuvora_core::{
    Image, Invalid, PaletteStyle, Post, Site, Snapshot, ThemeMode, author_id, digest, post_path,
};
use nuvora_ui::{Style, Theme};

pub const TEMPLATE: &str = env!("NUVORA_TEMPLATE");
pub const MAX_FILES: usize = 750;
pub const MAX_FILE_BYTES: usize = 3 * 1024 * 1024;
pub const READER_SCRIPT: &str = include_str!("../assets/reader.js");
pub fn reader_stylesheet() -> &'static str {
    READER_CSS
}
const READER_CSS: &str = include_str!("../assets/reader.css");
const READER_MOTION: &str = include_str!("../assets/reader-motion.css");

pub fn theme(site: &Site) -> Theme {
    let style = match site.palette {
        PaletteStyle::Vivid => Style::Vivid,
        PaletteStyle::Tinted => Style::Tinted,
        PaletteStyle::Soft => Style::Soft,
        PaletteStyle::Monochrome => Style::Monochrome,
    };
    Theme::from_hex(&site.seed, style).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Page {
    Home,
    Posts,
    Archive,
    Notes(usize),
    Post(String),
    About,
    Search,
    Tags,
    Tag(String),
    Category(String),
    Author(String),
    Rss,
    Sitemap,
    SearchIndex,
    Manifest,
    Robots,
    NotFound,
    Style,
    Script,
    Icon,
}

pub struct SitePlan<'a> {
    data: &'a Snapshot,
    pages: BTreeMap<String, Page>,
    sorted: Vec<&'a Post>,
    css: String,
    css_route: String,
    js_route: String,
}

impl<'a> SitePlan<'a> {
    pub fn new(data: &'a Snapshot) -> Result<Self, Invalid> {
        let css = format!(
            "{}\n{}\n{READER_CSS}\n{READER_MOTION}",
            theme(&data.site).css(),
            nuvora_ui::STYLESHEET
        );
        let css_route = format!("/_nuvora/{}.css", digest(&css));
        let js_route = format!("/_nuvora/{}.js", digest(READER_SCRIPT));
        let mut pages = BTreeMap::from([
            ("/".into(), Page::Home),
            ("/post/".into(), Page::Posts),
            ("/archive/".into(), Page::Archive),
            ("/shorts/".into(), Page::Notes(0)),
            ("/about/".into(), Page::About),
            ("/search/".into(), Page::Search),
            ("/tags/".into(), Page::Tags),
            ("/feed.xml".into(), Page::Rss),
            ("/sitemap.xml".into(), Page::Sitemap),
            ("/search.json".into(), Page::SearchIndex),
            ("/manifest.webmanifest".into(), Page::Manifest),
            ("/robots.txt".into(), Page::Robots),
            ("/404.html".into(), Page::NotFound),
            ("/favicon.svg".into(), Page::Icon),
            (css_route.clone(), Page::Style),
            (js_route.clone(), Page::Script),
        ]);
        for post in data.posts.values() {
            pages.insert(post_path(&post.slug), Page::Post(post.slug.clone()));
            for tag in &post.tags {
                pages.insert(group_path("tags", tag), Page::Tag(tag.clone()));
            }
            for author in post.byline(&data.site) {
                pages.insert(
                    group_path("author", author),
                    Page::Author(author.to_owned()),
                );
            }
            if !post.category.is_empty() {
                pages.insert(
                    group_path("category", &post.category),
                    Page::Category(post.category.clone()),
                );
            }
        }
        for note in data.notes.values() {
            let author = if note.author.is_empty() {
                &data.site.author
            } else {
                &note.author
            };
            pages.insert(group_path("author", author), Page::Author(author.clone()));
        }
        for number in 1..data.notes.len().div_ceil(pages::NOTES_PER_PAGE) {
            pages.insert(format!("/shorts/page/{}/", number + 1), Page::Notes(number));
        }
        if pages.len() > MAX_FILES {
            return Err(Invalid(
                "The generated site exceeds 750 files. Reduce the number of tag and author pages.",
            ));
        }
        let mut sorted: Vec<_> = data.posts.values().collect();
        sorted.sort_unstable_by(|first, second| {
            second
                .date
                .cmp(&first.date)
                .then_with(|| first.slug.cmp(&second.slug))
        });
        Ok(Self {
            data,
            pages,
            sorted,
            css,
            css_route,
            js_route,
        })
    }

    pub fn routes(&self) -> impl ExactSizeIterator<Item = &str> {
        self.pages.keys().map(String::as_str)
    }

    pub fn render(&self, route: &str) -> Option<String> {
        let page = self.pages.get(route)?;
        let output = match page {
            Page::Style => self.css.clone(),
            Page::Script => READER_SCRIPT.to_owned(),
            Page::Icon => pages::SITE_ICON.to_owned(),
            Page::Rss => catalog::rss(self),
            Page::Sitemap => catalog::sitemap(self),
            Page::SearchIndex => catalog::search_index(self),
            Page::Manifest => catalog::manifest(self),
            Page::Robots => format!(
                "User-agent: *\nAllow: /\nDisallow: /api/\nDisallow: /studio/\nSitemap: {}/sitemap.xml\n",
                self.data.site.origin
            ),
            _ => pages::render(self, route, page),
        };
        Some(output)
    }

    fn discoverable_routes(&self) -> impl Iterator<Item = &str> {
        self.pages
            .keys()
            .map(String::as_str)
            .filter(|path| path.ends_with('/') && *path != "/search/")
    }

    fn tags(&self) -> BTreeSet<&str> {
        self.sorted
            .iter()
            .flat_map(|post| post.tags.iter().map(String::as_str))
            .collect()
    }
}

pub fn preview(post: &Post, site: &Site, cover: Option<&Image>) -> Element {
    pages::article(post, site, cover, true)
}

pub fn group_path(group: &str, name: &str) -> String {
    format!("/{group}/{}/", author_id(name))
}

pub fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, suffix)| suffix) {
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("xml") if path == "/feed.xml" => "application/rss+xml; charset=utf-8",
        Some("xml") => "application/xml; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("webmanifest") => "application/manifest+json; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("svg") => "image/svg+xml",
        _ => "text/html; charset=utf-8",
    }
}

pub fn select_mode(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::System => "system",
    }
}
