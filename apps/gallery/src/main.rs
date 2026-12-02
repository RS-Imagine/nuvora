#[cfg(any(target_arch = "wasm32", feature = "desktop"))]
mod gallery;

#[cfg(feature = "desktop")]
fn main() {
    let window = dioxus::desktop::WindowBuilder::new()
        .with_title("Nuvora UI Gallery")
        .with_inner_size(dioxus::desktop::LogicalSize::new(1100.0, 820.0));
    dioxus::LaunchBuilder::desktop()
        .with_cfg(dioxus::desktop::Config::new().with_window(window))
        .launch(gallery::Gallery);
}

#[cfg(all(target_arch = "wasm32", not(feature = "desktop")))]
fn main() {
    dioxus::launch(gallery::Gallery);
}

#[cfg(not(any(target_arch = "wasm32", feature = "desktop")))]
fn main() {
    eprintln!(
        "Use cargo xtask ui or enable the desktop feature. The shared design stylesheet is {} bytes.",
        nuvora_ui::STYLESHEET.len()
    );
}
