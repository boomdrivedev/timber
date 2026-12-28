//! The policy file as it is written, for a person who is asked before a
//! version is put live: its text, and one installation's tables with those
//! of the channel it follows.

use timber_seams::{ChannelId, InstallationName, SeamResult};

use super::Parsed;

impl Parsed {
    /// The file's text, none where the tree holds no file.
    pub fn written(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// The table of `installation`, or of the integration whose releases it
    /// is, and then the table of `channel`, which it follows, each whole and
    /// each of its keys as the file gives it, every table under its full
    /// name. A table that the file does not write is left out, as that of a
    /// channel that timber gives.
    pub fn written_for(
        &self,
        channel: &ChannelId,
        installation: &InstallationName,
    ) -> SeamResult<String> {
        let top: toml::Table = toml::from_str(self.written().unwrap_or_default())
            .map_err(|e| self.unreadable(e.to_string()))?;
        let component = channel.component.as_ref().map(|c| c.as_str());
        let named = |kind: &str, name: &str| {
            let own = self
                .read
                .as_ref()
                .is_some_and(|r| r.file.component.iter().any(|c| c.name.as_str() == name));
            let within = component.map(|component| vec![kind, component, name]);
            let alone = (!own).then(|| vec![kind, name]);
            let paths = within.into_iter().chain(alone);
            paths
                .filter_map(|path| Some((owned(&path), at(&top, &path)?)))
                .next()
        };
        let mut written = String::new();
        let installed = named("installations", installation.as_str()).or_else(|| {
            let path = ["integrations", installation.as_str()];
            Some((owned(&path), at(&top, &path)?))
        });
        let followed = named("channels", channel.name.as_str());
        for (path, table) in installed.into_iter().chain(followed) {
            write(&path, table, true, &mut written);
        }
        Ok(written)
    }
}

fn owned(path: &[&str]) -> Vec<String> {
    path.iter().map(ToString::to_string).collect()
}

/// The table at `path` beneath `top`, none where there is none.
fn at<'t>(top: &'t toml::Table, path: &[&str]) -> Option<&'t toml::Table> {
    path.iter()
        .try_fold(top, |table, name| table.get(*name)?.as_table())
}

/// `table` written under its name `path`, a line for each of its keys and
/// then each table beneath it. A table that holds tables alone has no line
/// of its own but where it is the `first`.
fn write(path: &[String], table: &toml::Table, first: bool, out: &mut String) {
    let (tables, keys): (Vec<_>, Vec<_>) = table.iter().partition(|(_, value)| value.is_table());
    if first || !keys.is_empty() || tables.is_empty() {
        let name: Vec<String> = path.iter().map(|name| key(name)).collect();
        out.push_str(&format!("[{}]\n", name.join(".")));
    }
    for (name, value) in keys {
        out.push_str(&format!("{} = {value}\n", key(name)));
    }
    for (name, value) in tables {
        if let Some(table) = value.as_table() {
            let mut path = path.to_vec();
            path.push(name.clone());
            write(&path, table, false, out);
        }
    }
}

/// `name` as a key is written: bare where it can be, and quoted otherwise.
fn key(name: &str) -> String {
    let bare = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if !name.is_empty() && name.chars().all(bare) {
        return name.to_string();
    }
    toml::Value::String(name.to_string()).to_string()
}
