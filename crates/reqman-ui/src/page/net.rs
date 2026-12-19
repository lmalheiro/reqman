//! Talks to the editor's server.

use reqman_api::{HEADER, Refusal};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::cell::RefCell;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

thread_local! {
    /// What each request shows to the server: the key in the address that
    /// the editor's program printed.
    static KEY: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Why a request came to nothing.
#[derive(Clone, Debug)]
pub enum Failure {
    /// The server answered, and refused.
    Refused(Refusal),
    /// No server answered.
    Away,
}

impl Failure {
    pub fn message(&self) -> String {
        match self {
            Failure::Refused(r) => r.message.clone(),
            Failure::Away => "The editor's program does not answer. Is it still running?".to_string(),
        }
    }
}

impl From<JsValue> for Failure {
    fn from(_: JsValue) -> Failure {
        Failure::Away
    }
}

/// Takes the key from the address, and leaves the address without it. The
/// tab keeps it, so that the page can be loaded again.
pub fn take_key() {
    const KEPT: &str = "reqman-key";
    let window = leptos::prelude::window();
    let location = window.location();
    let kept = window.session_storage().ok().flatten();
    let query = location.search().unwrap_or_default();
    let given = query.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("key=")).map(str::to_string);
    if let Some(key) = &given {
        if let Some(s) = &kept {
            let _ = s.set_item(KEPT, key);
        }
        let address = format!("/{}", location.hash().unwrap_or_default());
        if let Ok(h) = window.history() {
            let _ = h.replace_state_with_url(&JsValue::NULL, "", Some(&address));
        }
    }
    let key = given.or_else(|| kept.and_then(|s| s.get_item(KEPT).ok().flatten())).unwrap_or_default();
    KEY.set(key);
}

pub async fn get<T: DeserializeOwned>(path: &str) -> Result<T, Failure> {
    call("GET", path, None).await
}

pub async fn post<B: Serialize, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, Failure> {
    let body = serde_json::to_string(body).map_err(|e| refused(e.to_string()))?;
    call("POST", path, Some(body)).await
}

fn refused(message: String) -> Failure {
    Failure::Refused(Refusal { message, current: None })
}

async fn call<T: DeserializeOwned>(method: &str, path: &str, body: Option<String>) -> Result<T, Failure> {
    let headers = web_sys::Headers::new()?;
    headers.set(HEADER, &KEY.with_borrow(Clone::clone))?;
    let init = web_sys::RequestInit::new();
    init.set_method(method);
    init.set_headers(&headers);
    if let Some(b) = &body {
        init.set_body(&JsValue::from_str(b));
    }
    let sent = leptos::prelude::window().fetch_with_str_and_init(&format!("/api/{path}"), &init);
    let response: web_sys::Response = JsFuture::from(sent).await?.unchecked_into();
    let text = JsFuture::from(response.text()?).await?.as_string().unwrap_or_default();
    if response.ok() {
        return serde_json::from_str(&text)
            .map_err(|e| refused(format!("an answer that this page does not know: {e}")));
    }
    Err(match serde_json::from_str(&text) {
        Ok(r) => Failure::Refused(r),
        Err(_) => refused(format!("the server answered {}", response.status())),
    })
}
