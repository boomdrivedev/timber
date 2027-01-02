//! The keys that timber knows in each table of the policy file, and the one
//! walk that holds a file to them
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused): it
//! gives each key that timber does not know, with the closest key of the
//! same table where one is close, and leaves the file without them.
//!
//! A name that the writer chooses is never judged: a channel's, an
//! installation's, an integration's, a component's, a signer's, a root's, an
//! output's, an adapter's, and in an adapter's definition a setting's, a
//! variable's, a key's among them, and a role's. Nor is what an installation writes under
//! `target`, nor a setting of an integration's table or of a release's,
//! which its adapter reads, nor a value of a form that the table's reader refuses,
//! nor a table under `[channels]` or `[installations]` that [`tables`]
//! refuses.
//!
//! [`tables`]: super::tables

use std::fmt;

use timber_seams::{ComponentName, Revision, UnknownKey};
use toml::{Table, Value};

use super::making::{
    key_table, DEFINITION_KEY_KEYS, DEFINITION_KEY_MAKING_KEYS, DEFINITION_MAKING_KEYS,
};
use super::pass_env::{PASS_ENV, PASS_ENV_IN_PLACE_OF_DROP};
use super::{
    table_name, APPLIES, CODEBUILD, CODEBUILD_KEYS, DOMAIN, ENDS, MACHINES, PREVIEW, PUBLIC_KEY,
    STARTS, TRUSTED_ROOT, VOUCHES,
};
use crate::trust::KEY;

/// The keys of one table: those that timber reads, in the order that an
/// answer lists them; those that it reads only to refuse them in words of
/// their own; those that have another name now; and those of settings
/// planned and not read yet, which the change that reads one moves to
/// `read`.
pub(super) struct Keys {
    read: &'static [&'static str],
    refused: &'static [&'static str],
    renamed: &'static [Renamed],
    not_yet: &'static [&'static str],
    /// What an answer that lists the keys says after them.
    also: &'static str,
}

/// A key that has another name now. Its old name is a key that timber does
/// not know, whose refusal says the line to write; no file is read by it
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
struct Renamed {
    was: &'static str,
    now: &'static str,
    /// The old value as the file writes it under the new name, and none
    /// where it says nothing to write.
    anew: fn(&Value) -> Option<String>,
    /// What the new key takes, for a value that `anew` gives none of.
    takes: &'static str,
}

impl Renamed {
    /// The words after the old name in the refusal of `table`, which holds
    /// it.
    fn words(&self, table: &Table) -> String {
        let Renamed { was, now, .. } = self;
        let write = if table.contains_key(*now) {
            format!("remove it, since the table names {now} too")
        } else {
            match table.get(*was).and_then(self.anew) {
                Some(text) => format!("write {now} = {text} in its place"),
                None => format!("write {now} in its place, {}", self.takes),
            }
        };
        format!("which is {now} now: {write}")
    }
}

impl Keys {
    const fn of(read: &'static [&'static str]) -> Keys {
        Keys {
            read,
            refused: &[],
            renamed: &[],
            not_yet: &[],
            also: "",
        }
    }

    /// Whether timber reads `key` in this table, if only to refuse it.
    pub(super) fn knows(&self, key: &str) -> bool {
        self.reads(key) || self.refused.contains(&key)
    }

    /// Whether `key` is one that timber reads in this table.
    pub(super) fn reads(&self, key: &str) -> bool {
        self.read.contains(&key)
    }

    /// The key of this table closest to `key` by the edits between them,
    /// at most a third of `key`'s length and one at least; the first in
    /// the list of two as close; and none for a setting not read yet.
    pub(super) fn closest(&self, key: &str) -> Option<&'static str> {
        if self.not_yet.contains(&key) {
            return None;
        }
        closest(key, self.read.iter().copied())
    }
}

