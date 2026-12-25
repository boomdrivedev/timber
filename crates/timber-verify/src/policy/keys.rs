//! The keys that timber knows in each table of the policy file, and the one
//! walk that holds a file to them
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused): it
//! gives each key that timber does not know, with the closest key of the
//! same table where one is close, and leaves the file without them. A key
//! that timber knew by another name is found too, with the name it has now
//! and the value to write, and the file is left with it under that name, so
//! every reader after the walk knows the new name alone
//! (timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it).
//!
//! A name that the writer chooses is never judged: a channel's, an
//! installation's, a component's, a signer's, a root's, an output's, an
//! adapter's, and in an adapter's definition a setting's, a variable's and
//! a role's. Nor is what an installation writes under `target`, which its
//! adapter reads, nor a value of a form that the table's reader refuses,
//! nor a table under `[channels]` or `[installations]` that [`tables`]
//! refuses.
//!
//! [`tables`]: super::tables

use std::fmt;

use timber_seams::{ComponentName, Revision, UnknownKey};
use toml::{Table, Value};

use super::{table_name, TABLE_OF_BEFORE, TRUSTED_ROOT};

/// The keys of one table: those that timber reads, in the order that an
/// answer lists them; those that it reads only to refuse them in words of
/// their own; those that have another name now, whose new name `read`
/// holds; those that only a channel's table names; and those of settings
/// planned and not read yet, which the change that reads one moves to
/// `read`.
pub(super) struct Keys {
    read: &'static [&'static str],
    refused: &'static [&'static str],
    renamed: &'static [Renamed],
    /// Those that a channel's table alone names, each with the words that
    /// say so. One that `refused` holds too is left for the table's reader
    /// to refuse at an older revision, as the timber of that revision did;
    /// any other is left out there, as a key that it did not know.
    channels_alone: &'static [(&'static str, &'static str)],
    not_yet: &'static [&'static str],
    /// What an answer that lists the keys says after them.
    also: &'static str,
}

/// A key by the name it had, the name it has now, and how its value is
/// written anew.
struct Renamed {
    was: &'static str,
    now: &'static str,
    /// The old value as the new key holds it, and none where it had no
    /// meaning: the key then stays, holding the words that refuse it, for
    /// its table's reader to refuse.
    anew: fn(&Value) -> Option<Value>,
    /// What the new key takes, for a value that is no text to write.
    takes: &'static str,
}

impl Keys {
    const fn of(read: &'static [&'static str]) -> Keys {
        Keys {
            read,
            refused: &[],
            renamed: &[],
            channels_alone: &[],
            not_yet: &[],
            also: "",
        }
    }

    /// Whether timber reads `key` in this table, if only to refuse it or to
    /// name the key that it is now.
    pub(super) fn knows(&self, key: &str) -> bool {
        self.read.contains(&key)
            || self.refused.contains(&key)
            || self.renamed.iter().any(|renamed| renamed.was == key)
    }

    /// The key of this table closest to `key` by the edits between them,
    /// at most a third of `key`'s length and one at least; the first in
    /// the list of two as close; and none for a setting not read yet.
    fn closest(&self, key: &str) -> Option<&'static str> {
        if self.not_yet.contains(&key) {
            return None;
        }
        let most = (key.chars().count() / 3).max(1);
        self.read
            .iter()
            .map(|known| (strsim::osa_distance(key, known), *known))
            .filter(|(edits, _)| *edits <= most)
            .min_by_key(|(edits, _)| *edits)
            .map(|(_, known)| known)
    }
}

const TOP: Keys = Keys {
    read: &[
        "signers",
        "roots",
        "acceptance",
        "layout",
        "upstream",
        "cache",
        "channels",
        "installations",
        "component",
        "outputs",
        "version",
        "projections",
        "build",
        "adapters",
        "workflow",
        "secrets",
    ],
    refused: &[TABLE_OF_BEFORE],
    renamed: &[],
    channels_alone: &[],
    not_yet: &["integrations"],
    also: "",
};

