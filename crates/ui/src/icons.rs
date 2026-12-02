use dioxus::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Archive,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ArrowUpRight,
    Book,
    Check,
    ChevronDown,
    Close,
    File,
    Grid,
    Home,
    Image,
    Menu,
    Moon,
    Mountain,
    Note,
    Pen,
    Plus,
    Search,
    Settings,
    Sliders,
    Sun,
    Upload,
    User,
}

impl Glyph {
    pub fn path(self) -> &'static str {
        match self {
            Self::Archive => "M4 7h16v13H4z M3 4h18v3H3z M9 11h6",
            Self::ArrowDown => "M12 4v15m-6-6 6 6 6-6",
            Self::ArrowLeft => "M19 12H5m6-6-6 6 6 6",
            Self::ArrowRight => "M5 12h14m-6-6 6 6-6 6",
            Self::ArrowUpRight => "M6 18 18 6M9 6h9v9",
            Self::Book => "M12 19c-2-2-5-3-9-2V5c4-1 7 0 9 2 2-2 5-3 9-2v12c-4-1-7 0-9 2V7",
            Self::Check => "m5 12 4 4L19 6",
            Self::ChevronDown => "m7 10 5 5 5-5",
            Self::Close => "m6 6 12 12M18 6 6 18",
            Self::File => "M6 3h8l4 4v14H6z M14 3v5h4 M9 12h6m-6 4h6",
            Self::Grid => "M4 4h6v6H4z m10 0h6v6h-6z M4 14h6v6H4z m10 0h6v6h-6z",
            Self::Home => "m3 11 9-8 9 8M5 10v10h14V10M9 20v-6h6v6",
            Self::Image => "M3 5h18v14H3z m0 11 5-5 4 4 3-3 6 6M15 9h.01",
            Self::Menu => "M4 6h16M4 12h16M4 18h16",
            Self::Moon => "M20.7 14.2A9 9 0 0 1 9.8 3.3 9 9 0 1 0 20.7 14.2Z",
            Self::Mountain => "M3 18h18M5 15l4-8 4 6 3-3 4 5M12 20v-2",
            Self::Note => "M5 4h14v16H5z M8 8h8m-8 4h8m-8 4h4",
            Self::Pen => "m4 20 1-5L16 4l4 4L9 19z M14 6l4 4",
            Self::Plus => "M12 5v14M5 12h14",
            Self::Search => "M15.5 10a5.5 5.5 0 1 1-11 0 5.5 5.5 0 0 1 11 0ZM14 14l5 5",
            Self::Settings => "M12 8v8m-4-4h8M4 4h16v16H4z",
            Self::Sliders => "M4 7h16M4 17h16M9 4v6m6 4v6",
            Self::Sun => {
                "M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19m0-14-1.5 1.5m-11 11L5 19"
            }
            Self::Upload => "M12 16V4m-5 5 5-5 5 5M4 15v5h16v-5",
            Self::User => "M16 8a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM5 20a7 7 0 0 1 14 0",
        }
    }
}

#[component]
pub fn Icon(glyph: Glyph, #[props(default = 20)] size: u32) -> Element {
    rsx! {
        svg {
            width: "{size}", height: "{size}", view_box: "0 0 24 24", fill: "none",
            stroke: "currentColor", stroke_width: "1.65", stroke_linecap: "round",
            stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false",
            path { d: glyph.path() }
        }
    }
}
