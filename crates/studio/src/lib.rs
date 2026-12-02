#[cfg(target_arch = "wasm32")]
mod studio;

#[cfg(target_arch = "wasm32")]
pub use studio::App;

pub const STARTUP: &str = include_str!("../assets/startup.js");

pub fn stylesheet() -> String {
    format!(
        "{}\n{}\n{}\n{}",
        nuvora_ui::Theme::default().css(),
        nuvora_ui::STYLESHEET,
        nuvora_render::reader_stylesheet(),
        include_str!("../assets/studio.css")
    )
}