/// The keys by which a signer's profile verifies it.
const VERIFIERS: [&str; 4] = ["ssh", "workflow", "passkey", "kms"];

const SIGNER: Keys = Keys::of(&[
    "ssh",
    "workflow",
    "passkey",
    "kms",
    "kinds",
    "checks",
    "installations",
]);

const ROOT: Keys = Keys::of(&[TRUSTED_ROOT]);

/// `[acceptance]` and `[layout]`.
const AUDIENCE: Keys = Keys {
    read: &["require"],
    refused: &["bound_to"],
    renamed: &[],
    channels_alone: &[
        ("promotes_from", "only a channel promotes from another"),
        ("bound_to", "only a channel is bound to another"),
    ],
    not_yet: &[],
    also: "",
};

const UPSTREAM: Keys = Keys::of(&["require"]);

/// An entry of a `require`.
const ENTRY: Keys = Keys::of(&[
    "kind",
    "check",
    "installation",
    "suite",
    "soak_time",
    "signers",
]);

const CACHE: Keys = Keys {
    read: &["expire_after"],
    refused: &[],
    renamed: &[Renamed {
        was: "keep_days",
        now: "expire_after",
        anew: |value| {
            let days = u32::try_from(value.as_integer()?).ok()?;
            Some(Value::String(format!("{days}d")))
        },
        takes: "a whole number and one unit such as \"30d\"",
    }],
    channels_alone: &[],
    not_yet: &[],
    also: "",
};

/// A channel's keys, which also mark a table as a channel's own.
/// `followers_see` is no given's: a fragment knows no repository's
/// installations. `branches` marks a channel pattern's table, and is
/// refused on any other (each-bolt-moves-an-alpha-channel-of-its-own).
pub(super) const CHANNEL: Keys = Keys {
    read: &[
        "require",
        "policy",
        "promotes_from",
        "prereleases",
        "approvers",
        "followers_see",
        "branches",
    ],
    refused: &["on_each_publish", "held", "on"],
    renamed: &[Renamed {
        was: "bound_to",
        now: "promotes_from",
        anew: |value| value.is_str().then(|| value.clone()),
        takes: "the name of a channel",
    }],
    channels_alone: &[],
    not_yet: &["approvals"],
    also: "",
};

/// An installation's keys, which also mark a table as an installation's
/// own, by which [`installation_tables`] tells it from a component's.
///
/// [`installation_tables`]: super::installation_tables
pub(super) const INSTALLATION: Keys = Keys {
    read: &[
        "channel",
        "policy",
        "after",
        "target",
        "runs",
        "setup",
        "address",
        "agents",
        "approvers",
        "require",
        "soak_time",
    ],
    refused: &[],
    renamed: &[],
    channels_alone: &[],
    not_yet: &["approvals"],
    also: ", and a target's own settings sit in the target's table",
};

const RUNS: Keys = Keys::of(&["ci", "kind", "schedule"]);

const AGENTS: Keys = Keys {
    read: &["policy", "approvers", "access"],
    refused: &["require"],
    renamed: &[],
    channels_alone: &[],
    not_yet: &["approvals"],
    also: "",
};

const COMPONENT: Keys = Keys::of(&["name", "outputs", "paths", "prefix", "projections"]);

const PROJECTION: Keys = Keys::of(&["ecosystem"]);

const VERSION: Keys = Keys::of(&[
    "prefix",
    "initial",
    "prerelease",
    "features_always_bump_minor",
    "breaking_always_bump_major",
]);

const BUILD: Keys = Keys::of(&["outputs"]);

const OUTPUT: Keys = Keys::of(&["task"]);

const WORKFLOW: Keys = Keys::of(&["action"]);

const SECRETS: Keys = Keys::of(&["store", "sign_in"]);

