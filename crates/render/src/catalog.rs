use std::fmt::Write;

use nuvora_core::{NaiveDate, plain_text, post_path};
use serde::Serialize;

use crate::SitePlan;

fn xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn rss(plan: &SitePlan<'_>) -> String {
    let site = &plan.data.site;
    let mut feed = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><rss version=\"2.0\"><channel><title>{}</title><link>{}/</link><description>{}</description><language>{}</language>",
        xml(&site.title),
        xml(&site.origin),
        xml(&site.tagline),
        xml(&site.language)
    );
    for post in plan.sorted.iter().take(30) {
        let url = format!("{}{}", xml(&site.origin), post_path(&post.slug));
        let summary = if post.summary.is_empty() {
            plain_text(&post.markdown)
                .chars()
                .take(240)
                .collect::<String>()
        } else {
            post.summary.clone()
        };
        let _ = write!(
            feed,
            "<item><title>{}</title><link>{url}</link><guid>{url}</guid><description>{}</description>",
            xml(&post.title),
            xml(&summary)
        );
        if let Some(date) = NaiveDate::parse_from_str(&post.date, "%Y-%m-%d")
            .ok()
            .and_then(|date| date.and_hms_opt(0, 0, 0))
        {
            let _ = write!(feed, "<pubDate>{}</pubDate>", date.and_utc().to_rfc2822());
        }
        feed.push_str("</item>");
    }
    feed.push_str("</channel></rss>");
    feed
}

pub fn sitemap(plan: &SitePlan<'_>) -> String {
    let origin = xml(&plan.data.site.origin);
    let mut output = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">",
    );
    for path in plan.discoverable_routes() {
        let _ = write!(output, "<url><loc>{origin}{}</loc></url>", xml(path));
    }
    output.push_str("</urlset>");
    output
}

#[derive(Serialize)]
struct SearchEntry<'a> {
    url: String,
    title: &'a str,
    summary: &'a str,
    text: String,
    date: &'a str,
    tags: &'a [String],
}

pub fn search_index(plan: &SitePlan<'_>) -> String {
    let rows: Vec<_> = plan
        .sorted
        .iter()
        .map(|post| SearchEntry {
            url: post_path(&post.slug),
            title: &post.title,
            summary: &post.summary,
            text: plain_text(&post.markdown).chars().take(1400).collect(),
            date: &post.date,
            tags: &post.tags,
        })
        .collect();
    serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
}

pub fn manifest(plan: &SitePlan<'_>) -> String {
    serde_json::json!({
        "name": plan.data.site.title,
        "short_name": plan.data.site.title.chars().take(20).collect::<String>(),
        "description": plan.data.site.tagline,
        "lang": plan.data.site.language,
        "start_url": "/",
        "display": "standalone",
        "icons": [{"src": "/favicon.svg", "sizes": "any", "type": "image/svg+xml"}]
    })
    .to_string()
}
