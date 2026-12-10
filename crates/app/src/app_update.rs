//! deadloader's own update check (54/70, 209): one request to GitHub at start, only when the user turned it on. It
//! tells that a newer release exists and where its page is; nothing is downloaded or installed (updating is manual).

use deadloader_net::{Client, Initiator, Purpose, Request};
use serde::Deserialize;

/// The only address this module asks. GitHub leaves pre-releases and drafts out of "latest".
pub const LATEST_RELEASE: &str = "https://api.github.com/repos/horexdev/deadloader/releases/latest";
/// Release pages are built from the version, never taken from the answer: the link shown to the user is ours.
const RELEASE_PAGE: &str = "https://github.com/horexdev/deadloader/releases/tag/v";
/// A release with a few assets is 10–30 KB of JSON.
const MAX_BODY: u64 = 512 * 1024;

/// A release newer than the running program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Newer {
    pub version: String,
    pub url: String,
}

/// Why the check gave no answer; for the log only, the user is not bothered with a failed background check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckError {
    Request(String),
    Status(u16),
    Body(String),
    /// The answer has no release tag of the form `v1.2.3`.
    Tag(String),
}

impl std::fmt::Display for CheckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Request(e) => write!(f, "the request failed: {e}"),
            Self::Status(status) => write!(f, "GitHub answered HTTP {status}"),
            Self::Body(e) => write!(f, "the answer could not be read: {e}"),
            Self::Tag(tag) => write!(f, "the release tag is not a version: {tag}"),
        }
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// `1.2.3` or `v1.2.3`, three numbers and nothing else.
fn version(text: &str) -> Option<[u64; 3]> {
    let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
    let mut out = [0u64; 3];
    for slot in &mut out {
        let part = parts.next()?;
        if part.is_empty() || part.len() > 9 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *slot = part.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

/// What GitHub's answer `body` means for a program of version `current`.
pub fn newer_than(current: &str, body: &[u8]) -> Result<Option<Newer>, CheckError> {
    let release: Release =
        serde_json::from_slice(body).map_err(|e| CheckError::Body(e.to_string()))?;
    let shown: String = release.tag_name.chars().take(40).collect();
    let latest = version(&release.tag_name).ok_or_else(|| CheckError::Tag(shown.clone()))?;
    let running = version(current).ok_or_else(|| CheckError::Tag(current.to_owned()))?;
    if latest <= running {
        return Ok(None);
    }
    let version = format!("{}.{}.{}", latest[0], latest[1], latest[2]);
    Ok(Some(Newer {
        url: format!("{RELEASE_PAGE}{version}"),
        version,
    }))
}

/// Asks GitHub once. The client refuses the request unless the update check is on (the allowlist) and logs it like
/// every other request.
pub fn check(client: &Client, current: &str) -> Result<Option<Newer>, CheckError> {
    let request = Request::new(Purpose::UpdateCheck, Initiator::Auto, LATEST_RELEASE)
        .header("Accept", "application/vnd.github+json");
    let response = client
        .get(&request)
        .map_err(|e| CheckError::Request(e.to_string()))?;
    if response.status != 200 {
        return Err(CheckError::Status(response.status));
    }
    let body = response
        .read_body(MAX_BODY)
        .map_err(|e| CheckError::Body(e.to_string()))?;
    newer_than(current, &body)
}

/// The check of one start: `None` when the user has not turned it on, or the catalog is off (local mode, 157).
pub fn at_start(
    settings: &deadloader_core::settings::Settings,
    client: &Client,
    current: &str,
) -> Option<Result<Option<Newer>, CheckError>> {
    (settings.app_update_check() == deadloader_core::settings::AppUpdateCheck::On)
        .then(|| check(client, current))
}

#[cfg(test)]
mod tests {
    use super::*;
    use deadloader_core::settings::Settings;
    use deadloader_net::Allowlist;
    use deadloader_net::transport::{HopRequest, HopResponse, Transport, TransportError};
    use std::sync::{Arc, Mutex};

    /// The address and the headers of one request.
    type Asked = (String, Vec<(String, String)>);

    /// Answers every request with one body and remembers what was asked.
    #[derive(Clone)]
    struct Canned {
        status: u16,
        body: &'static str,
        asked: Arc<Mutex<Vec<Asked>>>,
    }

    impl Canned {
        fn new(status: u16, body: &'static str) -> Self {
            Self {
                status,
                body,
                asked: Arc::default(),
            }
        }
    }

    impl Transport for Canned {
        fn send(&self, request: &HopRequest<'_>) -> Result<HopResponse, TransportError> {
            self.asked
                .lock()
                .expect("lock")
                .push((request.url.as_str().to_owned(), request.headers.to_vec()));
            Ok(HopResponse {
                status: self.status,
                headers: Vec::new(),
                body: Box::new(std::io::Cursor::new(self.body.as_bytes().to_vec())),
            })
        }
    }

    struct NoLog;

    impl deadloader_net::log::NetLog for NoLog {
        fn record(&self, _: &deadloader_net::log::HopRecord) {}
    }

    fn client(transport: Canned, enabled: bool) -> Client {
        let client = Client::new(
            transport,
            NoLog,
            deadloader_net::clock::SystemClock,
            Allowlist::new(),
        );
        client.update_allowlist(|list| list.set_update_check(enabled));
        client
    }

    #[test]
    fn a_newer_release_is_reported_with_our_own_link_to_its_page() {
        let body = br#"{ "tag_name": "v0.3.0", "html_url": "https://example.org/elsewhere" }"#;
        assert_eq!(
            newer_than("0.2.0", body),
            Ok(Some(Newer {
                version: "0.3.0".to_owned(),
                url: "https://github.com/horexdev/deadloader/releases/tag/v0.3.0".to_owned(),
            }))
        );
    }

    #[test]
    fn the_same_or_an_older_release_is_not_news() {
        assert_eq!(
            newer_than("0.2.0", br#"{ "tag_name": "v0.2.0" }"#),
            Ok(None)
        );
        assert_eq!(
            newer_than("0.2.0", br#"{ "tag_name": "v0.1.9" }"#),
            Ok(None)
        );
    }

    #[test]
    fn versions_are_compared_as_numbers_not_as_text() {
        let newer = newer_than("0.9.0", br#"{ "tag_name": "v0.10.0" }"#).expect("read");
        assert_eq!(newer.map(|n| n.version).as_deref(), Some("0.10.0"));
        assert_eq!(
            newer_than("0.10.0", br#"{ "tag_name": "v0.9.9" }"#),
            Ok(None)
        );
    }

    #[test]
    fn an_answer_without_a_plain_version_is_an_error_and_never_a_link() {
        for body in [
            &br#"{ "tag_name": "v1.0.0-rc.1" }"#[..],
            br#"{ "tag_name": "v1.0/../../x" }"#,
            br#"{ "tag_name": "latest" }"#,
            br#"{ "tag_name": "v1.2" }"#,
            br#"{ "tag_name": "v1.2.3.4" }"#,
            br#"{ "tag_name": "v1.2.99999999999999999999" }"#,
        ] {
            assert!(
                matches!(newer_than("0.2.0", body), Err(CheckError::Tag(_))),
                "{}",
                String::from_utf8_lossy(body)
            );
        }
        assert!(matches!(
            newer_than("0.2.0", b"<html>"),
            Err(CheckError::Body(_))
        ));
        assert!(matches!(
            newer_than("0.2.0", br#"{ "message": "Not Found" }"#),
            Err(CheckError::Body(_))
        ));
    }

    #[test]
    fn one_request_goes_to_githubs_api_when_the_check_is_on() {
        let transport = Canned::new(200, r#"{ "tag_name": "v9.0.0" }"#);
        let found = check(&client(transport.clone(), true), "0.2.0").expect("answered");
        assert_eq!(found.map(|n| n.version).as_deref(), Some("9.0.0"));

        let asked = transport.asked.lock().expect("lock");
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].0, LATEST_RELEASE);
        assert!(
            asked[0]
                .1
                .iter()
                .any(|(name, value)| name.eq_ignore_ascii_case("accept")
                    && value == "application/vnd.github+json")
        );
    }

    #[test]
    fn nothing_is_asked_while_the_check_is_off() {
        let transport = Canned::new(200, r#"{ "tag_name": "v9.0.0" }"#);
        let refused = check(&client(transport.clone(), false), "0.2.0");
        assert!(
            matches!(refused, Err(CheckError::Request(_))),
            "{refused:?}"
        );
        assert!(transport.asked.lock().expect("lock").is_empty());
    }

    #[test]
    fn the_start_asks_only_when_the_setting_is_on_and_the_catalog_is_too() {
        let transport = Canned::new(200, r#"{ "tag_name": "v9.0.0" }"#);
        let client = client(transport.clone(), true);

        let mut settings = Settings::default();
        assert!(
            at_start(&settings, &client, "0.2.0").is_none(),
            "off by default"
        );

        settings.catalog.enabled = true;
        settings.set_app_update_check(true).expect("catalog on");
        let found = at_start(&settings, &client, "0.2.0")
            .expect("asked")
            .expect("answered");
        assert_eq!(found.map(|n| n.version).as_deref(), Some("9.0.0"));

        // Local mode promises zero requests (157), whatever the file says.
        settings.catalog.enabled = false;
        settings.general.check_app_updates = true;
        assert!(at_start(&settings, &client, "0.2.0").is_none());
        assert_eq!(transport.asked.lock().expect("lock").len(), 1);
    }

    #[test]
    fn an_answer_that_is_not_200_is_an_error() {
        let transport = Canned::new(404, r#"{ "message": "Not Found" }"#);
        assert_eq!(
            check(&client(transport, true), "0.2.0"),
            Err(CheckError::Status(404))
        );
    }
}
