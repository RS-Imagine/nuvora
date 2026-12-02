// Dioxus Router 0.7.10 generates an unreachable fallback after a catch-all.
#![allow(unreachable_code)]

mod editor;
mod library;
mod notes;
mod platform;
mod publishing;
mod settings;

use dioxus::prelude::*;
use dioxus::router::{Link, Outlet, Routable, Router, use_route};
use nuvora_client::{Browser, Client, Error, Login, Session, Setup, Versioned};
use nuvora_core::{DraftChange, Drafts, Publication};
use nuvora_ui::{
    Avatar, Button, ErrorState, Glyph, Icon, Scaffold, Sidebar, Spinner, TextField, Toast, Variant,
};

use editor::{EditArticle, NewArticle};
use library::{Articles, MediaPage, Overview};
use notes::NotesPage;
use publishing::{Operation, PublicationPage, PublishingProgress};
use settings::{AccountPage, SettingsPage};

fn api() -> Client<Browser> {
    Client::new(Browser)
}

#[derive(Clone, PartialEq)]
enum Gate {
    Loading,
    SignedOut { initialized: bool },
    SignedIn(Session),
    Error(String),
}

#[derive(Clone)]
struct Notice {
    message: String,
    error: bool,
}

#[derive(Clone, Copy)]
struct Studio {
    gate: Signal<Gate>,
    drafts: Signal<Versioned<Drafts>>,
    publication: Signal<Publication>,
    operation: Signal<Option<Operation>>,
    notice: Signal<Option<Notice>>,
}

impl Studio {
    fn session(self) -> Session {
        match self.gate.peek().clone() {
            Gate::SignedIn(session) => session,
            _ => Session {
                email: String::new(),
                csrf: String::new(),
            },
        }
    }

    fn inform(mut self, message: impl Into<String>) {
        self.notice.set(Some(Notice {
            message: message.into(),
            error: false,
        }));
    }

    fn error(mut self, message: impl Into<String>) {
        self.notice.set(Some(Notice {
            message: message.into(),
            error: true,
        }));
    }

    async fn sign_out(mut self) {
        match api().logout(&self.session()).await {
            Ok(()) => self.gate.set(Gate::SignedOut { initialized: true }),
            Err(error) => self.error(error.to_string()),
        }
    }

    async fn edit(mut self, change: &DraftChange) -> Result<(), Error> {
        let etag = self.drafts.peek().etag.clone();
        let saved = api().change_drafts(&self.session(), &etag, change).await?;
        self.drafts.set(saved);
        Ok(())
    }
}

#[derive(Clone, PartialEq, Routable)]
enum Route {
    #[layout(StudioShell)]
    #[route("/studio/")]
    Overview {},
    #[route("/studio/articles/")]
    Articles {},
    #[route("/studio/write/")]
    NewArticle {},
    #[route("/studio/write/:slug/")]
    EditArticle { slug: String },
    #[route("/studio/notes/")]
    NotesPage {},
    #[route("/studio/media/")]
    MediaPage {},
    #[route("/studio/settings/")]
    SettingsPage {},
    #[route("/studio/account/")]
    AccountPage {},
    #[route("/studio/publishing/")]
    PublicationPage {},
    #[end_layout]
    #[route("/:..segments")]
    Unknown { segments: Vec<String> },
}

const NAVIGATION: [(Route, &str, &str, Glyph); 6] = [
    (Route::Overview {}, "Overview", "Overview", Glyph::Grid),
    (Route::Articles {}, "Articles", "Articles", Glyph::File),
    (Route::NotesPage {}, "Field notes", "Notes", Glyph::Note),
    (Route::MediaPage {}, "Images", "Images", Glyph::Image),
    (
        Route::PublicationPage {},
        "Publishing",
        "Publish",
        Glyph::Upload,
    ),
    (
        Route::SettingsPage {},
        "Settings",
        "Settings",
        Glyph::Sliders,
    ),
];

