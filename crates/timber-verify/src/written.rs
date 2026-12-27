//! A name and a text as a TOML file writes them, for the words that give a
//! person a line of a policy file to write.

/// `name` as a key of a TOML table's header writes it: bare where it can
/// be, and quoted otherwise.
pub fn key(name: &str) -> String {
    let bare = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
    if !name.is_empty() && name.chars().all(bare) {
        name.to_string()
    } else {
        text(name)
    }
}

/// `text` as a TOML basic string, each character that one cannot hold as it
/// is escaped: JSON's escapes are TOML's too, but for the delete character,
/// which JSON leaves as it is.
pub fn text(text: &str) -> String {
    serde_json::Value::from(text)
        .to_string()
        .replace('\u{7f}', "\\u007F")
}

/// `items` as a TOML array of strings.
pub fn list<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let items: Vec<String> = items.into_iter().map(text).collect();
    format!("[{}]", items.join(", "))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    proptest! {
        /// Whatever a name and a text hold, TOML reads back what was
        /// written.
        #[test]
        fn a_key_and_a_text_read_back(name in any::<String>(), held in any::<String>()) {
            let written = format!("[signers.{}]\nssh = {}\n", key(&name), text(&held));
            let read: toml::Table = written.parse().unwrap();
            prop_assert_eq!(read["signers"][&name]["ssh"].as_str(), Some(held.as_str()));
        }
    }

    #[test]
    fn a_name_is_bare_where_toml_lets_it_be() {
        for (name, written) in [
            ("studio", "studio"),
            ("mac-studio_2", "mac-studio_2"),
            ("mac studio", "\"mac studio\""),
            ("a.b", "\"a.b\""),
            ("", "\"\""),
        ] {
            assert_eq!(key(name), written);
        }
        assert_eq!(list(["a", "b\"c"]), "[\"a\", \"b\\\"c\"]");
    }
}
