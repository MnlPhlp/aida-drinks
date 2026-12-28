//! Thin wrappers around the browser APIs the app needs.

use js_sys::{Array, Date, Object, Reflect};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, File, FilePropertyBag, HtmlAnchorElement, ShareData, Url};

use crate::route::Route;

fn window() -> web_sys::Window {
    web_sys::window().expect("runs in a browser")
}

pub fn now_ms() -> f64 {
    Date::now()
}

/// Local time with offset, e.g. 2027-01-01T20:15:00+01:00.
fn rfc3339(d: &Date) -> String {
    let offset = -d.get_timezone_offset() as i32;
    let sign = if offset < 0 { '-' } else { '+' };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date(),
        d.get_hours(),
        d.get_minutes(),
        d.get_seconds(),
        offset.abs() / 60,
        offset.abs() % 60
    )
}

pub fn now() -> String {
    rfc3339(&Date::new_0())
}

/// Turns the value of a datetime-local input into a timestamp. `None` if the field was cleared.
pub fn from_input(value: &str) -> Option<String> {
    let date = Date::new(&JsValue::from_str(value));
    (!date.get_time().is_nan()).then(|| rfc3339(&date))
}

/// "2027-01-01" to "Freitag, 1. Januar".
pub fn day_label(day: &str) -> String {
    let options = Object::new();
    for (key, value) in [("weekday", "long"), ("day", "numeric"), ("month", "long")] {
        let _ = Reflect::set(&options, &key.into(), &value.into());
    }
    // A bare date would be read as UTC and could show the day before.
    let date = Date::new(&JsValue::from_str(&format!("{day}T12:00:00")));
    date.to_locale_date_string("de-DE", &options).into()
}

pub fn route() -> Route {
    Route::parse(&window().location().hash().unwrap_or_default())
}

pub fn go(route: &Route) {
    let _ = window().location().set_hash(&route.hash());
}

pub fn back(steps: i32) {
    if let Ok(history) = window().history() {
        let _ = history.go_with_delta(-steps);
    }
}

pub fn reload() {
    let _ = window().location().reload();
}

pub fn on_route_change(mut callback: impl FnMut(Route) + 'static) {
    let listener = Closure::<dyn FnMut()>::new(move || callback(route()));
    let _ = window().add_event_listener_with_callback("hashchange", listener.as_ref().unchecked_ref());
    listener.forget(); // lives as long as the page
}

/// Resolves once every file is cached and the app can start without a network.
pub async fn install_offline() -> Result<(), JsValue> {
    let navigator = window().navigator();
    if !Reflect::has(&navigator, &"serviceWorker".into())? {
        return Err("no service worker support".into());
    }
    let workers = navigator.service_worker();
    JsFuture::from(workers.register("./sw.js")).await?;
    JsFuture::from(workers.ready()?).await?;
    Ok(())
}

/// Asks the browser not to evict our data when storage runs low.
pub async fn persist_storage() {
    if let Ok(promise) = window().navigator().storage().persist() {
        let _ = JsFuture::from(promise).await;
    }
}

/// Opens the share sheet, or downloads the files where sharing files is not possible.
/// Must be called straight from a click, browsers refuse it otherwise.
pub async fn share(files: &[(&str, String)]) -> Result<(), JsValue> {
    let list = Array::new();
    for (name, content) in files {
        let options = FilePropertyBag::new();
        options.set_type("text/csv");
        list.push(&File::new_with_str_sequence_and_options(&Array::of1(&content.into()), name, &options)?.into());
    }
    let navigator = window().navigator();
    if Reflect::has(&navigator, &"canShare".into())? {
        let data = ShareData::new();
        data.set_files(&list);
        if navigator.can_share_with_data(&data) {
            return match JsFuture::from(navigator.share_with_data(&data)).await {
                Err(e) if e.dyn_ref::<js_sys::Error>().is_some_and(|e| e.name() == "AbortError") => Ok(()),
                other => other.map(|_| ()),
            };
        }
    }
    files.iter().try_for_each(|(name, content)| download(name, content))
}

fn download(name: &str, content: &str) -> Result<(), JsValue> {
    let options = BlobPropertyBag::new();
    options.set_type("text/csv");
    let blob = Blob::new_with_str_sequence_and_options(&Array::of1(&content.into()), &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let document = window().document().expect("runs in a browser");
    let link: HtmlAnchorElement = document.create_element("a")?.unchecked_into();
    link.set_href(&url);
    link.set_download(name);
    link.click();
    Url::revoke_object_url(&url)
}
