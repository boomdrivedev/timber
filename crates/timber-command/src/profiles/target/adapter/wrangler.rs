//! The settings files that wrangler reads for a site, and the build commands in them.
//! A version's files are built and signed before it is deployed, so a deploy that
//! built would put out what nobody signed, by a command that sees the installation's
//! key (timber-ships-an-adapter-for-each-place-a-site-is-served,
//! timber-keeps-no-credential). wrangler runs `build.command` of its settings before
//! each deploy, at the top or in an environment, and has no option that stops it.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The names of a settings file, as wrangler looks for them.
const NAMES: [&str; 3] = ["wrangler.json", "wrangler.jsonc", "wrangler.toml"];

/// The file by which a build tool points wrangler to the settings that it made.
const REDIRECT: &str = ".wrangler/deploy/config.json";

/// That no settings file that wrangler would read in `folder` of `checkout` names a
/// build command; the words of the refusal otherwise. wrangler takes the first of
/// the names that the folder or one above it holds, past the checkout too, so a file
/// above the checkout, which is none of the version's, is refused as well.
pub fn builds_nothing(checkout: &Path, folder: &Path) -> Result<(), String> {
    let mut files: Vec<PathBuf> = NAMES
        .iter()
        .find_map(|name| nearest(folder, name))
        .into_iter()
        .collect();
    if let Some(redirect) = nearest(folder, REDIRECT) {
        let to = settings(checkout, &redirect)?;
        if let Some(to) = to.get("configPath").and_then(Value::as_str) {
            files.push(redirect.with_file_name(to));
        }
    }
    for file in files {
        if let Some(key) = build_in(&settings(checkout, &file)?) {
            return Err(format!(
                "{} names {key}, and a deploy builds nothing: the version's files are built and \
                 signed already. Remove it, build the site in the component's build task, and \
                 publish a version of that commit",
                shown(checkout, &file)
            ));
        }
    }
    Ok(())
}

/// The file `name` in `folder` or the nearest folder above it that holds one.
fn nearest(folder: &Path, name: &str) -> Option<PathBuf> {
    let mut at = folder.ancestors().map(|folder| folder.join(name));
    at.find(|file| file.is_file())
}

/// `file` by its path in the checkout.
fn shown(checkout: &Path, file: &Path) -> String {
    let own = file.strip_prefix(checkout).unwrap_or(file);
    own.display().to_string()
}

/// What `file` holds; the words of a refusal where it is none of the version's or
/// cannot be read.
fn settings(checkout: &Path, file: &Path) -> Result<Value, String> {
    let named = shown(checkout, file);
    let unread = |why: String| {
        format!("{named} could not be read, so nothing says that it names no build command: {why}")
    };
    let real = |path: &Path| path.canonicalize().map_err(|e| unread(e.to_string()));
    if !real(file)?.starts_with(real(checkout)?) {
        return Err(format!(
            "wrangler would read the settings in {}, which is no file of the version's: remove \
             it, or put a wrangler.json beside the site's package.json",
            file.display()
        ));
    }
    let text = fs::read_to_string(file).map_err(|e| unread(e.to_string()))?;
    let text = text.trim_start_matches('\u{feff}');
    if file.extension().is_some_and(|kind| kind == "toml") {
        let table: toml::Table = toml::from_str(text).map_err(|e| unread(e.to_string()))?;
        return serde_json::to_value(table).map_err(|e| unread(e.to_string()));
    }
    serde_json::from_str(&plain(text)).map_err(|e| unread(e.to_string()))
}

/// The key of the first build command that `settings` names, at the top or in an
/// environment.
fn build_in(settings: &Value) -> Option<String> {
    let names = |of: &Value| match of.pointer("/build/command") {
        None | Some(Value::Null) => false,
        Some(command) => command != "",
    };
    if names(settings) {
        return Some("build.command".into());
    }
    let environments = settings.get("env")?.as_object()?;
    let (name, _) = environments.iter().find(|(_, of)| names(of))?;
    Some(format!("env.{name}.build.command"))
}

