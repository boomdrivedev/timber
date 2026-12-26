//! The address of a tool's site, which an integration's `site` names and a
//! key is sent to: `https://` and a host alone.

/// The form that a site takes, as an answer that refuses one says it.
pub const SITE_FORM: &str = "site is https:// and a host alone, such as https://acme.atlassian.net";

/// The host of `site`, none where it is of another form than
/// [`SITE_FORM`]. An answer that refuses one names its key and that form,
/// and never the text, since a person may have written a key in it.
pub fn site_host(site: &str) -> Option<&str> {
    let host = site.strip_prefix("https://")?;
    let label = |label: &str| {
        (1..=63).contains(&label.len())
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    (host.len() <= 253 && host.split('.').all(label)).then_some(host)
}