#[component]
pub fn App() -> Element {
    let mut gate = use_signal(|| Gate::Loading);
    use_future(move || async move {
        let client = api();
        let next = match client.session().await {
            Ok(session) => Gate::SignedIn(session),
            Err(error) if error.status() == Some(401) => match client.status().await {
                Ok(info) => Gate::SignedOut {
                    initialized: info.initialized,
                },
                Err(error) => Gate::Error(error.to_string()),
            },
            Err(error) => Gate::Error(error.to_string()),
        };
        gate.set(next);
    });
    match gate() {
        Gate::Loading => {
            rsx! { div { class: "studio-loading", role: "status", Spinner {} "Opening Studio…" } }
        }
        Gate::SignedOut { initialized } => rsx! { SignIn { initialized, gate } },
        Gate::SignedIn(_) => rsx! { LoadStudio { gate } },
        Gate::Error(detail) => rsx! {
            div { class: "studio-loading",
                ErrorState { title: "Studio is unavailable", detail,
                    actions: rsx! { a { class: "nv-button nv-secondary", href: "/studio/", "Try again" } }
                }
            }
        },
    }
}

#[component]
fn SignIn(initialized: bool, mut gate: Signal<Gate>) -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut secret = use_signal(String::new);
    let mut title = use_signal(|| "Nuvora".to_owned());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    rsx! {
        main { class: "studio-auth",
            section { class: "nv-card studio-auth-card",
                div { class: "studio-wordmark",
                    span { class: "studio-mark", Icon { glyph: Glyph::Pen, size: 21 } }
                    span { "Nuvora Studio" }
                }
                h1 { if initialized { "Welcome back" } else { "Set up Studio" } }
                if !initialized { p { class: "nv-muted", "Create the account for your writing space." } }
                form {
                    onsubmit: move |event| async move {
                        event.prevent_default();
                        if busy() { return; }
                        busy.set(true);
                        error.set(None);
                        let client = api();
                        let result = if initialized {
                            client.login(&Login { email: email(), password: password() }).await
                        } else {
                            client.setup(&secret(), &Setup { email: email(), password: password(), title: title() }).await
                        };
                        busy.set(false);
                        match result {
                            Ok(session) => {
                                password.set(String::new());
                                secret.set(String::new());
                                gate.set(Gate::SignedIn(session));
                            }
                            Err(failure) => error.set(Some(failure.to_string())),
                        }
                    },
                    if !initialized {
                        TextField { label: "Site name", required: true, value: title(), oninput: move |value| title.set(value) }
                        TextField { label: "Setup key", kind: "password", required: true, value: secret(), oninput: move |value| secret.set(value) }
                    }
                    TextField { label: "Email", kind: "email", required: true, value: email(), oninput: move |value| email.set(value), autocomplete: "username" }
                    TextField { label: "Password", kind: "password", required: true, value: password(), oninput: move |value| password.set(value),
                        autocomplete: if initialized { "current-password" } else { "new-password" }
                    }
                    if let Some(message) = error() { p { class: "nv-error", role: "alert", "{message}" } }
                    Button { kind: "submit", loading: busy(),
                        if initialized { "Sign in" } else { "Create account" }
                    }
                }
                a { href: "/", "Visit the public site" }
            }
        }
    }
}

#[component]
fn LoadStudio(gate: Signal<Gate>) -> Element {
    let mut load = use_resource(move || async move {
        let client = api();
        let drafts = client.drafts().await?;
        let publication = client.publication().await?;
        Ok::<_, Error>((drafts, publication))
    });
    match &*load.read() {
        None => {
            rsx! { div { class: "studio-loading", role: "status", Spinner {} "Loading your workspace…" } }
        }
        Some(Ok((drafts, publication))) => {
            rsx! { Workspace { gate, initial: drafts.clone(), status: publication.clone() } }
        }
        Some(Err(error)) => rsx! {
            div { class: "studio-loading",
                ErrorState { title: "Could not load the workspace", detail: error.to_string(),
                    actions: rsx! { Button { onclick: move |_| load.restart(), "Retry" } }
                }
            }
        },
    }
}

