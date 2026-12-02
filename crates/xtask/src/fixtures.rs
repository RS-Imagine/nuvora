use std::{collections::BTreeMap, fs, time::Instant};

use anyhow::{Context, Result, ensure};
use nuvora_core::{Post, Site, Snapshot, digest};
use nuvora_render::{SitePlan, TEMPLATE};

pub fn generate(args: &[String]) -> Result<()> {
    let count: usize = args
        .first()
        .map_or(Ok(1), |value| value.parse())
        .context("number of test articles")?;
    ensure!((1..=500).contains(&count), "Choose 1–500 test articles");
    let posts = (0..count).map(|index| {
        let post = Post {
            slug: format!("article-{index}"),
            date: "2026-12-02".into(),
            title: format!("An afternoon in the hills {index}"),
            summary: "Notes on walking slowly and paying attention.".into(),
            tags: vec!["Journal".into()],
            markdown: format!("## A marked trail\n\n{}\n\n$x^2$\n\n```rust\nfn main() {{ let count = 3; }}\n```", "The trail winds through the hills and down to the water. ".repeat(55)),
            ..Post::default()
        };
        (post.slug.clone(), post)
    }).collect();
    let snapshot = Snapshot {
        posts,
        site: Site {
            origin: "https://nuvora.example".into(),
            ..Site::default()
        },
        ..Snapshot::default()
    };
    manifest(&snapshot)
}

pub fn read_snapshot(args: &[String]) -> Result<()> {
    let path = args.first().context("snapshot JSON file")?;
    let source: Snapshot = serde_json::from_slice(&fs::read(path)?)?;
    manifest(&source)
}

fn manifest(snapshot: &Snapshot) -> Result<()> {
    let start = Instant::now();
    let plan = SitePlan::new(snapshot)?;
    let mut bytes = 0;
    let mut hashes = BTreeMap::new();
    for route in plan.routes() {
        let content = plan.render(route).context("fixture route")?;
        bytes += content.len();
        hashes.insert(route, digest(content));
    }
    println!(
        "{}",
        serde_json::json!({
            "posts": snapshot.posts.len(), "files": hashes.len(), "bytes": bytes,
            "milliseconds": start.elapsed().as_secs_f64() * 1000.0,
            "template": TEMPLATE, "digests": hashes,
        })
    );
    Ok(())
}
