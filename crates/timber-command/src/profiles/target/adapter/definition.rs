//! The one reader of an adapter's definition, the same for timber's own,
//! the host's and the repository's
//! (timber-meets-each-system-through-an-adapter): a table of TOML naming
//! the settings its installations give, how their credentials reach its
//! programs and, where it takes one alone, the variable it is handed in, the host's variables its programs need, the
//! variables it sets, the runs of its apply, in order, and its read of
//! what runs. A setting is a string, where its `type` names none, a
//! boolean, an output of the component or a list of its outputs. Every
//! string of a run, of `env` and of `folder` may name a string setting or
//! an output setting, `{{<setting>}}`, and what timber gives, and the reader checks each
//! placeholder against the settings and the place it stands in: a read
//! and `folder` name nothing of the version, since the core asks what
//! runs before it judges the version's claims
//! (a-reconciler-verifies-before-every-apply).
//!
//! ```toml
//! [adapters.fly]
//! credentials = "value"
//! pass_env = ["FLY_REGION"]
//! apply = [["flyctl", "deploy", "--app", "{{app}}", "--image-label", "{{version}}"]]
//!
//! [adapters.fly.settings]
//! app = {}
//!
//! [adapters.fly.read]
//! run = [["flyctl", "releases", "--app", "{{app}}", "--json"]]
//! index = "/0/Metadata/timber_index"
//! at = "/0/CreatedAt"
//! ```
//!
//! An apply's run may name `{{asking}}` as a whole argument, which stands
//! for the definition's `asking.terminal` where a person is at timber's
//! terminal, whom the run asks, and for its `asking.job` in every other
//! apply, as in a job or one given its yes, such as `--yes`: the same runs in both places, and
//! only the asking differs.
//!
//! A definition may name `packages`, what installs the packages of the
//! program its runs run, from the program's own lockfile, before any run of
//! its apply or its read ([`super::packages`]).
//!
//! One whose runs are made in a worktree at the version's revision may name
//! `state`, the folder in which its program can keep state of its own, which a
//! worktree would lose: a deploy whose state is in such a folder is refused, and a
//! worktree in which one left some stays ([`super::Adapter`]).
//!
//! A definition may name `code`, a code of timber's own that reads its
//! system where one run does not say enough ([`super::code`]). It then
//! names, under `runs`, each run that code asks for by its role, and no
//! `apply` or `read`; a role run outside an apply names nothing of the
//! version, and a placeholder its code fills with a list stands as a
//! whole argument.
//!
//! A definition may say under `keys` what a key must be allowed and where a
//! person makes one, and timber's own may name `programs` and `place`, by
//! which `timber init` makes a thing ([`super::making`]). One with a `place`
//! and neither `code` nor `apply` deploys nothing.
//!
//! Anything else, a key it does not hold or a key of another form, is the
//! words that make the definition unreadable, naming its table, where it
//! is written, and the key or the placeholder.

use std::collections::{BTreeMap, BTreeSet};

use timber_seams::OutputName;
use timber_verify::policy::{
    no_variable_of_a_credential, pass_env, DEFINITION_ASKING_KEYS as ASKING_KEYS,
    DEFINITION_KEYS as KEYS, DEFINITION_MAKING_KEYS as MAKING_KEYS,
    DEFINITION_READ_KEYS as READ_KEYS, DEFINITION_SETTING_KEYS as SETTING_KEYS, PASS_ENV,
    PASS_ENV_IN_PLACE_OF_DROP, POLICY_FILE,
};

use super::code::{self, Declared, Role, CODES};
use super::making::{self, Making};
use super::packages::Installer;

/// The placeholder of the channel that the installation follows, a branch's own
/// where it follows a pattern, so that each branch gets an address of its own
/// (each-bolt-moves-an-alpha-channel-of-its-own). A definition's own setting of
/// the name wins over it.
pub const CHANNEL: &str = "channel";

/// The placeholder of the same channel in the form of
/// [`ChannelName::slug`](timber_seams::ChannelName::slug), for a tool that takes
/// no `/` in a name. A definition's own setting of the name wins over it too.
pub use timber_seams::CHANNEL_SLUG;

/// What timber gives every run, beside the settings: the installation's
/// component, its name, its channel in both forms, an empty folder of the operation's own,
/// and the checkout's repository, `<owner>/<name>`, its owner and its name.
pub const GIVEN: [&str; 8] = [
    "component",
    "installation",
    CHANNEL,
    CHANNEL_SLUG,
    "scratch",
    "repository",
    "repository_owner",
    "repository_name",
];

/// The placeholders of the checkout's repository, which a definition that
/// names one reads only where the repository is read.
pub const REPOSITORY: [&str; 3] = ["repository", "repository_owner", "repository_name"];

/// What timber gives an apply's runs and `env` alone: the verified
/// version's index, its version, its tag, the folder of its files, a
/// file holding its notes, and the moment the apply's first run starts.
pub const VERSION: [&str; 6] = ["index", "version", "tag", "files", "notes", "at"];

/// What an apply's run may name as a whole argument: the arguments
/// `asking` gives for a run that asks a person or for one that asks nobody.
pub const ASKING: &str = "asking";

/// What a setting's default may name.
const DEFAULTS: [&str; 2] = ["component", "installation"];

/// How a definition hands each credential an installation names to its
/// programs, in the variable the installation names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handed {
    /// The path of a file in memory that holds the credential alone, gone
    /// when the operation ends.
    Path,
    /// The credential's text, its trailing whitespace trimmed.
    Value,
}

/// A setting's type: a string, where the definition writes none, a
/// boolean, one of the component's outputs, or a list of them. The last
/// two name outputs, which an apply reads at the revision whose gate
/// judged the version (the-policy-is-read-from-a-landed-revision).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    String,
    Boolean,
    Output,
    Outputs,
}

impl Kind {
    /// The kind `text` names, as a setting's `type` writes it.
    fn named(text: &str) -> Option<Kind> {
        match text {
            "string" => Some(Kind::String),
            "boolean" => Some(Kind::Boolean),
            "output" => Some(Kind::Output),
            "outputs" => Some(Kind::Outputs),
            _ => None,
        }
    }

