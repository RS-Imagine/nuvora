use nuvora_core::{
    DraftChange, Drafts, Note, Post, PublishAction, Site, Snapshot, digest, markdown, plain_text,
};

fn post(slug: &str, title: &str) -> Post {
    Post {
        slug: slug.into(),
        title: title.into(),
        date: "2026-12-02".into(),
        ..Post::default()
    }
}

fn drafts() -> Drafts {
    Drafts {
        site: Site {
            origin: "https://nuvora.example".into(),
            ..Site::default()
        },
        ..Drafts::default()
    }
}

#[test]
fn publishes_only_the_selected_draft_and_preserves_withdrawn_source() {
    let mut drafts = drafts();
    let initial_site = drafts.site.clone();
    drafts.site.title = "Unpublished setting".into();
    for entry in [
        post("first", "Selected"),
        post("second", "Unpublished article"),
    ] {
        drafts
            .apply(DraftChange::SavePost {
                original: None,
                post: entry,
            })
            .unwrap();
    }
    let initial = Snapshot {
        site: initial_site.clone(),
        ..Snapshot::default()
    };
    let live = Snapshot::prepare(
        Some(initial),
        &drafts,
        &PublishAction::Article {
            slug: "first".into(),
        },
    )
    .unwrap();
    assert_eq!(live.site, initial_site);
    assert_eq!(live.posts.keys().collect::<Vec<_>>(), ["first"]);
    let next = Snapshot::prepare(
        Some(live),
        &drafts,
        &PublishAction::WithdrawArticle {
            slug: "first".into(),
        },
    )
    .unwrap();
    assert!(next.posts.is_empty());
    assert!(drafts.posts.contains_key("first"));
}

#[test]
fn successive_address_changes_flatten_redirects_and_preserve_conflicting_drafts() {
    let mut drafts = drafts();
    drafts
        .apply(DraftChange::SavePost {
            original: None,
            post: post("first", "One"),
        })
        .unwrap();
    drafts
        .apply(DraftChange::SavePost {
            original: None,
            post: post("other", "Two"),
        })
        .unwrap();
    let live = Snapshot::prepare(
        None,
        &drafts,
        &PublishAction::Article {
            slug: "first".into(),
        },
    )
    .unwrap();
    assert!(
        drafts
            .apply(DraftChange::SavePost {
                original: Some("first".into()),
                post: post("other", "One")
            })
            .is_err()
    );
    assert_eq!(drafts.posts.len(), 2);
    drafts
        .apply(DraftChange::SavePost {
            original: Some("first".into()),
            post: post("second", "One"),
        })
        .unwrap();
    drafts
        .apply(DraftChange::SavePost {
            original: Some("second".into()),
            post: post("third", "One"),
        })
        .unwrap();
    let next = Snapshot::prepare(
        Some(live),
        &drafts,
        &PublishAction::Article {
            slug: "third".into(),
        },
    )
    .unwrap();
    assert_eq!(next.aliases()["/post/first/"], "/post/third/");
    assert_eq!(next.aliases()["/post/second/"], "/post/third/");
    assert_eq!(next.posts.len(), 1);
}

#[test]
fn calendar_and_path_validation_is_strict() {
    assert!(post("legacy_id", "云境").validate().is_ok());
    for slug in ["", "/hidden", "../other", "_missing", "first%20note"] {
        assert!(post(slug, "Title").validate().is_err());
    }
    for date in ["2025-02-29", "2026-03-32", "2026-13-02", "2026-04-00"] {
        assert!(
            Post {
                date: date.into(),
                ..post("valid", "Title")
            }
            .validate()
            .is_err()
        );
    }
    assert!(
        Note {
            slug: "morning".into(),
            date: "2026-12-02 24:02".into(),
            ..Note::default()
        }
        .validate()
        .is_err()
    );
    assert!(
        Site {
            origin: "https://nuvora.example/blog".into(),
            ..Site::default()
        }
        .validate()
        .is_err()
    );
}

#[test]
fn renders_known_markdown_and_escapes_source_html() {
    let source = r#"## Clouds and wind

A note on $x^2$.

<aside>Raw note</aside>

[Local file](file:///notes.txt)

```rust
let number = 32;
let dollars = "$3";
```"#;
    let result = markdown(source, false);
    assert_eq!(result.headings[0].title, "Clouds and wind");
    assert!(result.html().contains("id=\"section-1\""));
    assert!(result.html().contains("<math"));
    assert!(result.html().contains("&lt;aside&gt;"));
    assert!(!result.html().contains("href=\"file:"));
    assert!(result.html().contains("code-keyword"));
    assert!(result.html().contains("$3"));
    assert!(plain_text(source).contains("Clouds and wind"));
}

#[test]
fn managed_media_is_checked_on_save_and_private_preview_uses_an_authorized_route() {
    let mut drafts = drafts();
    let id = format!("{}.png", digest("image bytes"));
    let entry = Post {
        markdown: format!("![Cloud](/media/{id})"),
        ..post("first", "Clouds")
    };
    assert!(
        drafts
            .apply(DraftChange::SavePost {
                original: None,
                post: entry.clone()
            })
            .is_err()
    );
    let preview = markdown(&entry.markdown, true);
    assert!(preview.html().contains(&format!("/api/media/{id}")));
    assert!(
        markdown(&entry.markdown, false)
            .html()
            .contains(&format!("\"/media/{id}\""))
    );
}