/// The one of `known` closest to `key`, as [`Keys::closest`] judges it.
pub(super) fn closest<'a>(key: &str, known: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let most = (key.chars().count() / 3).max(1);
    known
        .map(|known| (strsim::osa_distance(key, known), known))
        .filter(|(edits, _)| *edits <= most)
        .min_by_key(|(edits, _)| *edits)
        .map(|(_, known)| known)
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
        "integrations",
        "component",
        "outputs",
        "version",
        "projections",
        "build",
        "adapters",
        "workflow",
        "secrets",
        "publish",
        "ci",
    ],
    refused: &[],
    renamed: &[],
    not_yet: &[],
    also: "",
};

/// The keys by which a signer's profile verifies it.
const VERIFIERS: [&str; 6] = ["ssh", "workflow", "key", "machines", "kms", PUBLIC_KEY];

const SIGNER: Keys = Keys {
    read: &[
        "ssh",
        "workflow",
        KEY,
        MACHINES,
        "kms",
        PUBLIC_KEY,
        ENDS,
        VOUCHES,
        "kinds",
        "checks",
        "installations",
    ],
    refused: &[],
    renamed: &[],
    not_yet: &[],
    also: "",
};

const ROOT: Keys = Keys::of(&[TRUSTED_ROOT, DOMAIN]);

/// `[acceptance]` and `[layout]`.
const AUDIENCE: Keys = Keys {
    read: &["require"],
    refused: &["promotes_from"],
    renamed: &[],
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
            Some(format!("\"{days}d\""))
        },
        takes: "a whole number and one unit such as \"30d\"",
    }],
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
        "check_schedule",
        "timezone",
        "branches",
    ],
    refused: &["held", "on"],
    renamed: &[Renamed {
        was: "bound_to",
        now: "promotes_from",
        anew: |value| value.is_str().then(|| value.to_string()),
        takes: "the name of a channel",
    }],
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
    not_yet: &["approvals"],
    also: ", and a target's own settings sit in the target's table",
};

/// An integration's own keys. Each other key of its table is a setting that
/// its releases take, so the walk judges none of them
/// ([`integrations`](super::integrations)).
pub(super) const INTEGRATION: Keys = Keys {
    read: &[
        "on",
        "adapter",
        "runs",
        "releases",
        "deployments",
        "credential",
    ],
    refused: &["credentials"],
    renamed: &[],
    not_yet: &[],
    also: "",
};

/// An integration's `deployments` where it is a table.
const DEPLOYMENTS: Keys = Keys::of(&["only"]);

const RUNS: Keys = Keys::of(&APPLIES);

/// `[publish]`, whose `runs` takes no `preview`.
const PUBLISH: Keys = Keys::of(&["runs"]);

const PUBLISH_RUNS: Keys = Keys {
    read: &STARTS,
    refused: &[PREVIEW],
    renamed: &[],
    not_yet: &[],
    also: "",
};

const CI: Keys = Keys::of(&[CODEBUILD]);

const CI_CODEBUILD: Keys = Keys::of(&CODEBUILD_KEYS);

const AGENTS: Keys = Keys {
    read: &["policy", "approvers", "access"],
    refused: &["require"],
    renamed: &[],
    not_yet: &["approvals"],
    also: "",
};

const COMPONENT: Keys = Keys::of(&[
    "name",
    "outputs",
    "paths",
    "prefix",
    "projections",
    "withdrawn",
]);

const WITHDRAWN: Keys = Keys::of(&["version", "reason"]);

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

/// The keys that a target's definition holds, wherever it is written.
pub const DEFINITION_KEYS: [&str; 15] = [
    "settings",
    "credentials",
    "credential",
    PASS_ENV,
    "env",
    "at_revision",
    "folder",
    "state",
    "packages",
    "apply",
    "asking",
    "read",
    "code",
    "runs",
    "keys",
];

/// The keys a definition's `read` holds.
pub const DEFINITION_READ_KEYS: [&str; 4] = ["run", "index", "at", "move"];

/// The keys a definition's `asking` holds.
pub const DEFINITION_ASKING_KEYS: [&str; 2] = ["terminal", "job"];

/// The keys a definition's setting holds.
pub const DEFINITION_SETTING_KEYS: [&str; 2] = ["type", "default"];

/// The key of the policy's definition of an integration's adapter: the
/// adapter that its releases install.
pub(super) const RELEASE: &str = "release";