/// The keys an adapter's definition holds, wherever it is written.
pub const DEFINITION_KEYS: [&str; 12] = [
    "settings",
    "credentials",
    "credential",
    "drop",
    "env",
    "at_revision",
    "folder",
    "apply",
    "asking",
    "read",
    "code",
    "runs",
];

/// The keys a definition's `read` holds.
pub const DEFINITION_READ_KEYS: [&str; 3] = ["run", "index", "at"];

/// The keys a definition's `asking` holds.
pub const DEFINITION_ASKING_KEYS: [&str; 2] = ["terminal", "job"];

/// The keys a definition's setting holds.
pub const DEFINITION_SETTING_KEYS: [&str; 2] = ["type", "default"];

const DEFINITION: Keys = Keys::of(&DEFINITION_KEYS);
const DEFINITION_READ: Keys = Keys::of(&DEFINITION_READ_KEYS);
const DEFINITION_ASKING: Keys = Keys::of(&DEFINITION_ASKING_KEYS);
const DEFINITION_SETTING: Keys = Keys::of(&DEFINITION_SETTING_KEYS);

/// How a key of the file's top level is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Written {
    Key,
    Table,
    Tables,
}

impl Written {
    fn of(value: &Value) -> Written {
        match value {
            Value::Table(_) => Written::Table,
            Value::Array(all) if !all.is_empty() && all.iter().all(Value::is_table) => {
                Written::Tables
            }
            _ => Written::Key,
        }
    }

    fn name(self, key: &str) -> String {
        match self {
            Written::Key => key.to_string(),
            Written::Table => format!("[{key}]"),
            Written::Tables => format!("[[{key}]]"),
        }
    }
}

/// A key that timber does not know: its table as an answer names it, none
/// at the file's top level, and the closest key where one is close. It
/// reads as the words of its refusal, which say what to write.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Unknown {
    table: Option<String>,
    key: String,
    instead: Option<&'static str>,
    written: Written,
    not_yet: bool,
    /// The words that say so, where only a channel's table names the key.
    channels_alone: Option<&'static str>,
    holds: &'static [&'static str],
    also: &'static str,
}

impl Unknown {
    /// The key `key` of `table`, which `at` names and `keys` holds to its
    /// keys.
    fn of(at: Option<&str>, keys: &Keys, table: &Table, key: &str) -> Unknown {
        let alone = keys.channels_alone.iter().find(|(name, _)| *name == key);
        Unknown {
            table: at.map(str::to_string),
            key: key.to_string(),
            // A new name beside the old one is one that `keys` reads, and
            // close to nothing but itself.
            instead: keys.closest(key).filter(|instead| *instead != key),
            written: table.get(key).map_or(Written::Key, Written::of),
            not_yet: keys.not_yet.contains(&key),
            channels_alone: alone.map(|(_, only)| *only),
            holds: keys.read,
            also: keys.also,
        }
    }

    /// The key as the policy seam answers it of `revision`.
    pub(super) fn at(&self, revision: &Revision) -> UnknownKey {
        UnknownKey {
            revision: revision.clone(),
            table: self.table.clone(),
            key: self.key.clone(),
            instead: self.instead.map(str::to_string),
        }
    }
}

impl fmt::Display for Unknown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const NOT_YET: &str = "a setting that this timber does not know yet: remove it until the timber that runs reads it";
        let (within, key) = match &self.table {
            Some(table) => (table.as_str(), self.key.clone()),
            None => ("the file", self.written.name(&self.key)),
        };
        if self.not_yet {
            return match &self.table {
                Some(table) => write!(f, "{table} names {key}, {NOT_YET}"),
                None => write!(f, "{key} is {NOT_YET}"),
            };
        }
        if let Some(only) = self.channels_alone {
            return write!(f, "{within} names {key}, and {only}");
        }
        write!(f, "{within} names {key}, which timber does not know: ")?;
        match self.instead {
            Some(instead) => {
                let instead = match &self.table {
                    Some(_) => instead.to_string(),
                    None => self.written.name(instead),
                };
                write!(f, "write {instead} in its place")
            }
            None => write!(f, "{within} holds {}{}", joined(self.holds), self.also),
        }
    }
}

