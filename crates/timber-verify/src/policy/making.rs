//! What a definition of an adapter may say of a key that no definition of
//! timber's makes, and the refusal of all that makes or runs a thing in one
//! that timber does not ship: a host's and a repository's definition are held
//! to it alike, the first by the binary's reader and the second by the
//! policy's (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->
//!
//! ```toml
//! [adapters.fly.keys.FLY_API_TOKEN]
//! provider = "Fly.io"
//! rights = "Deploy, on one app"
//! page = "https://fly.io/dashboard/personal/tokens"
//! ```

use toml::{Table, Value};
use url::Url;

/// The keys by which a definition of timber's own makes a place, a key or a
/// sign-in, which no other definition names.
pub const DEFINITION_MAKING_KEYS: [&str; 2] = ["programs", "place"];

/// The keys that any definition's `keys.<variable>` may hold: the key's
/// provider, what it must be allowed, and the page that makes one.
pub const DEFINITION_KEY_KEYS: [&str; 3] = ["provider", "rights", "page"];

/// The keys that `keys.<variable>` holds in timber's own definition alone,
/// each of which makes or runs a thing.
pub const DEFINITION_KEY_MAKING_KEYS: [&str; 7] = [
    "consent", "env", "pass", "session", "accounts", "create", "try",
];

/// The one placeholder that a page may name: the key's name.
pub const PAGES_PLACEHOLDER: &str = "{{key_name}}";

/// Why a definition does not read: its table, as an answer names it, and
/// what follows the table, or the table and where it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub table: String,
    pub said: String,
}

/// What a definition says of the key that an installation hands in one
/// variable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyWords {
    /// The provider's name, as a person reads it.
    pub provider: String,
    /// What the key must be allowed, in the provider's words.
    pub rights: String,
    /// The provider's page that makes one with those rights filled in.
    pub page: Option<String>,
}

const TIMBERS_ALONE: &str =
    "and only a definition that timber ships makes a place, a key or a sign-in";

/// The header of the table that says how to get the key of `variable`.
pub fn key_table(adapter: &str, variable: &str) -> String {
    format!("[adapters.{adapter}.keys.{variable}]")
}

/// That `definition`, the adapter `adapter`'s, written by a host or a
/// repository, says of keys what one may and names nothing that makes a
/// thing.
pub fn makes_nothing(adapter: &str, definition: &Table) -> Result<(), Unread> {
    let own = |key: &&&str| definition.contains_key(**key);
    if let Some(key) = DEFINITION_MAKING_KEYS.iter().find(own) {
        return Err(Unread {
            table: format!("[adapters.{adapter}]"),
            said: format!("names {key}, {TIMBERS_ALONE}"),
        });
    }
    for (variable, key) in key_tables(adapter, definition)? {
        let table = key_table(adapter, variable);
        if let Some(makes) = key
            .keys()
            .find(|key| DEFINITION_KEY_MAKING_KEYS.contains(&key.as_str()))
        {
            return Err(Unread {
                table,
                said: format!(
                    "names {makes}, {TIMBERS_ALONE}: here it holds provider, rights and page"
                ),
            });
        }
        if let Some(other) = key
            .keys()
            .find(|key| !DEFINITION_KEY_KEYS.contains(&key.as_str()))
        {
            return Err(Unread {
                table,
                said: format!(
                    "names {other}, and it holds provider, rights and page, {TIMBERS_ALONE}"
                ),
            });
        }
        key_words(adapter, variable, key)?;
    }
    Ok(())
}

/// Each table of `definition`'s `keys`, by its variable.
pub fn key_tables<'d>(
    adapter: &str,
    definition: &'d Table,
) -> Result<Vec<(&'d String, &'d Table)>, Unread> {
    const HOLDS: &str = "keys holds a table for each variable that a key is handed in";
    let table = || format!("[adapters.{adapter}]");
    let Some(keys) = definition.get("keys") else {
        return Ok(Vec::new());
    };
    let keys = keys.as_table().ok_or_else(|| Unread {
        table: table(),
        said: format!("names keys, which is no table: {HOLDS}"),
    })?;
    keys.iter()
        .map(|(variable, key)| {
            let key = key.as_table().ok_or_else(|| Unread {
                table: table(),
                said: format!("names keys.{variable}, which is no table: {HOLDS}"),
            })?;
            Ok((variable, key))
        })
        .collect()
}

/// What `key`, the table of `variable`, says of the key: its provider and its
/// rights, each required, and its page.
pub fn key_words(adapter: &str, variable: &str, key: &Table) -> Result<KeyWords, Unread> {
    let no = |said: String| Unread {
        table: key_table(adapter, variable),
        said,
    };
    let required = |name: &str, what: &str| {
        let value = key
            .get(name)
            .ok_or_else(|| no(format!("names no {name}, and {name} is {what}")))?;
        line(value).ok_or_else(|| {
            no(format!(
                "names {name}, which is no text of one line: {name} is {what}"
            ))
        })
    };
    let provider = required("provider", "the provider's name, as a person reads it")?;
    let rights = required("rights", "what the key must be allowed")?;
    let page = key
        .get("page")
        .map(|page| {
            line(page).filter(|page| is_page(page)).ok_or_else(|| {
                no(format!(
                    "names page, and page is an https address with a host, no user and no password, which may name {PAGES_PLACEHOLDER} alone after its host"
                ))
            })
        })
        .transpose()?;
    Ok(KeyWords {
        provider,
        rights,
        page,
    })
}

/// `value` where it is text of one line, since a terminal shows it.
fn line(value: &Value) -> Option<String> {
    let text = value.as_str()?;
    let shown = !text.trim().is_empty() && !text.chars().any(char::is_control);
    shown.then(|| text.to_string())
}

/// Whether `page` is an address that a person can be shown to make a key at.
fn is_page(page: &str) -> bool {
    let Some(rest) = page.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#', '\\']).next().unwrap_or_default();
    let filled = page.replace(PAGES_PLACEHOLDER, "key");
    let whole = !host.is_empty()
        && !host.contains(['{', '}', '@'])
        && !filled.contains(['{', '}'])
        && !filled.contains(char::is_whitespace);
    whole
        && Url::parse(&filled).is_ok_and(|url| {
            url.has_host() && url.username().is_empty() && url.password().is_none()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_an_https_address_that_names_the_key_alone() {
        for page in [
            "https://fly.io/dashboard/personal/tokens",
            "https://dash.example.com/?to=/:account/tokens&k=%5B%7D&name={{key_name}}",
        ] {
            assert!(is_page(page), "{page}");
        }
        for page in [
            "http://fly.io/tokens",
            "https:///tokens",
            "https://me@fly.io/tokens",
            "https://me:it@fly.io/tokens",
            "https://{{key_name}}.fly.io/tokens",
            "https://fly.io/{{account}}",
            "https://fly.io/{{key_name",
            "https://fly.io/a b",
            "javascript:alert(1)",
            "",
        ] {
            assert!(!is_page(page), "{page}");
        }
    }

    #[test]
    fn a_definitions_words_hold_no_control_of_a_terminal() {
        let key: Table = toml::from_str("provider = \"a\\u001b[2J\"\nrights = \"b\"").unwrap();
        let unread = key_words("fly", "TOKEN", &key).unwrap_err();
        assert_eq!(unread.table, "[adapters.fly.keys.TOKEN]");
        assert!(unread.said.contains("provider"), "{}", unread.said);
    }
}