/// The key of the same: what its tool is told of, and by what program.
pub(super) const TELLS: &str = "tells";

/// The keys that a definition's `tells.deployment` holds.
pub(super) const TELL_KEYS: [&str; 3] = ["program", "credentials", "credential"];

/// The keys a definition in the policy holds: a target's, and an
/// integration's `release` and `tells`.
const ADAPTER_KEYS: [&str; 17] = {
    let mut all = [RELEASE; 17];
    all[DEFINITION_KEYS.len()] = TELLS;
    let mut at = 0;
    while at < DEFINITION_KEYS.len() {
        all[at] = DEFINITION_KEYS[at];
        at += 1;
    }
    all
};

const DEFINITION: Keys = Keys {
    read: &ADAPTER_KEYS,
    refused: &DEFINITION_MAKING_KEYS,
    renamed: &[Renamed {
        was: "drop",
        now: PASS_ENV,
        anew: |_| None,
        takes: PASS_ENV_IN_PLACE_OF_DROP,
    }],
    not_yet: &[],
    also: "",
};
/// What a definition says of the key of one variable. What makes the key is
/// refused in words of its own ([`super::making`]).
const DEFINITION_KEY: Keys = Keys {
    read: &DEFINITION_KEY_KEYS,
    refused: &DEFINITION_KEY_MAKING_KEYS,
    renamed: &[],
    not_yet: &[],
    also: "",
};
const DEFINITION_TELLS: Keys = Keys::of(&["deployment"]);
/// The tell's reader refuses `pass_env`, saying which integration's table holds it.
const DEFINITION_TELL: Keys = Keys {
    read: &TELL_KEYS,
    refused: &[PASS_ENV],
    renamed: &[],
    not_yet: &[],
    also: "",
};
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
/// at the file's top level, and the closest key where one is close, or the
/// name that it has now where it had another. It
/// reads as the words of its refusal, which say what to write.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Unknown {
    table: Option<String>,
    key: String,
    instead: Option<&'static str>,
    written: Written,
    not_yet: bool,
    /// The words that say the line to write for a key's former name.
    renamed: Option<String>,
    holds: &'static [&'static str],
    also: &'static str,
}