    /// The kind as a setting's `type` writes it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::String => "string",
            Kind::Boolean => "boolean",
            Kind::Output => "output",
            Kind::Outputs => "outputs",
        }
    }

    /// What a value of the kind is, as an answer names it.
    pub fn what(self) -> &'static str {
        match self {
            Kind::String => "string",
            Kind::Boolean => "boolean",
            Kind::Output => "output's name",
            Kind::Outputs => "list of outputs",
        }
    }

    /// Whether a value of the kind fills a placeholder: one text, and
    /// neither a boolean nor a list.
    fn fills(self) -> bool {
        matches!(self, Kind::String | Kind::Output)
    }

    /// Whether a value of the kind names an output, or a list of them.
    pub fn names_outputs(self) -> bool {
        matches!(self, Kind::Output | Kind::Outputs)
    }
}

/// A setting's value, of its kind; an output's default is as the
/// definition writes it, its placeholders not filled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Typed {
    String(String),
    Boolean(bool),
    Output(OutputName),
    Outputs(Vec<OutputName>),
}

impl Typed {
    /// The outputs the value names; none for a string and a boolean.
    pub fn outputs(&self) -> &[OutputName] {
        match self {
            Typed::String(_) | Typed::Boolean(_) => &[],
            Typed::Output(one) => std::slice::from_ref(one),
            Typed::Outputs(several) => several,
        }
    }
}

/// A setting an installation gives: its kind, and its default, required
/// where it has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub kind: Kind,
    pub default: Option<Typed>,
}

/// The outputs `items` name, each `None` where it is no string: a list,
/// possibly empty, of names each given once, each letters, digits, `.`,
/// `-` and `_`, neither beginning nor ending with `.`, so every system
/// keeps it as given; what keeps it from being one, by the items'
/// places, otherwise.
pub fn outputs<'a>(
    items: impl IntoIterator<Item = Option<&'a str>>,
) -> Result<Vec<OutputName>, String> {
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let mut names = Vec::new();
    for (place, item) in (1..).zip(items) {
        let name = match item {
            Some(name) if !name.is_empty() => name,
            _ => return Err(format!("its item {place} is no output's name")),
        };
        if let Some(problem) = renamed(name) {
            return Err(format!(
                "its item {place}, {name:?}, {problem}, and {NAMED}"
            ));
        }
        if let Some(first) = seen.insert(name, place) {
            return Err(format!(
                "its items {first} and {place} name one output, {name:?}"
            ));
        }
        names.push(OutputName::new(name));
    }
    Ok(names)
}

/// The form of an output's name, as an answer says it.
const NAMED: &str = "an output's name is letters, digits, `.`, `-` and `_`, neither beginning nor \
                     ending with `.`, so every system keeps it as given";

/// The output `name` names, of the form [`outputs`] holds each of its
/// items to; what keeps it from being one otherwise.
pub fn output(name: &str) -> Result<OutputName, String> {
    if name.is_empty() {
        return Err(format!("it is empty, and {NAMED}"));
    }
    match renamed(name) {
        Some(problem) => Err(format!("{name:?} {problem}, and {NAMED}")),
        None => Ok(OutputName::new(name)),
    }
}

/// What a system may rename in `name`, an output's: a character other
/// than a letter, a digit, `.`, `-` or `_`, or a `.` it begins or ends
/// with.
fn renamed(name: &str) -> Option<String> {
    if let Some(c) = name
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
    {
        return Some(format!("holds {c:?}"));
    }
    if name.starts_with('.') {
        return Some("begins with `.`".into());
    }
    if name.ends_with('.') {
        return Some("ends with `.`".into());
    }
    None
}

/// One run: the program, found on `PATH`, and its arguments, each one
/// argument once its placeholders are filled.
pub type Run = Vec<String>;

/// How a definition reads what runs: its runs, in order, and where the
/// last run's answer, a JSON document, holds the index and the time it
/// converged, each a JSON pointer. `last_move`, `move` in the table, points at
/// the move that the deploy tool last took, where the definition names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub run: Vec<Run>,
    pub index: String,
    pub at: String,
    pub last_move: Option<String>,
}

/// The arguments `{{asking}}` stands for in an apply's run: `terminal`
/// where a person is at timber's terminal and gave no yes, so the run asks
/// them, and `job` in every other apply, as in a job; each none where the
/// definition names none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asking {
    pub terminal: Vec<String>,
    pub job: Vec<String>,
}

/// A definition that reads, its strings as written, placeholders and all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    /// The adapter's name.
    pub name: String,
    /// Where it is written: `timber's own alchemy`, the bindings file's
    /// path, or `the repository's .config/timber.toml`.
    pub origin: String,
    pub at_revision: bool,
    pub folder: Option<String>,
    /// The folder, inside the one that its runs run in, where its program keeps
    /// the state of what it deployed, where it keeps that on a disk.
    pub state: Option<String>,
    /// What installs its program's packages before its runs, where it
    /// names one.
    pub packages: Option<Installer>,
    pub credentials: Option<Handed>,
    /// The variable its one credential is handed in, where it names one:
    /// its installations then name that credential by `credential`.
    pub credential: Option<String>,
    /// The host's variables that its programs may need beside the few that every
    /// program sees ([`SEEN`](crate::profiles::run::SEEN)). A deploy's see one
    /// only where the installation's own table names it
    /// ([`held_back`](super::held_back)); those that make a key see each.
    pub pass_env: Vec<String>,
    pub env: BTreeMap<String, String>,
    /// The runs of its apply, in order; none where it names `code`.
    pub apply: Vec<Run>,
    /// What `{{asking}}` stands for in its apply's runs.
    pub asking: Asking,
    pub settings: BTreeMap<String, Setting>,
    pub read: Option<Read>,
    /// The name of timber's code it names, which reads what runs and
    /// applies through `runs`, where it names one.
    pub code: Option<String>,
    /// Each run its code asks for, by its role; none where it names no
    /// `code`.
    pub runs: BTreeMap<String, Run>,
    /// What it makes for `timber init`, and says of the keys that a person
    /// makes ([`super::making`]).
    pub making: Making,
}

/// One piece of a string as a definition writes it: text as written, or
/// a placeholder by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece<'a> {
    Text(&'a str),
    Placeholder(&'a str),
}

/// `text` in its pieces, or `None` where a `{{` is never closed.
pub fn pieces(text: &str) -> Option<Vec<Piece<'_>>> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        if open > 0 {
            pieces.push(Piece::Text(&rest[..open]));
        }
        let after = &rest[open + 2..];
        let close = after.find("}}")?;
        pieces.push(Piece::Placeholder(&after[..close]));
        rest = &after[close + 2..];
    }
    if !rest.is_empty() {
        pieces.push(Piece::Text(rest));
    }
    Some(pieces)
}