/// A key written by the name it had, in the table `table`. It reads as the
/// words of its refusal, which say what to write.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct OldName {
    table: String,
    was: &'static str,
    now: &'static str,
    write: Write,
}

/// What a person writes for a key by the name it had.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Write {
    /// The new key with this text, as the file writes it.
    Text(String),
    /// The new key, which takes this: the old value says nothing to write.
    Taking(&'static str),
    /// Nothing, since the table names the new key too: that one, which a
    /// timber that read the old name did not know.
    Nothing(Unknown),
}

impl fmt::Display for OldName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let OldName {
            table,
            was,
            now,
            write,
        } = self;
        write!(f, "{table} names {was}, which is {now} now: ")?;
        match write {
            Write::Text(text) => write!(f, "write {now} = {text} in its place"),
            Write::Taking(takes) => write!(f, "write {now} in its place, {takes}"),
            Write::Nothing(_) => write!(f, "remove it, since the table names {now} too"),
        }
    }
}

/// A key that the walk finds: a policy in force is refused for each kind,
/// in its words.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Found {
    Unknown(Unknown),
    OldName(OldName),
    /// A key that only a channel's table names, left where it is for its
    /// table's reader to refuse in the same words.
    Refused(Unknown),
}

impl Found {
    /// The key that the file is left without, where there is one: a key
    /// that timber does not know, or the new name of a key that the table
    /// names by the old one too.
    pub(super) fn left_out(&self) -> Option<&Unknown> {
        match self {
            Found::Unknown(unknown) => Some(unknown),
            Found::OldName(OldName {
                write: Write::Nothing(beside),
                ..
            }) => Some(beside),
            Found::OldName(_) | Found::Refused(_) => None,
        }
    }

    /// Its table and its key, by which an answer orders what it names.
    fn place(&self) -> (Option<&str>, &str) {
        match self {
            Found::Unknown(key) | Found::Refused(key) => (key.table.as_deref(), &key.key),
            Found::OldName(old) => (Some(&old.table), old.was),
        }
    }
}

impl fmt::Display for Found {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Found::Unknown(key) | Found::Refused(key) => key.fmt(f),
            Found::OldName(old) => old.fmt(f),
        }
    }
}