impl Unknown {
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
        if let Some(renamed) = &self.renamed {
            return write!(f, "{within} names {key}, {renamed}");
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

/// Each key of the parsed policy file `file` that timber does not know,
/// once for each table, in the tables' order by name; `file` left without
/// them. A signer that no known key verifies keeps the one unknown key
/// that holds text: it stands where the verifier stands, and the signer
/// was read by it.
pub(super) fn walk(file: &mut Table) -> Vec<Unknown> {
    let mut walk = Walk(Vec::new());
    walk.file(file);
    let mut found = walk.0;
    found.sort();
    found.dedup();
    found
}

struct Walk(Vec<Unknown>);

impl Walk {
    /// Each key of `table` that `keys` does not hold, found and taken out.
    fn judge(&mut self, at: Option<&str>, keys: &Keys, table: &mut Table) {
        self.judge_but(at, keys, table, None);
    }

    /// [`Walk::judge`], `kept` found and left where it is.
    fn judge_but(&mut self, at: Option<&str>, keys: &Keys, table: &mut Table, kept: Option<&str>) {
        let unknown = table.keys().filter(|key| !keys.knows(key));
        let unknown = unknown.cloned().collect();
        self.take(at, keys, table, unknown, kept);
    }

    /// Each key of `table` that `keys` plans and does not read yet, found
    /// and taken out, and every other left to the adapter that reads the
    /// table's settings.
    fn judge_planned(&mut self, at: &str, keys: &Keys, table: &mut Table) {
        let planned = table
            .keys()
            .filter(|key| keys.not_yet.contains(&key.as_str()));
        let planned = planned.cloned().collect();
        self.take(Some(at), keys, table, planned, None);
    }

    /// `unknown`, keys of `table`, found, and taken out but for `kept`.
    fn take(
        &mut self,
        at: Option<&str>,
        keys: &Keys,
        table: &mut Table,
        unknown: Vec<String>,
        kept: Option<&str>,
    ) {
        for key in unknown {
            let renamed = keys.renamed.iter().find(|renamed| renamed.was == key);
            self.0.push(Unknown {
                table: at.map(str::to_string),
                instead: renamed.map_or_else(|| keys.closest(&key), |renamed| Some(renamed.now)),
                renamed: renamed.map(|renamed| renamed.words(table)),
                written: table.get(&key).map_or(Written::Key, Written::of),
                not_yet: keys.not_yet.contains(&key.as_str()),
                holds: keys.read,
                also: keys.also,
                key: key.clone(),
            });
            if kept != Some(key.as_str()) {
                table.remove(&key);
            }
        }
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
            ("publish", &PUBLISH),
            ("ci", &CI),
        ] {
            within(file, section, |table| {
                self.judge(Some(&format!("[{section}]")), keys, table);
            });
        }
        within(file, "publish", |publish| {
            within(publish, "runs", |runs| {
                self.judge(Some("[publish.runs]"), &PUBLISH_RUNS, runs);
            });
        });
        within(file, "ci", |ci| {
            within(ci, CODEBUILD, |build| {
                self.judge(Some("[ci.codebuild]"), &CI_CODEBUILD, build);
            });
        });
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
        each(file, "integrations", |name, table| {
            self.integration(name, table);
        });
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
        self.entries(at, table);
    }

    /// Each entry of the `require` that the table `at` names.
    fn entries(&mut self, at: &str, table: &mut Table) {
        if let Some(Value::Array(entries)) = table.get_mut("require") {
            for entry in entries.iter_mut().filter_map(Value::as_table_mut) {
                self.judge(Some(&format!("{at} require")), &ENTRY, entry);
            }
        }
    }

    fn installation(&mut self, at: &str, table: &mut Table) {
        self.judge(Some(at), &INSTALLATION, table);
        self.installed(at, table);
    }

    /// An integration's table: what runs its releases, which deploys its
    /// tool is told of, and each release's table, held to the tables that it holds as an installation's.
    fn integration(&mut self, name: &str, table: &mut Table) {
        within(table, "runs", |runs| {
            self.judge(Some(&format!("[integrations.{name}.runs]")), &RUNS, runs);
        });
        within(table, "deployments", |deployments| {
            let at = format!("[integrations.{name}.deployments]");
            self.judge(Some(&at), &DEPLOYMENTS, deployments);
        });
        each(table, "releases", |component, release| {
            let at = format!("[integrations.{name}.releases.{component}]");
            self.judge_planned(&at, &INSTALLATION, release);
            self.installed(&at, release);
        });
    }

    /// The tables that the installation's table `at` holds.
    fn installed(&mut self, at: &str, table: &mut Table) {
        self.entries(at, table);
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
        if let Some(Value::Array(entries)) = table.get_mut("withdrawn") {
            for entry in entries.iter_mut().filter_map(Value::as_table_mut) {
                self.judge(Some(&format!("{at} withdrawn")), &WITHDRAWN, entry);
            }
        }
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
        // An integration's definition names what runs its releases, and a
        // target's the runs of its code by their roles.
        if table.contains_key(RELEASE) {
            within(table, "runs", |runs| {
                self.judge(Some(&format!("[adapters.{name}.runs]")), &RUNS, runs);
            });
        }
        within(table, TELLS, |tells| {
            let at = format!("[adapters.{name}.tells]");
            self.judge(Some(&at), &DEFINITION_TELLS, tells);
            within(tells, "deployment", |tell| {
                let at = format!("[adapters.{name}.tells.deployment]");
                self.judge(Some(&at), &DEFINITION_TELL, tell);
            });
        });
        each(table, "settings", |setting, table| {
            self.judge(
                Some(&format!("[adapters.{name}.settings.{setting}]")),
                &DEFINITION_SETTING,
                table,
            );
        });
        each(table, "keys", |variable, table| {
            self.judge(Some(&key_table(name, variable)), &DEFINITION_KEY, table);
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
