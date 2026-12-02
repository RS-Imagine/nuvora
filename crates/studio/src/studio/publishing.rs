use dioxus::prelude::*;
use nuvora_core::{HistoricalRelease, Pending, PublishAction, ReleaseSummary, StagedFile, digest};
use nuvora_render::{SitePlan, TEMPLATE};
use nuvora_ui::{Button, Glyph, Progress, Variant};

use super::{Studio, api};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    pub done: usize,
    pub total: usize,
}

impl Studio {
    pub fn start_publication(mut self, action: Option<PublishAction>) {
        if self.operation.peek().is_some() {
            return;
        }
        self.operation.set(Some(Operation { done: 0, total: 0 }));
        self.notice.set(None);
        dioxus::core::spawn_forever(async move {
            let client = api();
            let session = self.session();
            let etag = self.drafts.peek().etag.clone();
            let attempt = match action {
                Some(action) => client.start(&session, &etag, TEMPLATE, &action).await,
                None => client.pending().await,
            };
            let outcome = match attempt {
                Ok(pending) => self.ship(pending).await,
                Err(error) => Err(error.to_string()),
            };
            self.operation.set(None);
            if let Ok(status) = client.publication().await {
                self.publication.set(status);
            }
            match outcome {
                Ok(_) => self.inform("Published. Your site is live."),
                Err(error) => self.error(error),
            }
        });
    }

    async fn ship(mut self, pending: Pending) -> Result<ReleaseSummary, String> {
        if pending.job.template != TEMPLATE {
            return Err("Reload Studio to use the current renderer.".into());
        }
        let client = api();
        let session = self.session();
        let plan = SitePlan::new(&pending.source).map_err(|error| error.to_string())?;
        let total = plan.routes().len();
        for (index, route) in plan.routes().enumerate() {
            self.operation.set(Some(Operation { done: index, total }));
            let content = plan
                .render(route)
                .ok_or_else(|| "The publication route was unavailable.".to_owned())?;
            let hash = digest(&content);
            let unchanged = pending.prior_files.get(route) == Some(&hash);
            let mut file = StagedFile {
                route: route.into(),
                digest: hash,
                content: (!unchanged).then(|| content.clone()),
            };
            match client.stage(&session, &pending.job.id, &file).await {
                Err(error) if unchanged && error.status() == Some(412) => {
                    file.content = Some(content);
                    client
                        .stage(&session, &pending.job.id, &file)
                        .await
                        .map_err(|error| error.to_string())?;
                }
                result => result.map_err(|error| error.to_string())?,
            }
        }
        self.operation.set(Some(Operation { done: total, total }));
        client
            .commit(&session, &pending.job.id)
            .await
            .map_err(|error| error.to_string())
    }
}

#[component]
pub fn PublicationPage() -> Element {
    let studio = use_context::<Studio>();
    let current = studio.publication.read();
    let pending = current.pending.clone();
    let matching = current.renderer == TEMPLATE;
    let busy = studio.operation.read().is_some();
    let history = current.history.clone();
    let mut inspected = use_signal(|| None::<HistoricalRelease>);
    let mut inspecting = use_signal(|| false);
    rsx! {
        div { class: "studio-heading", div { h1 { "Publishing" } p { "Manage the live edition and review previous releases." } } }
        div { class: "studio-settings",
            section { class: "nv-card studio-card",
                h2 { "Live edition" }
                if let Some(live) = &current.current {
                    p { "{live.articles.len()} articles · {live.notes.len()} notes · {live.file_count} files" }
                    small { class: "nv-muted", "Version {live.id.get(..12).unwrap_or(&live.id)}" }
                    a { href: "/", class: "nv-button nv-secondary", "View the site" }
                } else {
                    p { "Your site has no published edition yet." }
                }
                if !matching {
                    p { role: "alert", "Reload Studio to update the renderer." }
                } else if current.current.as_ref().is_some_and(|live| live.template != TEMPLATE) {
                    p { "A new layout is available. Update the layout to regenerate the live edition." }
                }
                div { class: "studio-actions",
                    Button { icon: Glyph::Upload, disabled: busy || pending.is_some() || !matching,
                        onclick: move |_| studio.start_publication(Some(PublishAction::Rebuild)),
                        if current.current.is_some() { "Update layout" } else { "Publish empty site" }
                    }
                }
                if let Some(job) = pending {
                    p { "A publication is waiting to be resumed." }
                    div { class: "studio-actions",
                        Button { variant: Variant::Secondary, disabled: busy || !matching, onclick: move |_| studio.start_publication(None), "Resume" }
                        Button { variant: Variant::Danger, disabled: busy,
                            onclick: move |_| {
                                let id = job.id.clone();
                                spawn(async move { cancel(studio, &id).await; });
                            }, "Cancel publication"
                        }
                    }
                }
            }
            section { class: "nv-card studio-card",
                h2 { "Release history" }
                if history.is_empty() { p { class: "nv-muted", "Previous editions appear after the next publish." } }
                for release in history {
                    div { class: "studio-release",
                        strong { "{release.id.get(..12).unwrap_or(&release.id)}" }
                        span { "{release.file_count} files" }
                        Button { variant: Variant::Quiet, disabled: inspecting(),
                            onclick: move |_| {
                                let id = release.id.clone();
                                inspecting.set(true);
                                spawn(async move {
                                    match api().historical_release(&id).await {
                                        Ok(version) => inspected.set(Some(version)),
                                        Err(error) => studio.error(error.to_string()),
                                    }
                                    inspecting.set(false);
                                });
                            },
                            "Inspect"
                        }
                    }
                }
                if let Some(release) = inspected.read().as_ref() {
                    h3 { "{release.source.site.title} · {release.summary.id.get(..12).unwrap_or(&release.summary.id)}" }
                    p { "{release.source.posts.len()} articles · {release.source.notes.len()} field notes" }
                    ul {
                        for article in release.source.posts.values() { li { "{article.title}" } }
                    }
                    Button { variant: Variant::Quiet, onclick: move |_| inspected.set(None), "Close history" }
                }
            }
        }
    }
}

async fn cancel(mut studio: Studio, id: &str) {
    let client = api();
    match client.cancel(&studio.session(), id).await {
        Ok(()) => {
            if let Ok(status) = client.publication().await {
                studio.publication.set(status);
            }
            studio.inform("Pending publication cancelled.");
        }
        Err(error) => studio.error(error.to_string()),
    }
}

#[component]
pub fn PublishingProgress() -> Element {
    let studio = use_context::<Studio>();
    let operation = studio.operation.read();
    if let Some(operation) = operation.as_ref() {
        let label = if operation.total == 0 {
            "Preparing publication…".into()
        } else {
            format!(
                "Verifying files · {} of {}",
                operation.done, operation.total
            )
        };
        rsx! {
            div { class: "studio-progress",
                Progress { label, value: (operation.total > 0).then_some(operation.done as u32), max: operation.total.max(1) as u32 }
            }
        }
    } else {
        rsx! {}
    }
}