/// `keys` as a sentence lists them.
fn joined(keys: &[&str]) -> String {
    match keys {
        [] => String::new(),
        [one] => (*one).to_string(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// The table `[<section>.<key>]` read as one of `section`'s own where the
/// file declares no component, and not as a component's, whose every value
/// is a table and none a key of `keys`.
pub(super) fn own(table: &Table, keys: &Keys) -> bool {
    table.is_empty()
        || table.keys().any(|key| keys.knows(key))
        || !table.values().all(Value::is_table)
}

/// Each key of the parsed policy file `file` that timber does not know or
/// that has another name now, once for each table, in the tables' order by
/// name; `file` left without the first, and with each of the second under
/// its new name, over a value written there, as the timber that knew the
/// name it had read it, or under the old one, holding the words of its
/// refusal, where its value had no meaning. A signer that no known key
/// verifies keeps the one unknown key that holds text: it stands where the
/// verifier stands, and the signer was read by it.
pub(super) fn walk(file: &mut Table) -> Vec<Found> {
    let mut walk = Walk(Vec::new());
    walk.file(file);
    let mut found = walk.0;
    found.sort_by(|a, b| (a.place(), a).cmp(&(b.place(), b)));
    found.dedup();
    found
}

struct Walk(Vec<Found>);

impl Walk {
    /// Each key of `table` that `keys` does not hold, found and taken out,
    /// and each that has another name now, found and written under it.
    fn judge(&mut self, at: Option<&str>, keys: &Keys, table: &mut Table) {
        self.judge_but(at, keys, table, None);
    }

    /// [`Walk::judge`], `kept` found and left where it is.
    fn judge_but(&mut self, at: Option<&str>, keys: &Keys, table: &mut Table, kept: Option<&str>) {
        let unknown: Vec<String> = table
            .keys()
            .filter(|key| !keys.knows(key))
            .cloned()
            .collect();
        for key in unknown {
            let found = Unknown::of(at, keys, table, &key);
            self.0.push(Found::Unknown(found));
            if kept != Some(key.as_str()) {
                table.remove(&key);
            }
        }
        for (key, _) in keys.channels_alone {
            if table.contains_key(*key) {
                let found = Unknown::of(at, keys, table, key);
                self.0.push(Found::Refused(found));
            }
        }
        if let Some(at) = at {
            for renamed in keys.renamed {
                self.rename(at, keys, renamed, table);
            }
        }
    }

    /// The key of `table` that `renamed` is, where the table names it, found
    /// and written under its new name, over a value written there. One that
    /// had no meaning is left holding the words of its refusal.
    fn rename(&mut self, at: &str, keys: &Keys, renamed: &Renamed, table: &mut Table) {
        let Some(value) = table.remove(renamed.was) else {
            return;
        };
        let anew = (renamed.anew)(&value);
        let found = OldName {
            table: at.to_string(),
            was: renamed.was,
            now: renamed.now,
            write: match &anew {
                _ if table.contains_key(renamed.now) => {
                    Write::Nothing(Unknown::of(Some(at), keys, table, renamed.now))
                }
                Some(text) => Write::Text(text.to_string()),
                None => Write::Taking(renamed.takes),
            },
        };
        table.remove(renamed.now);
        let (key, value) = match anew {
            Some(anew) => (renamed.now, anew),
            None => (renamed.was, Value::String(found.to_string())),
        };
        table.insert(key.to_string(), value);
        self.0.push(Found::OldName(found));
    }

    fn file(&mut self, file: &mut Table) {
        self.judge(None, &TOP, file);
        let components = components(file);

        each(file, "signers", |name, table| {
            self.signer(&format!("[signers.{name}]"), table);
        });
        each(file, "roots", |name, table| {
            self.judge(Some(&format!("[roots.{name}]")), &ROOT, table);
        });
        for (section, keys) in [
            ("acceptance", &AUDIENCE),
            ("layout", &AUDIENCE),
            ("upstream", &UPSTREAM),
        ] {
            within(file, section, |table| {
                self.requiring(&format!("[{section}]"), keys, table);
            });
        }
        for (section, keys) in [
            ("cache", &CACHE),
            ("version", &VERSION),
            ("build", &BUILD),
            ("workflow", &WORKFLOW),
            ("secrets", &SECRETS),
        ] {
            within(file, section, |table| {
                self.judge(Some(&format!("[{section}]")), keys, table);
            });
        }
        within(file, "build", |build| {
            each(build, "outputs", |output, table| {
                self.judge(Some(&format!("[build.outputs.{output}]")), &OUTPUT, table);
            });
        });
        each(file, "projections", |output, table| {
            self.judge(Some(&format!("[projections.{output}]")), &PROJECTION, table);
        });
        if let Some(Value::Array(all)) = file.get_mut("component") {
            for component in all.iter_mut().filter_map(Value::as_table_mut) {
                self.component(component);
            }
        }
        each(file, "adapters", |name, table| {
            self.definition(name, table);
        });
        owned(file, "channels", &CHANNEL, &components, |at, table| {
            self.requiring(at, &CHANNEL, table);
        });
        owned(
            file,
            "installations",
            &INSTALLATION,
            &components,
            |at, table| self.installation(at, table),
        );
    }

    fn signer(&mut self, at: &str, table: &mut Table) {
        let mut unknown = table
            .iter()
            .filter(|(key, value)| !SIGNER.knows(key) && value.is_str())
            .map(|(key, _)| key.clone());
        let kept = match (unknown.next(), unknown.next()) {
            (Some(one), None) if !VERIFIERS.iter().any(|v| table.contains_key(*v)) => Some(one),
            _ => None,
        };
        self.judge_but(Some(at), &SIGNER, table, kept.as_deref());
    }

    /// A table that may name `require`, whose entries are judged too.
    fn requiring(&mut self, at: &str, keys: &Keys, table: &mut Table) {
        self.judge(Some(at), keys, table);
        if let Some(Value::Array(entries)) = table.get_mut("require") {
            for entry in entries.iter_mut().filter_map(Value::as_table_mut) {
                self.judge(Some(&format!("{at} require")), &ENTRY, entry);
            }
        }
    }

    fn installation(&mut self, at: &str, table: &mut Table) {
        self.requiring(at, &INSTALLATION, table);
        let header = at.strip_suffix(']').unwrap_or(at);
        for (key, keys) in [("runs", &RUNS), ("agents", &AGENTS)] {
            within(table, key, |table| {
                self.judge(Some(&format!("{header}.{key}]")), keys, table);
            });
        }
    }

    fn component(&mut self, table: &mut Table) {
        let at = match table.get("name").and_then(Value::as_str) {
            Some(name) => format!("[[component]] {name}"),
            None => "[[component]]".to_string(),
        };
        self.judge(Some(&at), &COMPONENT, table);
        each(table, "projections", |output, table| {
            self.judge(
                Some(&format!("{at} projections.{output}")),
                &PROJECTION,
                table,
            );
        });
    }

    fn definition(&mut self, name: &str, table: &mut Table) {
        self.judge(Some(&format!("[adapters.{name}]")), &DEFINITION, table);
        each(table, "settings", |setting, table| {
            self.judge(
                Some(&format!("[adapters.{name}.settings.{setting}]")),
                &DEFINITION_SETTING,
                table,
            );
        });
        for (key, keys) in [("read", &DEFINITION_READ), ("asking", &DEFINITION_ASKING)] {
            within(table, key, |table| {
                self.judge(Some(&format!("[adapters.{name}.{key}]")), keys, table);
            });
        }
    }
}

/// `then` of the table that `table` holds at `key`, where it holds one.
fn within(table: &mut Table, key: &str, then: impl FnOnce(&mut Table)) {
    if let Some(Value::Table(held)) = table.get_mut(key) {
        then(held);
    }
}

/// `then` of each table that the table at `key` holds, with its name.
fn each(table: &mut Table, key: &str, mut then: impl FnMut(&str, &mut Table)) {
    within(table, key, |held| {
        for (name, value) in held.iter_mut() {
            if let Value::Table(value) = value {
                then(name, value);
            }
        }
    });
}

/// `then` of each table of `section` that [`tables`] reads as one of
/// `section`'s own, with its name.
///
/// [`tables`]: super::tables
fn owned(
    file: &mut Table,
    section: &str,
    keys: &Keys,
    components: &[ComponentName],
    mut then: impl FnMut(&str, &mut Table),
) {
    if components.is_empty() {
        each(file, section, |name, table| {
            if own(table, keys) {
                then(&table_name(section, &None, name), table);
            }
        });
        return;
    }
    within(file, section, |held| {
        for component in components {
            each(held, component.as_str(), |name, table| {
                then(&table_name(section, &Some(component.clone()), name), table);
            });
        }
    });
}

/// The components that the parsed `file` declares.
fn components(file: &Table) -> Vec<ComponentName> {
    file.get("component")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|component| component.get("name")?.as_str())
        .map(ComponentName::new)
        .collect()
}

#[cfg(test)]
mod tests;