/// `text` with each placeholder filled from `values`; `None` where it
/// names one `values` holds no value for.
pub fn filled(text: &str, values: &BTreeMap<String, String>) -> Option<String> {
    let mut out = String::new();
    for piece in pieces(text)? {
        match piece {
            Piece::Text(text) => out.push_str(text),
            Piece::Placeholder(name) => out.push_str(values.get(name)?),
        }
    }
    Some(out)
}

/// The places of a definition a placeholder stands in, each naming what
/// may stand there.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// A run of its code's role: the settings, what timber gives every
    /// run, what the code fills in the role, and, where the role runs in
    /// an apply alone, the version.
    Role(&'static Role),
    /// An apply's `env` or an item of `asking`: the settings, what timber
    /// gives every run, and the version.
    Apply,
    /// An apply's run: what `Apply` names, and `{{asking}}` as a whole
    /// argument.
    Run,
    /// A read's run, `folder` or `state`: the settings and what timber gives
    /// every run, nothing of the version.
    Unversioned,
    /// A setting's default: the component and the installation alone.
    Default,
}

/// The reader of one definition: its table as an answer names it, and
/// where it is written.
pub(super) struct Reader<'a> {
    pub table: String,
    pub origin: &'a str,
}

impl Reader<'_> {
    /// The words that make the definition unreadable: its table, where it
    /// is written, and `said`.
    pub fn no(&self, said: impl std::fmt::Display) -> String {
        format!("{} in {} {said}", self.table, self.origin)
    }

    fn at_revision(&self, value: Option<&toml::Value>) -> Result<bool, String> {
        match value {
            None => Ok(false),
            Some(toml::Value::Boolean(b)) => Ok(*b),
            Some(_) => Err(self.no(
                "names at_revision, which is no boolean: true where the apply runs in a \
                 worktree at the version's revision",
            )),
        }
    }

    fn credentials(&self, value: Option<&toml::Value>) -> Result<Option<Handed>, String> {
        match value.map(toml::Value::as_str) {
            None => Ok(None),
            Some(Some("path")) => Ok(Some(Handed::Path)),
            Some(Some("value")) => Ok(Some(Handed::Value)),
            Some(other) => Err(self.no(format!(
                "names credentials = {}, and credentials is path, each credential handed as the \
                 path of a file that holds it, or value, as its text",
                other.map_or_else(|| value.unwrap().to_string(), |s| format!("{s:?}"))
            ))),
        }
    }

    /// The variable `value` names, in which the one credential is handed
    /// as `credentials` says: none where it names none.
    fn credential(
        &self,
        value: Option<&toml::Value>,
        credentials: Option<Handed>,
        env: &BTreeMap<String, String>,
    ) -> Result<Option<String>, String> {
        let Some(value) = value else {
            return Ok(None);
        };
        let toml::Value::String(variable) = value else {
            return Err(self.no(
                "names credential, which is no string: credential is the variable the one \
                 credential is handed in",
            ));
        };
        if credentials.is_none() {
            return Err(self.no(
                "names credential and no credentials: credential is the variable the one \
                 credential is handed in, by its path or its value as credentials says",
            ));
        }
        if let Some(why) = no_variable_of_a_credential(variable) {
            return Err(self.no(why));
        }
        if env.contains_key(variable) {
            return Err(self.no(format!("names credential = {variable}, which env sets")));
        }
        Ok(Some(variable.clone()))
    }

    /// The variables that `value` names, a `pass_env`; none where there is none.
    pub(super) fn pass_env(&self, value: Option<&toml::Value>) -> Result<Vec<String>, String> {
        let Some(value) = value else {
            return Ok(Vec::new());
        };
        let items = value.as_array();
        let items = items.map(|items| items.iter().map(toml::Value::as_str));
        pass_env(items).map_err(|why| self.no(why))
    }

    fn settings(&self, value: Option<&toml::Value>) -> Result<BTreeMap<String, Setting>, String> {
        let Some(value) = value else {
            return Ok(BTreeMap::new());
        };
        let table = value.as_table().ok_or_else(|| {
            self.no(
                "names settings, which is no table: settings maps each setting's name to its \
                 table, {} where the installation gives it and { default = \"…\" } where it may not",
            )
        })?;
        let mut settings = BTreeMap::new();
        for (name, setting) in table {
            if name == "credentials" {
                return Err(self.no(
                    "names settings.credentials, and credentials is the installation's table of \
                     its credentials, never a setting",
                ));
            }
            if name == PASS_ENV {
                return Err(self.no(format!(
                    "names settings.{PASS_ENV}, and {PASS_ENV} is the installation's list of the \
                     host's variables that its runs see, never a setting"
                )));
            }
            if name == "credential" {
                return Err(self.no(
                    "names settings.credential, and credential is the installation's name of its \
                     one credential, never a setting",
                ));
            }
            let keys = setting.as_table().ok_or_else(|| {
                self.no(format!(
                    "names settings.{name}, which is no table: a setting's table holds at most \
                     type and default"
                ))
            })?;
            if let Some(key) = keys.keys().find(|k| !SETTING_KEYS.contains(&k.as_str())) {
                return Err(self.no(format!(
                    "names settings.{name}.{key}, and a setting's table holds at most type and \
                     default"
                )));
            }
            let kind = match keys.get("type") {
                None => Kind::String,
                Some(written) => written.as_str().and_then(Kind::named).ok_or_else(|| {
                    self.no(format!(
                        "names settings.{name}.type = {written}, and a setting's type is string, \
                         boolean, output or outputs"
                    ))
                })?,
            };
            let of_the_channel = [CHANNEL, CHANNEL_SLUG].contains(&name.as_str());
            let given = (GIVEN.contains(&name.as_str()) && !of_the_channel)
                || VERSION.contains(&name.as_str())
                || name == ASKING;
            // A boolean and a list fill no placeholder, so either may bear
            // the name of one, as github_release's `files` does.
            if given && kind.fills() {
                return Err(self.no(format!(
                    "names settings.{name}, which timber gives as {{{{{name}}}}}, and a setting \
                     is named for no placeholder timber gives"
                )));
            }
            let default = match keys.get("default") {
                None => None,
                Some(default) => Some(self.default(name, kind, default)?),
            };
            settings.insert(name.clone(), Setting { kind, default });
        }
        Ok(settings)
    }

    /// The default of the setting `name`, of `kind`, as `value` writes it.
    fn default(&self, name: &str, kind: Kind, value: &toml::Value) -> Result<Typed, String> {
        let no = |said: String| {
            self.no(format!(
                "names settings.{name}.default, which is no {}, the type of settings.{name}{said}",
                kind.what()
            ))
        };
        match (kind, value) {
            (Kind::String, toml::Value::String(text)) => Ok(Typed::String(text.clone())),
            (Kind::Boolean, toml::Value::Boolean(b)) => Ok(Typed::Boolean(*b)),
            (Kind::Output, toml::Value::String(text)) => Ok(Typed::Output(OutputName::new(text))),
            (Kind::Outputs, toml::Value::Array(items)) => {
                outputs(items.iter().map(toml::Value::as_str))
                    .map(Typed::Outputs)
                    .map_err(|problem| no(format!(": {problem}")))
            }
            _ => Err(no(String::new())),
        }
    }

    pub fn env(&self, value: Option<&toml::Value>) -> Result<BTreeMap<String, String>, String> {
        let Some(value) = value else {
            return Ok(BTreeMap::new());
        };
        let no = || {
            self.no(
                "names env, which is no table of strings: env sets each variable it names to its \
                 text",
            )
        };
        value
            .as_table()
            .ok_or_else(no)?
            .iter()
            .map(|(name, text)| Ok((name.clone(), text.as_str().ok_or_else(no)?.to_string())))
            .collect()
    }

    fn folder(&self, value: Option<&toml::Value>) -> Result<Option<String>, String> {
        match value {
            None => Ok(None),
            Some(toml::Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(self.no(
                "names folder, which is no string: folder is the path inside the checkout its \
                 runs run in",
            )),
        }
    }

    /// The folder of state that `value` names, for a definition whose runs are made
    /// `at_revision`, as each of the repository's own are, none of whose worktrees
    /// outlives its apply.
    fn state(
        &self,
        value: Option<&toml::Value>,
        at_revision: bool,
    ) -> Result<Option<String>, String> {
        let Some(value) = value else {
            return Ok(None);
        };
        let Some(state) = value.as_str() else {
            return Err(self.no(
                "names state, which is no string: state is the path, inside the folder its runs \
                 run in, where its program keeps its state",
            ));
        };
        if !at_revision && self.origin != super::REPOSITORY {
            return Err(self.no(
                "names state and no at_revision = true: state is what a deploy in a worktree \
                 would lose, and its runs are made in the checkout",
            ));
        }
        Ok(Some(state.to_string()))
    }

    fn packages(&self, value: Option<&toml::Value>) -> Result<Option<Installer>, String> {
        let Some(value) = value else {
            return Ok(None);
        };
        value
            .as_str()
            .and_then(Installer::named)
            .map(Some)
            .ok_or_else(|| {
                self.no(format!(
                    "names packages = {value}, and packages is \"bun\", which installs the \
                     program's packages from its bun.lock before any run"
                ))
            })
    }

    /// The runs `value` lists, as `place` names them.
    pub fn runs(&self, value: &toml::Value, place: &str) -> Result<Vec<Run>, String> {
        let no_list = || {
            self.no(format!(
                "names {place}, which is no list of runs: a run is a list of strings, the program \
                 and its arguments"
            ))
        };
        let runs = value.as_array().ok_or_else(no_list)?;
        if runs.is_empty() {
            return Err(self.no(format!(
                "names {place} = [], and {place} is a list of one run or more"
            )));
        }
        runs.iter()
            .map(|run| {
                let run = strings(run).ok_or_else(|| {
                    self.no(format!(
                        "names a run in {place} that is no list of strings: a run is the program \
                         and its arguments, each a string"
                    ))
                })?;
                if run.is_empty() {
                    return Err(self.no(format!(
                        "names an empty run in {place}, and a run holds its program and its \
                         arguments"
                    )));
                }
                Ok(run)
            })
            .collect()
    }

    /// The arguments `value` gives `{{asking}}` in each case: a table
    /// holding at most `terminal` and `job`, each a list of strings.
    fn asking(&self, value: Option<&toml::Value>) -> Result<Asking, String> {
        let Some(value) = value else {
            return Ok(Asking::default());
        };
        let holds = "asking holds terminal, the arguments {{asking}} stands for where timber runs \
                     in a terminal, and job, those where it runs with none, as in a job, each a \
                     list of strings";
        let table = value
            .as_table()
            .ok_or_else(|| self.no(format!("names asking, which is no table: {holds}")))?;
        if let Some(key) = table.keys().find(|k| !ASKING_KEYS.contains(&k.as_str())) {
            return Err(self.no(format!("names asking.{key}, and {holds}")));
        }
        let list = |key: &str| -> Result<Vec<String>, String> {
            table.get(key).map_or(Ok(Vec::new()), |value| {
                strings(value).ok_or_else(|| {
                    self.no(format!(
                        "names asking.{key}, which is no list of strings, and {holds}"
                    ))
                })
            })
        };
        Ok(Asking {
            terminal: list("terminal")?,
            job: list("job")?,
        })
    }

    fn read(&self, value: Option<&toml::Value>) -> Result<Option<Read>, String> {
        let Some(value) = value else {
            return Ok(None);
        };
        let holds = "a read holds run, index and at, and may hold move";
        let table = value
            .as_table()
            .ok_or_else(|| self.no(format!("names read, which is no table: {holds}")))?;
        if let Some(key) = table.keys().find(|k| !READ_KEYS.contains(&k.as_str())) {
            return Err(self.no(format!(
                "names read.{key}, which a read does not hold: {holds}"
            )));
        }
        let wanting = |key: &str| self.no(format!("names read with no {key}, and {holds}"));
        let run = self.runs(table.get("run").ok_or_else(|| wanting("run"))?, "read.run")?;
        let pointer = |key: &str| -> Result<String, String> {
            match table.get(key) {
                None => Err(wanting(key)),
                Some(toml::Value::String(p)) if p.starts_with('/') => Ok(p.clone()),
                Some(toml::Value::String(p)) => Err(self.no(format!(
                    "names read.{key} = {p:?}, which is no JSON pointer: a pointer begins /"
                ))),
                Some(_) => Err(self.no(format!(
                    "names read.{key}, which is no string: a JSON pointer into the read's answer"
                ))),
            }
        };
        Ok(Some(Read {
            run,
            index: pointer("index")?,
            at: pointer("at")?,
            last_move: match table.contains_key("move") {
                true => Some(pointer("move")?),
                false => None,
            },
        }))
    }

    /// The code of timber's own `value` names, where it names one.
    fn code(&self, value: Option<&toml::Value>) -> Result<Option<&'static Declared>, String> {
        let Some(value) = value else {
            return Ok(None);
        };
        let holds = format!(
            "timber holds {}",
            listed(CODES.into_iter().map(|code| code.name))
        );
        let toml::Value::String(name) = value else {
            return Err(self.no(format!(
                "names code, which is no string: code names a code of timber's own, and {holds}"
            )));
        };
        code::declared(name).map(Some).ok_or_else(|| {
            self.no(format!(
                "names code = {name:?}, which is no code of timber's own: {holds}"
            ))
        })
    }

    /// Each run `value` names by its role, as `code` asks for them: every
    /// role it asks for and no other, each one run.
    fn roles(
        &self,
        value: Option<&toml::Value>,
        code: &Declared,
    ) -> Result<BTreeMap<String, Run>, String> {
        let roles = || listed(code.roles.iter().map(|role| role.name));
        let asks = || format!("the {} code asks for {}", code.name, roles());
        let Some(value) = value else {
            return Err(self.no(format!(
                "names code = {:?} and no runs: runs names each run the code asks for by its \
                 role, and {}",
                code.name,
                asks()
            )));
        };
        let table = value.as_table().ok_or_else(|| {
            self.no(format!(
                "names runs, which is no table: runs maps each role to its run, and {}",
                asks()
            ))
        })?;
        let mut runs = BTreeMap::new();
        for (name, run) in table {
            if code.role(name).is_none() {
                return Err(self.no(format!(
                    "names runs.{name}, a role the {} code does not ask for: it asks for {}",
                    code.name,
                    roles()
                )));
            }
            let run = strings(run).ok_or_else(|| {
                self.no(format!(
                    "names runs.{name}, which is no list of strings: a run is the program and \
                     its arguments, each a string"
                ))
            })?;
            if run.is_empty() {
                return Err(self.no(format!(
                    "names runs.{name} = [], and a run holds its program and its arguments"
                )));
            }
            runs.insert(name.clone(), run);
        }
        if let Some(role) = code.roles.iter().find(|role| !runs.contains_key(role.name)) {
            return Err(self.no(format!(
                "names runs with no {}, which the {} code asks for: it asks for {}",
                role.name,
                code.name,
                roles()
            )));
        }
        Ok(runs)
    }

    /// That `settings` holds each setting `code` reads, of the kind it
    /// reads it as.
    fn read_by(&self, code: &Declared, settings: &BTreeMap<String, Setting>) -> Result<(), String> {
        for (name, kind) in code.settings {
            match settings.get(*name) {
                Some(setting) if setting.kind == *kind => {}
                Some(setting) => {
                    return Err(self.no(format!(
                        "names settings.{name} of type {}, and the {} code reads {name} as a {}",
                        setting.kind.name(),
                        code.name,
                        kind.what()
                    )))
                }
                None => {
                    return Err(self.no(format!(
                        "names no settings.{name}, which the {} code reads as a {}",
                        code.name,
                        kind.what()
                    )))
                }
            }
        }
        Ok(())
    }

    /// Each placeholder of `text`, which stands in `place` as `named`
    /// names it, checked against `settings`.
    fn placeholders(
        &self,
        text: &str,
        named: &str,
        place: Place,
        settings: &BTreeMap<String, Setting>,
    ) -> Result<(), String> {
        let pieces = pieces(text)
            .ok_or_else(|| self.no(format!("names {{{{ with no }}}} in {named}: {text:?}")))?;
        let whole = pieces.len() == 1;
        for piece in pieces {
            let Piece::Placeholder(name) = piece else {
                continue;
            };
            let shown = format!("{{{{{name}}}}}");
            if name == ASKING && !(place == Place::Run && whole) {
                let inside = match whole {
                    true => String::new(),
                    false => format!(" inside {text:?}"),
                };
                return Err(self.no(format!(
                    "names {shown}{inside} in {named}, and {shown} stands as a whole argument of \
                     an apply's run alone, filling one argument for each item of asking.terminal \
                     or asking.job"
                )));
            }
            if let Place::Role(role) = place {
                if role.lists.contains(&name) && !whole {
                    return Err(self.no(format!(
                        "names {shown} inside {text:?} in {named}, and {shown} fills one argument \
                         for each of its items, so it stands as a whole argument"
                    )));
                }
            }
            match place {
                Place::Default if DEFAULTS.contains(&name) => {}
                Place::Default => {
                    return Err(self.no(format!(
                        "names {shown} in {named}, and a default names {{{{component}}}} and \
                         {{{{installation}}}} alone"
                    )))
                }
                _ if settings.get(name).is_some_and(|s| !s.kind.fills()) => {
                    return Err(self.no(format!(
                        "names {shown} in {named}, and settings.{name} is of type {}, and a \
                         placeholder names a string setting or an output setting alone",
                        settings[name].kind.name()
                    )))
                }
                _ if settings.contains_key(name) || GIVEN.contains(&name) => {}
                Place::Run if name == ASKING => {}
                Place::Role(role) if role.fills.contains(&name) => {}
                Place::Apply | Place::Run if VERSION.contains(&name) => {}
                Place::Role(role) if role.applies && VERSION.contains(&name) => {}
                Place::Unversioned | Place::Role(_) if VERSION.contains(&name) => {
                    return Err(self.no(format!(
                        "names {shown} in {named}, and {named} names no placeholder of the \
                         version, since timber asks what runs before it judges the version's \
                         claims"
                    )))
                }
                _ => {
                    return Err(self.no(format!(
                        "names {shown} in {named}, which is no setting and nothing timber gives: \
                         the settings are {}, timber gives every run {}, and an apply {}, and \
                         {} as a whole argument of its runs{}",
                        listed(settings.keys().map(String::as_str)),
                        listed(GIVEN.map(braced)),
                        listed(VERSION.map(braced)),
                        braced(ASKING),
                        match place {
                            Place::Role(role) if !role.fills.is_empty() => format!(
                                ", and its code fills {} in {named}",
                                listed(role.fills.iter().map(|name| braced(name)))
                            ),
                            _ => String::new(),
                        },
                    )))
                }
            }
        }
        Ok(())
    }
}

