//! The page that the window shows while no specification is open: a new one, one
//! that exists, or one of those opened lately (ADR-EDIT.WELCOME-01). The client
//! hands it to the web view itself. The editor's server, which has the page of
//! one specification, does not run meanwhile.

// IMP-DESKTOP.WELCOME-01: satisfy FDS-EDIT.WELCOME-01 partial: steps 2 and 3 and the invariants on the page's text and scripts; main.rs shows the page, and does what the user chooses there

use reqman_api::{Ask, Desktop};
use reqman_editor::text::escape_html;
use std::borrow::Cow;
use wry::http::Response;
use wry::http::header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE};

/// The scheme of the page's address, for which the web view asks the client.
pub const SCHEME: &str = "reqman";

/// Where the page stands. WebView2 knows no scheme of a program's own: there,
/// wry takes one of http for it, which reaches no network.
pub const ORIGIN: &str = if cfg!(windows) { "http://reqman.localhost" } else { "reqman://localhost" };

const PAGE: &str = include_str!("welcome.html");

/// What the page may load: its own style, and what the client answers below.
/// No script runs that stands in the page itself.
const POLICY: &str = "default-src 'none'; img-src 'self'; script-src 'self'; style-src 'unsafe-inline'";

/// What the client answers when the web view asks for `path`: the page, with
/// what it offers, or a file that the page loads.
pub fn answer(path: &str, offered: &Desktop) -> Response<Cow<'static, [u8]>> {
    let (status, kind, body) = match path {
        "/" => (200, "text/html; charset=utf-8", Cow::from(page(offered).into_bytes())),
        "/welcome.js" => (200, "text/javascript; charset=utf-8", Cow::from(&include_bytes!("welcome.js")[..])),
        "/icon.svg" => (200, "image/svg+xml", Cow::from(&include_bytes!("../../reqman-ui/assets/icon.svg")[..])),
        _ => (404, "text/plain; charset=utf-8", Cow::from(&b"Not found"[..])),
    };
    let mut response = Response::new(body);
    *response.status_mut() = status.try_into().expect("a status of HTTP");
    response.headers_mut().insert(CONTENT_TYPE, kind.try_into().expect("a type in ASCII"));
    response.headers_mut().insert(CONTENT_SECURITY_POLICY, POLICY.try_into().expect("a policy in ASCII"));
    response
}

/// The page, with the specifications opened lately under its two choices.
fn page(offered: &Desktop) -> String {
    let entries: String = offered
        .recent
        .iter()
        .map(|r| {
            let ask = serde_json::to_string(&Ask::Recent(r.path.clone())).unwrap_or_default();
            let [ask, title, path] = [&ask, &r.title, &r.path].map(|t| escape_html(t));
            format!("\n    <li><button value=\"{ask}\"><b>{title}</b> <span>{path}</span></button></li>")
        })
        .collect();
    let lately = if entries.is_empty() { entries } else { format!("<h2>Opened lately</h2>\n  <ul>{entries}\n  </ul>") };
    PAGE.replace("<!--opened lately-->", &lately)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqman_api::Recent;

    /// What each button of a page asks, as the browser reads it.
    fn asks(page: &str) -> Vec<Ask> {
        let values = page.split("<button value=\"").skip(1).map(|b| b.split('"').next().unwrap());
        let plain = |v: &str| {
            let v = v.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">");
            v.replace("&amp;", "&")
        };
        values.map(|v| serde_json::from_str(&plain(v)).unwrap()).collect()
    }

    // IMP-TEST.WELCOME-02: satisfy TC-EDIT.WELCOME-01 partial: of steps 1, 4 and 8 what stands on the page, without a window
    #[test]
    fn the_page_offers_both_at_once_in_the_words_of_the_menu() {
        let page = page(&Desktop::default());
        assert_eq!(asks(&page), [Ask::Start, Ask::Open]);
        assert!(!page.contains("Opened lately") && !page.contains("<!--"));
        // A test of the editor's page holds the help to the words of its menu.
        let help = include_str!("../../../docs/help/clients.md");
        for words in ["New specification…", "Open specification…"] {
            assert!(page.contains(&format!("<b>{words}</b>")) && help.contains(&format!("**{words}**")), "{words}");
        }
        assert!(help.contains("**Opened lately**"));
    }

    #[test]
    fn those_opened_lately_stand_below_as_they_are_written() {
        let plain = Recent { title: "A".into(), path: r"D:\specs\a\docs\a.tex".into() };
        let hostile = Recent { title: "<b>B</b> & \"C\"".into(), path: "/specs/\"><script>x</script>/b.tex".into() };
        let page = page(&Desktop { recent: vec![plain.clone(), hostile.clone()] });
        assert!(page.contains("<h2>Opened lately</h2>"));
        assert!(page.contains(r"<b>A</b> <span>D:\specs\a\docs\a.tex</span>"));
        assert!(page.contains("<b>&lt;b&gt;B&lt;/b&gt; &amp; &quot;C&quot;</b>"));
        assert_eq!(asks(&page), [Ask::Start, Ask::Open, Ask::Recent(plain.path), Ask::Recent(hostile.path)]);
        // The page's one script is the client's.
        assert_eq!(page.matches("<script").count(), 1);
        assert!(page.contains("<script src=\"/welcome.js\"></script>"));
    }

    #[test]
    fn the_client_answers_for_the_page_and_what_it_loads() {
        let kind = |path: &str| {
            let response = answer(path, &Desktop::default());
            let kind = response.headers()[CONTENT_TYPE].to_str().unwrap().to_string();
            (response.status().as_u16(), kind, !response.body().is_empty())
        };
        assert_eq!(kind("/"), (200, "text/html; charset=utf-8".to_string(), true));
        let loaded: Vec<&str> = PAGE.split(" src=\"").skip(1).map(|p| p.split('"').next().unwrap()).collect();
        assert_eq!(loaded, ["/icon.svg", "/welcome.js"]);
        assert!(loaded.iter().all(|path| kind(path).0 == 200 && kind(path).2));
        assert_eq!(kind("/welcome.html").0, 404);
        // Nothing that found its way into the page's text would run.
        let policy = answer("/", &Desktop::default()).headers()[CONTENT_SECURITY_POLICY].to_str().unwrap().to_string();
        assert!(policy.starts_with("default-src 'none';") && policy.contains("script-src 'self';"));
    }
}
