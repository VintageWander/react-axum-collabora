use regex::Regex;
use reqwest::header::{HeaderMap, HeaderValue, ORIGIN};

pub fn new_http_client(url: &str) -> reqwest::Client {
    let mut headers = HeaderMap::new();
    headers.insert(
        ORIGIN,
        HeaderValue::from_str(url).expect("Failed to create origin header"),
    );

    reqwest::ClientBuilder::new()
        .redirect(reqwest::redirect::Policy::none())
        .default_headers(headers)
        .tls_built_in_root_certs(true)
        .build()
        .expect("HTTP Client failed to create")
}

pub fn extract_domain(url: &str) -> Option<String> {
    // ^https?:// - matches http:// or https:// at the start
    // (?:.*\.)? - non-capturing group for subdomains (any chars followed by dot), optional
    // ([^.:]+) - capturing group for the main domain (any chars except dot or colon)
    // \.[^.:]+? - matches the TLD (.com, .org, etc.)
    // (?::\d+)? - optional port number
    // (?:/.*)?$ - optional path and query parameters

    let domain_with_tld_re =
        Regex::new(r"^https?://(?:.*\.)?([^.:]+\.[^.:]+)(?::\d+)?(?:/.*)?$").unwrap();
    let localhost_re = Regex::new(r"^https?://(localhost)(?::\d+)?(?:/.*)?$").unwrap();

    localhost_re
        .captures(url)
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
        .or_else(|| {
            domain_with_tld_re
                .captures(url)
                .and_then(|caps| caps.get(1))
                .map(|m| m.as_str().to_string())
        })
}