/// `text`, JSON as wrangler reads it, with no comment and no comma before the end
/// of a list or an object.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // Where the last comma is in `out`, while nothing but space follows it.
    let mut comma = None;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let taken = match c {
            '"' => string_in(rest),
            '/' if rest.starts_with("//") => {
                rest = rest.find('\n').map_or("", |end| &rest[end..]);
                continue;
            }
            '/' if rest.starts_with("/*") => {
                rest = rest[2..].split_once("*/").map_or("", |(_, after)| after);
                out.push(' ');
                continue;
            }
            _ => c.len_utf8(),
        };
        match c {
            ',' => comma = Some(out.len()),
            ']' | '}' => {
                if let Some(at) = comma.take() {
                    out.remove(at);
                }
            }
            c if c.is_whitespace() => {}
            _ => comma = None,
        }
        out.push_str(&rest[..taken]);
        rest = &rest[taken..];
    }
    out
}

/// How long the string is that `text` begins with, its quotes among it.
fn string_in(text: &str) -> usize {
    let mut escaped = false;
    for (at, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return at + 1,
            _ => {}
        }
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is said of a checkout that holds `files`, for its folder `site`.
    fn of(files: &[(&str, &str)]) -> Result<(), String> {
        let at = tempfile::tempdir().unwrap();
        let checkout = at.path().join("checkout");
        fs::create_dir_all(checkout.join("site")).unwrap();
        for (file, text) in files {
            let file = checkout.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        builds_nothing(&checkout, &checkout.join("site"))
    }

    // Requirement: The cloudflare_workers adapter builds nothing

    #[test]
    fn a_build_command_is_refused_naming_its_file_and_its_key() {
        const TOP: &str =
            "{ // a build\n \"name\": \"a//b\", \"build\": { \"command\": \"bun run build\", }, }";
        const TOML: &str = "name = \"site\"\n[env.live.build]\ncommand = \"make\"\n";
        const REDIRECTED: [(&str, &str); 3] = [
            ("site/wrangler.jsonc", "{}"),
            (
                "site/.wrangler/deploy/config.json",
                "{ \"configPath\": \"../../made/wrangler.json\" }",
            ),
            ("site/made/wrangler.json", TOP),
        ];
        for (files, file, key) in [
            (
                &[("site/wrangler.jsonc", TOP)][..],
                "site/wrangler.jsonc",
                "build.command",
            ),
            (&[("wrangler.json", TOP)], "wrangler.json", "build.command"),
            (
                &[("site/wrangler.toml", TOML)],
                "site/wrangler.toml",
                "env.live.build.command",
            ),
            (&REDIRECTED, "made/wrangler.json", "build.command"),
        ] {
            let said = of(files).unwrap_err();
            let words = format!("{file} names {key}, and a deploy builds nothing");
            assert!(said.contains(&words), "{said}");
        }
    }

    #[test]
    fn settings_that_name_no_build_command_are_not_refused() {
        for text in [
            "{ /* \"build\": { \"command\": \"x\" } */ \"name\": \"site\", \"routes\": [1, 2,], }",
            "{ \"build\": { \"command\": \"\" }, \"vars\": { \"a\": \"\\\", }\" } }",
            "\u{feff}{ \"build\": { \"watch_dir\": \"src\" } }",
        ] {
            assert_eq!(of(&[("site/wrangler.jsonc", text)]), Ok(()), "{text}");
        }
        assert_eq!(of(&[]), Ok(()));
    }

    #[test]
    fn settings_that_cannot_be_read_are_refused_naming_the_file() {
        let said = of(&[("site/wrangler.json", "{ \"build\": ")]).unwrap_err();
        assert!(
            said.starts_with("site/wrangler.json could not be read"),
            "{said}"
        );
    }

    /// wrangler looks past the checkout, and finds the person's own file there.
    #[test]
    fn settings_above_the_checkout_are_none_of_the_versions() {
        let at = tempfile::tempdir().unwrap();
        let checkout = at.path().join("checkout");
        fs::create_dir_all(&checkout).unwrap();
        fs::write(at.path().join("wrangler.json"), "{}").unwrap();
        let said = builds_nothing(&checkout, &checkout).unwrap_err();
        assert!(said.contains("no file of the version's"), "{said}");
    }
}
