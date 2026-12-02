use wasm_bindgen::JsCast;
use web_sys::js_sys::{Array, Date, Uint8Array};

pub fn today() -> String {
    iso_date().get(..10).unwrap_or_default().to_owned()
}

pub fn now_minute() -> String {
    iso_date().get(..16).unwrap_or_default().replace('T', " ")
}

fn iso_date() -> String {
    Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_default()
}

pub fn preference(name: &str) -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(&format!("nuvora.studio.{name}"))
        .ok()?
}

pub fn set_preference(name: &str, value: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Ok(Some(storage)) = window.local_storage() {
        let _ = storage.set_item(&format!("nuvora.studio.{name}"), value);
    }
    if let Some(root) = window
        .document()
        .and_then(|document| document.document_element())
    {
        let key = if name == "mode" {
            "data-theme"
        } else {
            "data-transparency"
        };
        let _ = root.set_attribute(key, value);
    }
}

pub fn download(bytes: &[u8]) -> Result<(), &'static str> {
    let error = "Could not save the backup file.";
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or(error)?;
    let part = Uint8Array::from(bytes);
    let blob = web_sys::Blob::new_with_u8_array_sequence(&Array::of1(&part)).map_err(|_| error)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|_| error)?;
    let anchor = document
        .create_element("a")
        .map_err(|_| error)?
        .dyn_into::<web_sys::HtmlAnchorElement>()
        .map_err(|_| error)?;
    anchor.set_href(&url);
    anchor.set_download("nuvora-backup.json");
    let body = document.body().ok_or(error)?;
    body.append_child(&anchor).map_err(|_| error)?;
    anchor.click();
    anchor.remove();
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(())
}
