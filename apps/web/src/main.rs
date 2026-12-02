#[cfg(target_arch = "wasm32")]
fn main() {
    dioxus::launch(nuvora_studio::App);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("Build Studio with cargo xtask build.");
}