#[component]
fn Workspace(gate: Signal<Gate>, initial: Versioned<Drafts>, status: Publication) -> Element {
    let drafts = use_signal(|| initial);
    let publication = use_signal(|| status);
    let operation = use_signal(|| None);
    let notice = use_signal(|| None);
    use_context_provider(|| Studio {
        gate,
        drafts,
        publication,
        operation,
        notice,
    });
    let css = use_memo(move || nuvora_render::theme(&drafts.read().value.site).css());
    rsx! {
        style { "{css}" }
        Router::<Route> {}
    }
}

#[component]
fn StudioShell() -> Element {
    let studio = use_context::<Studio>();
    let session = studio.session();
    let site = studio.drafts.read().value.site.title.clone();
    let route = use_route::<Route>();
    let section = match &route {
        Route::NewArticle {} | Route::EditArticle { .. } => &Route::Articles {},
        current => current,
    };
    let selected = NAVIGATION.iter().position(|(to, _, _, _)| to == section);
    let current_kind = if section == &route {
        "page"
    } else {
        "location"
    };
    let nav_style = format!(
        "--studio-nav-count: {}; --studio-nav-index: {};",
        NAVIGATION.len(),
        selected.unwrap_or_default()
    );
    rsx! {
        a { class: "nv-skip", href: "#main-content", "Skip to content" }
        Scaffold { class: "studio-shell",
            navigation: rsx! {
                Sidebar {
                    div { class: "studio-sidebar-content",
                        Link { to: Route::Overview {}, class: "studio-wordmark",
                            span { class: "studio-mark", Icon { glyph: Glyph::Pen, size: 21 } }
                            span { "Nuvora" small { "Studio" } }
                        }
                        nav { class: "studio-nav", style: nav_style, aria_label: "Studio navigation",
                            "data-selected": selected.is_some().then_some("true"),
                            for (index, (to, label, compact_label, glyph)) in NAVIGATION.into_iter().enumerate() {
                                Link { key: "{label}", to, aria_label: label,
                                    aria_current: (selected == Some(index)).then_some(current_kind),
                                    Icon { glyph, size: 19 }
                                    span { class: "studio-nav-label", "{label}" }
                                    span { class: "studio-nav-compact", aria_hidden: "true", "{compact_label}" }
                                }
                            }
                        }
                        div { class: "studio-sidebar-footer",
                            Link { to: Route::AccountPage {}, class: "studio-account", Avatar { name: site.clone() }
                                div { strong { "{site}" } small { "Account" } }
                            }
                            Button { variant: Variant::Quiet, disabled: studio.operation.read().is_some(),
                                onclick: move |_| async move { studio.sign_out().await; }, "Sign out"
                            }
                        }
                    }
                }
            },
            div { class: "studio-view",
                header { class: "studio-topline",
                    span { class: "nv-muted", "{site}" }
                    a { href: "/", "View site" Icon { glyph: Glyph::ArrowUpRight, size: 17 } }
                }
                PublishingProgress {}
                if let Some(notice) = studio.notice.read().as_ref() {
                    if notice.error {
                        div { class: "studio-notice nv-error", role: "alert", "{notice.message}" }
                    } else {
                        Toast { message: notice.message.clone() }
                    }
                }
                div { class: "studio-route", Outlet::<Route> {} }
                span { class: "studio-account-hint nv-muted", "{session.email}" }
            }
        }
    }
}

#[component]
fn Unknown(segments: Vec<String>) -> Element {
    let _ = segments;
    rsx! {
        ErrorState { title: "Page not found", detail: "Choose a section in Studio to continue.",
            actions: rsx! { Link { to: Route::Overview {}, "Back to overview" } }
        }
    }
}
