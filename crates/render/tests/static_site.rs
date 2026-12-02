use std::collections::BTreeMap;

use nuvora_core::{Note, Post, Site, Snapshot, digest, is_digest};
use nuvora_render::{SitePlan, TEMPLATE};

fn site() -> Snapshot {
    let post = Post {
        slug: "first".into(),
        title: "Clouds & mist".into(),
        summary: "A quiet > bright day.".into(),
        markdown: "## First light\n\nClouds passed over the lake.\n\n$x^2$".into(),
        date: "2026-12-02".into(),
        authors: vec!["A Writer".into()],
        tags: vec!["Nature".into()],
        ..Post::default()
    };
    let note = Note {
        slug: "moon".into(),
        markdown: "The moon came up over the hills.".into(),
        date: "2026-12-01 18:00".into(),
        ..Note::default()
    };
    Snapshot {
        posts: BTreeMap::from([(post.slug.clone(), post)]),
        notes: BTreeMap::from([(note.slug.clone(), note)]),
        site: Site {
            origin: "https://nuvora.example".into(),
            ..Site::default()
        },
        ..Snapshot::default()
    }
}

#[test]
fn rsx_documents_contain_complete_content_metadata_and_stable_assets() {
    let site = site();
    let plan = SitePlan::new(&site).unwrap();
    let html = plan.render("/post/first/").unwrap();
    assert!(html.starts_with("<!doctype html><html"));
    assert!(html.contains("Clouds passed over the lake."));
    assert!(html.contains("https://nuvora.example/post/first/"));
    assert!(html.contains("<math"));
    assert!(!html.contains(".wasm"));
    assert!(is_digest(TEMPLATE));
    for route in plan.routes().filter(|route| route.starts_with("/_nuvora/")) {
        let hash = digest(plan.render(route).unwrap());
        assert!(route.contains(&hash));
        assert!(html.contains(route));
    }
    let second = SitePlan::new(&site).unwrap();
    for path in plan.routes() {
        assert_eq!(plan.render(path), second.render(path));
    }
}

#[test]
fn discovery_and_search_use_only_published_routes_and_escape_titles() {
    let site = site();
    let plan = SitePlan::new(&site).unwrap();
    let rss = plan.render("/feed.xml").unwrap();
    assert!(rss.contains("Clouds &amp; mist"));
    assert!(rss.contains("https://nuvora.example/post/first/"));
    assert!(
        plan.render("/sitemap.xml")
            .unwrap()
            .contains("/post/first/")
    );
    assert!(
        plan.render("/search.json")
            .unwrap()
            .contains("Clouds passed over the lake")
    );
    assert!(
        plan.render("/shorts/")
            .unwrap()
            .contains("The moon came up")
    );
}