/// `name` as a placeholder is written: `{{name}}`.
pub(super) fn braced(name: &str) -> String {
    format!("{{{{{name}}}}}")
}

/// `value`'s strings, where it is a list of strings.
pub(super) fn strings(value: &toml::Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|item| item.as_str().map(str::to_string))
        .collect()
}

/// Names as an answer lists them: `none`, `a`, `a and b`, `a, b and c`.
pub(super) fn listed<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> String {
    let names: Vec<S> = names.into_iter().collect();
    let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
    match names.as_slice() {
        [] => "none".into(),
        [one] => (*one).into(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The definition `table` writes of the adapter `name`, written in
/// `origin`, or the words that make it unreadable, naming
/// `[adapters.<name>]`, `origin`, and the key or the placeholder.
pub fn read(table: &toml::Table, name: &str, origin: &str) -> Result<Definition, String> {
    read_of(table, name, origin, false)
}

/// [`read`] for a definition that timber ships, which alone may make a place,
/// a key or a sign-in.
pub fn read_own(table: &toml::Table, name: &str, origin: &str) -> Result<Definition, String> {
    read_of(table, name, origin, true)
}

fn read_of(table: &toml::Table, name: &str, origin: &str, own: bool) -> Result<Definition, String> {
    let reader = Reader {
        table: format!("[adapters.{name}]"),
        origin,
    };
    if let Some(key) = ["release", "tells"]
        .into_iter()
        .find(|key| table.contains_key(*key))
    {
        return Err(reader.no(format!(
            "names {key}, which defines an integration's adapter and no target's: the \
             repository's {POLICY_FILE} alone defines one, and an installation's target names \
             none"
        )));
    }
    if table.contains_key("drop") {
        return Err(reader.no(format!(
            "names drop, which is {PASS_ENV} now: remove drop, and write in {PASS_ENV} \
             {PASS_ENV_IN_PLACE_OF_DROP}"
        )));
    }
    let making = making::read(table, name, origin, own)?;
    let held = |key: &str| KEYS.contains(&key) || (own && MAKING_KEYS.contains(&key));
    if let Some(key) = table.keys().find(|k| !held(k)) {
        return Err(reader.no(format!(
            "names {key}, which a definition does not hold: a definition holds {}, and an \
             installation names no command line",
            listed(KEYS.into_iter())
        )));
    }
    let at_revision = reader.at_revision(table.get("at_revision"))?;
    let credentials = reader.credentials(table.get("credentials"))?;
    let pass_env = reader.pass_env(table.get(PASS_ENV))?;
    let settings = reader.settings(table.get("settings"))?;
    let env = reader.env(table.get("env"))?;
    let credential = reader.credential(table.get("credential"), credentials, &env)?;
    let folder = reader.folder(table.get("folder"))?;
    let state = reader.state(table.get("state"), at_revision)?;
    let packages = reader.packages(table.get("packages"))?;
    let code = reader.code(table.get("code"))?;
    let asking = reader.asking(table.get(ASKING))?;
    let (apply, read, runs) = match code {
        Some(code) => {
            for key in ["packages", "apply", ASKING, "read"] {
                if table.contains_key(key) {
                    return Err(reader.no(format!(
                        "names {key} beside code = {:?}: the {} code applies and reads through \
                         the runs it asks for by role, under runs",
                        code.name, code.name
                    )));
                }
            }
            let runs = reader.roles(table.get("runs"), code)?;
            reader.read_by(code, &settings)?;
            (Vec::new(), None, runs)
        }
        None => {
            if table.contains_key("runs") {
                return Err(reader.no(
                    "names runs and no code: runs names the runs of timber's code by role, and a \
                     definition with no code names its apply",
                ));
            }
            let apply =
                match table.get("apply") {
                    Some(apply) => reader.runs(apply, "apply")?,
                    None if making.place.is_some() => Vec::new(),
                    None => return Err(reader.no(
                        "names no apply, which is required where it names no code: the runs of \
                         the apply, in order, each the program and its arguments",
                    )),
                };
            (apply, reader.read(table.get("read"))?, BTreeMap::new())
        }
    };

    for (setting, Setting { default, .. }) in &settings {
        let default = match default {
            Some(Typed::String(default)) => default.as_str(),
            Some(Typed::Output(default)) => default.as_str(),
            _ => continue,
        };
        let named = format!("settings.{setting}.default");
        reader.placeholders(default, &named, Place::Default, &settings)?;
    }
    for (variable, text) in &env {
        let named = format!("env.{variable}");
        reader.placeholders(text, &named, Place::Apply, &settings)?;
    }
    if let Some(folder) = &folder {
        reader.placeholders(folder, "folder", Place::Unversioned, &settings)?;
    }
    if let Some(state) = &state {
        reader.placeholders(state, "state", Place::Unversioned, &settings)?;
    }
    if apply.iter().any(|run| run[0] == braced(ASKING)) {
        return Err(reader.no(format!(
            "names {} as the program of a run in apply, and it stands for arguments alone",
            braced(ASKING)
        )));
    }
    for text in apply.iter().flatten() {
        reader.placeholders(text, "apply", Place::Run, &settings)?;
    }
    for (key, items) in [("terminal", &asking.terminal), ("job", &asking.job)] {
        let named = format!("asking.{key}");
        for text in items {
            reader.placeholders(text, &named, Place::Apply, &settings)?;
        }
    }
    for text in read.iter().flat_map(|r| r.run.iter().flatten()) {
        reader.placeholders(text, "read", Place::Unversioned, &settings)?;
    }
    if let Some(code) = code {
        for (name, run) in &runs {
            let role = code
                .role(name)
                .expect("each role read is one the code asks for");
            let named = format!("runs.{name}");
            for text in run {
                reader.placeholders(text, &named, Place::Role(role), &settings)?;
            }
        }
    }
    Ok(Definition {
        name: name.to_string(),
        origin: origin.to_string(),
        at_revision,
        folder,
        state,
        packages,
        credentials,
        credential,
        pass_env,
        env,
        apply,
        asking,
        settings,
        read,
        code: code.map(|code| code.name.to_string()),
        runs,
        making,
    })
}

impl Definition {
    /// The host's variables that it says its programs may need.
    pub fn named(&self) -> impl Iterator<Item = &str> {
        self.pass_env.iter().map(String::as_str)
    }

    /// Whether an installation deploys by it: one that makes a place for keys
    /// alone names neither an apply nor a code.
    pub fn deploys(&self) -> bool {
        self.code.is_some() || !self.apply.is_empty()
    }

    /// Every string of the definition a placeholder may stand in: each
    /// run's, `asking`'s, its read's, each role's, `env`'s, `folder`'s and
    /// `state`'s.
    fn texts(&self) -> impl Iterator<Item = &String> {
        self.apply
            .iter()
            .flatten()
            .chain(self.asking.terminal.iter().chain(&self.asking.job))
            .chain(self.read.iter().flat_map(|read| read.run.iter().flatten()))
            .chain(self.runs.values().flatten())
            .chain(self.env.values())
            .chain(self.folder.iter())
            .chain(self.state.iter())
    }

    /// Whether any string of the definition names one of `placeholders`.
    pub fn names(&self, placeholders: &[&str]) -> bool {
        self.texts().any(|text| {
            pieces(text).is_some_and(|pieces| {
                pieces.iter().any(|piece| {
                    matches!(piece, Piece::Placeholder(name) if placeholders.contains(name))
                })
            })
        })
    }

    /// The variables `env` sets, which no credential may stand in.
    pub fn sets(&self) -> BTreeSet<&str> {
        self.env.keys().map(String::as_str).collect()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    const ORIGIN: &str = "the repository's .config/timber.toml";

    fn table(text: &str) -> toml::Table {
        toml::from_str(text).unwrap()
    }

    /// `tells` is refused as `release` is, alone or beside a target's keys,
    /// in the host's bindings file and in a target's definition alike.
    #[test]
    fn tells_is_no_key_of_a_targets_definition() {
        for (origin, beside) in [
            (ORIGIN, ""),
            (ORIGIN, "apply = [[\"tracker\", \"add\"]]\n"),
            ("the host's bindings file", "apply = [[\"tracker\"]]\n"),
        ] {
            let text = format!("{beside}[tells.deployment]\nprogram = [\"tracker\"]\n");
            let said = read(&table(&text), "tracker", origin).unwrap_err();
            for word in [
                "[adapters.tracker]",
                origin,
                "names tells, which defines an integration's adapter and no target's",
            ] {
                assert!(said.contains(word), "{said}");
            }
        }
    }

    /// A list and a boolean fill no placeholder, so either may bear the name
    /// of one that timber gives; a run that then names it is refused, as it
    /// is for each setting of those types.
    #[test]
    fn a_setting_that_fills_no_placeholder_may_bear_the_name_of_one() {
        let settings = "[settings]\nfiles = { type = \"outputs\" }\nat = { type = \"boolean\" }\n";
        let definition = read(
            &table(&format!(
                "apply = [[\"tool\", \"{{{{tag}}}}\"]]\n{settings}"
            )),
            "tool",
            ORIGIN,
        )
        .unwrap();
        assert_eq!(definition.settings["files"].kind, Kind::Outputs);
        assert_eq!(definition.settings["at"].kind, Kind::Boolean);
        let said = read(
            &table(&format!(
                "apply = [[\"tool\", \"{{{{files}}}}\"]]\n{settings}"
            )),
            "tool",
            ORIGIN,
        )
        .unwrap_err();
        assert!(said.contains("{{files}} in apply"), "{said}");
        assert!(said.contains("settings.files is of type outputs"), "{said}");
    }

    #[test]
    fn a_definition_reads_in_full() {
        let definition = read(
            &table(
                r#"
                at_revision = true
                folder = "{{folder}}"
                state = ".alchemy/state/{{stack}}/{{stage}}"
                packages = "bun"
                credentials = "value"
                credential = "CLOUDFLARE_API_TOKEN"
                pass_env = ["AWS_REGION", "TERM"]
                env = { ALCHEMY_HOME = "{{scratch}}", RELEASE = "{{tag}}" }
                apply = [["alchemy", "deploy", "{{program}}", "--stage", "{{stage}}", "{{asking}}"]]
                asking = { job = ["--yes"] }

                [settings]
                stage = {}
                stack = { default = "{{component}}" }
                folder = { default = "." }
                program = { default = "alchemy.run.ts" }
                draft = { type = "boolean", default = false }
                files = { type = "outputs", default = ["web.tar.gz", "web.sha256"] }
                pages = { type = "outputs" }

                [read]
                run = [["alchemy", "state", "read", "{{stack}}/{{stage}}/output", "--config", "{{program}}"]]
                index = "/timber/index"
                at = "/timber/at"
                "#,
            ),
            "alchemy",
            ORIGIN,
        )
        .unwrap();
        let setting = |default: Option<&str>| Setting {
            kind: Kind::String,
            default: default.map(|text| Typed::String(text.into())),
        };
        assert_eq!(
            definition,
            Definition {
                name: "alchemy".into(),
                origin: ORIGIN.into(),
                at_revision: true,
                folder: Some("{{folder}}".into()),
                state: Some(".alchemy/state/{{stack}}/{{stage}}".into()),
                packages: Some(Installer::Bun),
                credentials: Some(Handed::Value),
                credential: Some("CLOUDFLARE_API_TOKEN".into()),
                pass_env: vec!["AWS_REGION".into(), "TERM".into()],
                env: BTreeMap::from([
                    ("ALCHEMY_HOME".into(), "{{scratch}}".into()),
                    ("RELEASE".into(), "{{tag}}".into()),
                ]),
                apply: vec![[
                    "alchemy",
                    "deploy",
                    "{{program}}",
                    "--stage",
                    "{{stage}}",
                    "{{asking}}"
                ]
                .map(String::from)
                .to_vec()],
                asking: Asking {
                    terminal: Vec::new(),
                    job: vec!["--yes".into()],
                },
                settings: BTreeMap::from([
                    (
                        "files".into(),
                        Setting {
                            kind: Kind::Outputs,
                            default: Some(Typed::Outputs(vec![
                                OutputName::new("web.tar.gz"),
                                OutputName::new("web.sha256"),
                            ])),
                        },
                    ),
                    (
                        "draft".into(),
                        Setting {
                            kind: Kind::Boolean,
                            default: Some(Typed::Boolean(false)),
                        },
                    ),
                    ("folder".into(), setting(Some("."))),
                    (
                        "pages".into(),
                        Setting {
                            kind: Kind::Outputs,
                            default: None,
                        },
                    ),
                    ("program".into(), setting(Some("alchemy.run.ts"))),
                    ("stack".into(), setting(Some("{{component}}"))),
                    ("stage".into(), setting(None)),
                ]),
                read: Some(Read {
                    run: vec![[
                        "alchemy",
                        "state",
                        "read",
                        "{{stack}}/{{stage}}/output",
                        "--config",
                        "{{program}}"
                    ]
                    .map(String::from)
                    .to_vec()],
                    index: "/timber/index".into(),
                    at: "/timber/at".into(),
                    last_move: None,
                }),
                code: None,
                runs: BTreeMap::new(),
                making: Making::default(),
            }
        );
        assert_eq!(
            definition.sets(),
            BTreeSet::from(["ALCHEMY_HOME", "RELEASE"])
        );
    }

    /// A definition naming timber's code reads each run by its role, and
    /// names no apply and no read: the roles of the `github_release` code
    /// with the placeholders it fills there, a list among them standing
    /// as a whole argument (timber-meets-each-system-through-an-adapter).
    #[test]
    fn a_code_definition_reads_its_runs_by_role() {
        let roles = [
            (
                "tag",
                "[\"gh\", \"api\", \"repos/{{repository}}/git/ref/tags/{{ref}}\"]",
            ),
            ("tag_object", "[\"gh\", \"api\", \"{{object}}\"]"),
            ("latest", "[\"gh\", \"api\", \"latest\"]"),
            ("releases", "[\"gh\", \"api\", \"releases\"]"),
            (
                "tags",
                "[\"gh\", \"api\", \"{{repository_owner}}/{{repository_name}}\"]",
            ),
            ("release", "[\"gh\", \"release\", \"view\", \"{{tag}}\"]"),
            ("create", "[\"gh\", \"--notes-file\", \"{{notes}}\"]"),
            (
                "upload",
                "[\"gh\", \"release\", \"upload\", \"{{tag}}\", \"{{lacking}}\"]",
            ),
            ("publish", "[\"gh\", \"{{index}}\"]"),
            ("write", "[\"gh\", \"{{version}}\"]"),
            ("reference", "[\"gh\", \"refs/tags/{{major}}\"]"),
            (
                "set",
                "[\"gh\", \"{{repository_id}}\", \"{{before}}\", \"{{after}}\", \"{{major}}\"]",
            ),
        ];
        let mut text = "code = \"github_release\"\ncredentials = \"value\"\n\
                        credential = \"GH_TOKEN\"\n\
                        [settings]\nfiles = { type = \"outputs\" }\n\
                        draft = { type = \"boolean\", default = false }\n\
                        proof = { type = \"boolean\", default = false }\n[runs]\n"
            .to_string();
        for (role, run) in roles {
            text.push_str(&format!("{role} = {run}\n"));
        }
        let definition = read(&table(&text), "github_release", ORIGIN).unwrap();
        assert_eq!(definition.code.as_deref(), Some("github_release"));
        assert!(definition.apply.is_empty() && definition.read.is_none());
        assert_eq!(definition.credential.as_deref(), Some("GH_TOKEN"));
        let read: Vec<&str> = definition.runs.keys().map(String::as_str).collect();
        let mut asked: Vec<&str> = roles.iter().map(|(role, _)| *role).collect();
        asked.sort_unstable();
        assert_eq!(read, asked);
        assert_eq!(
            definition.runs["upload"],
            ["gh", "release", "upload", "{{tag}}", "{{lacking}}"]
        );
    }

    /// The settings a generated text names.
    const NAMES: [&str; 3] = ["stack", "stage", "files"];

    proptest! {
        /// A text is filled in its pieces: each `{{name}}` by its value as
        /// the value is written, whatever it holds, and the rest of the
        /// text as it is written; a text naming a placeholder no value is
        /// given for, or opening one it never closes, fills to nothing, so
        /// no run is handed a placeholder unfilled
        /// (timber-meets-each-system-through-an-adapter).
        #[test]
        fn a_text_is_filled_in_its_pieces(
            pieces in prop::collection::vec(
                prop_oneof!["[^{]{0,6}".prop_map(Err), (0..NAMES.len()).prop_map(Ok)],
                0..6,
            ),
            given in prop::array::uniform3(".{0,8}"),
        ) {
            let mut text = String::new();
            let mut expected = String::new();
            for piece in &pieces {
                match piece {
                    Err(literal) => {
                        text.push_str(literal);
                        expected.push_str(literal);
                    }
                    Ok(at) => {
                        text.push_str(&format!("{{{{{}}}}}", NAMES[*at]));
                        expected.push_str(&given[*at]);
                    }
                }
            }
            let mut values: BTreeMap<String, String> = NAMES
                .iter()
                .map(|name| name.to_string())
                .zip(given.iter().cloned())
                .collect();
            prop_assert_eq!(filled(&text, &values), Some(expected));
            prop_assert_eq!(filled(&format!("{text}{{{{stack"), &values), None);
            if let Some(Ok(at)) = pieces.iter().find(|piece| piece.is_ok()) {
                values.remove(NAMES[*at]);
                prop_assert_eq!(filled(&text, &values), None);
            }
        }
    }

    // Requirement: A definition names where its program keeps state on a disk

    /// The runs of the repository's own are made at the version's revision whatever
    /// it says, and a host's in the checkout where it names no `at_revision`.
    #[test]
    fn state_with_no_at_revision_is_refused_of_a_hosts_definition_alone() {
        let text = "state = \"state\"\napply = [[\"flyctl\", \"deploy\"]]\n";
        let said = read(&table(text), "fly", "/home/a/config.toml").unwrap_err();
        assert!(
            said.contains("names state and no at_revision = true"),
            "{said}"
        );
        let own = read(
            &table(text),
            "fly",
            crate::profiles::target::adapter::REPOSITORY,
        );
        assert_eq!(own.unwrap().state.as_deref(), Some("state"));
    }

    /// Every case of `wrong/definitions/` read as the repository's
    /// definition of `fly`, its answer compared with its snapshot
    /// (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn every_wrong_definition_is_refused_in_its_own_words() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/definitions/*.toml", |case| {
                let text = std::fs::read_to_string(case).unwrap();
                let read = read(&table(&text), "fly", ORIGIN);
                insta::assert_snapshot!(timber_fakes::wrong::answers([("read".to_string(), read)]));
            });
        });
    }
}
