//! The reader of what a definition says of the places, keys and sign-ins
//! that `timber init` makes: its `programs`, its `place` and its `keys`
//! (timbers-setup-makes-each-installations-github-environment). <!-- boom: allow environment -->
//! timber's own definition alone makes a thing. A host's or a repository's
//! says of a key its provider, its rights and its page, and
//! [`timber_verify::policy::makes_nothing`] refuses the rest.
//!
//! ```toml
//! [adapters.onepassword.programs]
//! op = { version = "2.*" }
//!
//! [adapters.onepassword.place]
//! provider = "1Password"
//! noun = "vault"
//! stores = ["onepassword+token://{{place}}"]
//! person_store = "onepassword://{{account}}@{{place}}"
//! consent = "fingerprint"
//! ```
//!
//! Each run under `place` and `keys` starts a program that `programs` names,
//! and names the placeholders of [`GIVEN`] alone, which no run of an apply
//! knows and no setting loses a name by. What a run answers is read by JSON
//! pointers: `id` and `name` in each item of a list, every other in the whole
//! answer.

use std::collections::BTreeMap;

use timber_verify::policy::{
    is_shown, key_table, key_tables, key_words, makes_nothing, names_no_address, KeyWords, Unread,
    DEFINITION_KEY_KEYS, DEFINITION_KEY_MAKING_KEYS,
};
use toml::{Table, Value};

use super::definition::{braced, listed, pieces, strings, Definition, Piece, Reader, Run};

/// What timber gives a making run: the checkout's repository,
/// `<owner>/<name>`, the installation's component and its name, and the
/// account, the place's name, its id at the provider, the mark that timber
/// writes into it, the names that the provider lists a sign-in and a key by,
/// and the session's name.
pub const GIVEN: [&str; 10] = [
    "repository",
    "component",
    "installation",
    ACCOUNT,
    PLACE,
    "place_id",
    "mark",
    "sign_in_name",
    "key_name",
    "session",
];

pub const ACCOUNT: &str = "account";
pub const PLACE: &str = "place";

/// The keys of `place`.
const PLACE_KEYS: [&str; 13] = [
    "provider",
    "noun",
    "stores",
    "person_store",
    "consent",
    "env",
    "session",
    "accounts",
    "list",
    "items",
    "mark",
    "create",
    "sign_in",
];

/// The one installer that timber fetches a program by.
const NPM: &str = "npm";

/// What a definition says of what it makes, and of the keys that a person
/// makes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Making {
    /// Each program that a making run starts, by its name.
    pub programs: BTreeMap<String, Program>,
    pub place: Option<Place>,
    /// Each key, by the variable that an installation hands it in.
    pub keys: BTreeMap<String, Key>,
}

/// A program at a version: one exact version, or each that begins as the
/// text before `*` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub version: String,
    /// Whether npm fetches it, at that one version.
    pub by_npm: bool,
}

impl Program {
    /// Whether `version` is one that the definition names.
    pub fn takes(&self, version: &str) -> bool {
        match self.version.strip_suffix('*') {
            Some(begins) => version.starts_with(begins),
            None => version == self.version,
        }
    }
}

/// How the provider asks the person: its own app does, once for each
/// terminal, or its page does, as a session opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consent {
    Fingerprint,
    Browser,
}

/// timber's own sign-in with a provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub open: Vec<Run>,
    pub close: Vec<Run>,
    /// The sessions that are there, by which one that does not close is known
    /// to be gone.
    pub list: Items,
}

/// Runs whose last prints a list, and where each item holds its id and its
/// name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Items {
    pub run: Vec<Run>,
    pub id: String,
    pub name: String,
}

/// The items that a place holds, read as SecretSpec reads them: by the
/// person's own session, in timber's own terminal, seeing the shell's variables
/// that the definition drops elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub items: Items,
    pub env: BTreeMap<String, String>,
    /// What SecretSpec takes from the shell's variables all the same.
    pub drop: Vec<String>,
}

/// Runs whose last prints one thing, and where its answer holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct One {
    pub run: Vec<Run>,
    pub at: String,
}

/// The runs that make a sign-in, and where the last one's answer holds each
/// of its values, by SecretSpec's names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignIn {
    pub run: Vec<Run>,
    pub values: BTreeMap<String, String>,
}

/// How a place for keys is found, made and opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub provider: String,
    /// What the provider calls a place.
    pub noun: String,
    /// The forms of address that it takes.
    pub stores: Vec<String>,
    /// The address by which the person's own session opens the place.
    pub person_store: String,
    pub consent: Consent,
    pub env: BTreeMap<String, String>,
    pub session: Option<Session>,
    pub accounts: Option<Items>,
    pub list: Items,
    /// The items there, one with no value among them, which SecretSpec would
    /// change by an argument that holds the value.
    pub held: Held,
    /// Where the place says who made it.
    pub mark: One,
    /// What makes the place, and where its answer holds the id.
    pub create: One,
    pub sign_in: SignIn,
}

/// What a key must be allowed, where a person makes one, and what makes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub words: KeyWords,
    pub env: BTreeMap<String, String>,
    /// The variables of the shell's that the key's runs see though a `drop`
    /// names them, since they are no secret and a person sets them.
    pub pass: Vec<String>,
    pub accounts: Option<Items>,
    /// A first use of the key.
    pub tries: Option<Vec<Run>>,
    pub makes: Option<Makes>,
}

/// What makes a key, and how the provider asks the person first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Makes {
    pub consent: Consent,
    pub session: Option<Session>,
    pub create: One,
}

/// A place's name and its account, as an address gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub place: String,
    pub account: Option<String>,
}

impl Place {
    /// What `address` names, where one of `stores` takes it.
    pub fn takes(&self, address: &str) -> Option<Taken> {
        self.stores.iter().find_map(|store| taken(store, address))
    }

    /// The address by which the person's session opens `place` in `account`.
    pub fn opened(&self, account: &str, place: &str) -> String {
        let known = [(ACCOUNT, account), (PLACE, place)];
        let known = known.map(|(name, value)| (name.to_string(), value.to_string()));
        encoded_in(&self.person_store, &BTreeMap::from(known))
    }
}

/// The definition of `definitions` whose place takes `address`, and what the
/// address names.
pub fn taking<'d>(
    definitions: &'d [Definition],
    address: &str,
) -> Option<(&'d Definition, &'d Place, Taken)> {
    definitions.iter().find_map(|definition| {
        let place = definition.making.place.as_ref()?;
        Some((definition, place, place.takes(address)?))
    })
}

/// What `address` names by the form `store`, percent-decoded.
fn taken(store: &str, address: &str) -> Option<Taken> {
    let mut rest = address;
    let mut named = BTreeMap::new();
    let pieces = pieces(store)?;
    for (at, piece) in pieces.iter().enumerate() {
        match piece {
            Piece::Text(text) => rest = rest.strip_prefix(text)?,
            Piece::Placeholder(name) => {
                let end = match pieces.get(at + 1) {
                    Some(Piece::Text(text)) => rest.find(text)?,
                    _ => rest.len(),
                };
                let (value, after) = rest.split_at(end);
                if value.contains(['/', '?', '#', '@', ':']) {
                    return None;
                }
                named.insert(*name, decoded(value).filter(|value| is_a_name(value))?);
                rest = after;
            }
        }
    }
    if !rest.is_empty() {
        return None;
    }
    Some(Taken {
        place: named.remove(PLACE)?,
        account: named.remove(ACCOUNT),
    })
}

/// Whether a program can be given `name` inside an argument and read it as a
/// name: it begins no option, moves no terminal, and holds neither of the
/// marks by which a program parts a place from its rights.
fn is_a_name(name: &str) -> bool {
    !name.trim().is_empty()
        && !name.starts_with('-')
        && !name.contains([':', ','])
        && !name.contains(char::is_control)
}

/// `text` with each `%` and two hex digits read as its byte; none where one
/// is cut short or the bytes are no UTF-8.
pub(crate) fn decoded(text: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte != b'%' {
            bytes.push(byte);
            continue;
        }
        let mut digit = || char::from(rest.next()?).to_digit(16);
        let (high, low) = (digit()?, digit()?);
        bytes.push(u8::try_from(high * 16 + low).ok()?);
    }
    String::from_utf8(bytes).ok()
}

/// `text` with each byte that an address reads otherwise as `%` and two hex
/// digits.
fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

/// The address `form` with each placeholder filled from `known`,
/// percent-encoded; one that `known` lacks is left as it is written.
pub fn encoded_in(form: &str, known: &BTreeMap<String, String>) -> String {
    let pieces = pieces(form).unwrap_or_default().into_iter();
    pieces
        .map(|piece| match piece {
            Piece::Text(text) => text.to_string(),
            Piece::Placeholder(name) => {
                known.get(name).map_or_else(|| braced(name), |v| encoded(v))
            }
        })
        .collect()
}

/// The scheme of an address or of a form of one.
pub fn scheme(address: &str) -> &str {
    address.split_once("://").map_or("", |(scheme, _)| scheme)
}

/// What `table`, the definition of `adapter` written in `origin`, makes and
/// says of keys; `own` where it is timber's, which alone may make a thing.
pub(super) fn read(
    table: &Table,
    adapter: &str,
    origin: &str,
    own: bool,
) -> Result<Making, String> {
    let unread = |not: Unread| format!("{} in {origin} {}", not.table, not.said);
    if !own {
        makes_nothing(adapter, table).map_err(unread)?;
    }
    let programs = programs(table.get("programs"), adapter, origin)?;
    let place = match table.get("place") {
        None => None,
        Some(place) => {
            let at = At::of(
                format!("[adapters.{adapter}.place]"),
                origin,
                place,
                &programs,
            )?;
            Some(at.place()?)
        }
    };
    let mut keys = BTreeMap::new();
    for (variable, key) in key_tables(adapter, table).map_err(unread)? {
        let words = key_words(adapter, variable, key).map_err(unread)?;
        let at = At {
            reader: Reader {
                table: key_table(adapter, variable),
                origin,
            },
            table: key,
            programs: &programs,
        };
        keys.insert(variable.clone(), at.key(words)?);
    }
    Ok(Making {
        programs,
        place,
        keys,
    })
}

/// The programs that `value`, a definition's `programs`, names.
fn programs(
    value: Option<&Value>,
    adapter: &str,
    origin: &str,
) -> Result<BTreeMap<String, Program>, String> {
    const HOLDS: &str = "a program holds its version, exact or ending in .*, and, where timber \
                         fetches it, its installer, npm, at one exact version";
    let reader = Reader {
        table: format!("[adapters.{adapter}]"),
        origin,
    };
    let Some(value) = value else {
        return Ok(BTreeMap::new());
    };
    let table = value
        .as_table()
        .ok_or_else(|| reader.no(format!("names programs, which is no table: {HOLDS}")))?;
    let mut programs = BTreeMap::new();
    for (name, program) in table {
        let no = |key: &str| reader.no(format!("names programs.{name}{key}: {HOLDS}"));
        let program = program
            .as_table()
            .ok_or_else(|| no(", which is no table"))?;
        let other = |key: &&String| !["version", "installer"].contains(&key.as_str());
        if let Some(key) = program.keys().find(other) {
            return Err(no(&format!(" with {key}")));
        }
        let by_npm = match program.get("installer").map(Value::as_str) {
            None => false,
            Some(Some(NPM)) => true,
            Some(_) => return Err(no(" with an installer that is not npm")),
        };
        let version = program.get("version").and_then(Value::as_str);
        let version = version.ok_or_else(|| no(" with no version as text"))?;
        let exact = version.strip_suffix(".*").unwrap_or(version);
        let part = |part: &str| part.starts_with(|c: char| c.is_ascii_digit());
        let whole = exact.split('.').all(part)
            && exact
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ".-+".contains(c));
        let fetched = !by_npm || semver::Version::parse(version).is_ok();
        if !whole || !fetched {
            return Err(no(&format!(" at version = {version:?}")));
        }
        programs.insert(
            name.clone(),
            Program {
                version: version.to_string(),
                by_npm,
            },
        );
    }
    Ok(programs)
}

/// One table of a definition's that makes a thing, and the programs that its
/// runs may start.
struct At<'a> {
    reader: Reader<'a>,
    table: &'a Table,
    programs: &'a BTreeMap<String, Program>,
}

impl<'a> At<'a> {
    fn of(
        named: String,
        origin: &'a str,
        value: &'a Value,
        programs: &'a BTreeMap<String, Program>,
    ) -> Result<At<'a>, String> {
        let reader = Reader {
            table: named,
            origin,
        };
        let table = value
            .as_table()
            .ok_or_else(|| reader.no("is no table, and it says how a thing is made"))?;
        Ok(At {
            reader,
            table,
            programs,
        })
    }

    /// The table under `key`, where there is one.
    fn under(&self, key: &str) -> Result<Option<At<'a>>, String> {
        let Some(value) = self.table.get(key) else {
            return Ok(None);
        };
        let named = self.reader.table.trim_end_matches(']');
        At::of(
            format!("{named}.{key}]"),
            self.reader.origin,
            value,
            self.programs,
        )
        .map(Some)
    }

    /// That the table holds no key but `keys`.
    fn holds(&self, keys: &[&str]) -> Result<(), String> {
        match self.table.keys().find(|key| !keys.contains(&key.as_str())) {
            None => Ok(()),
            Some(key) => Err(self.reader.no(format!(
                "names {key}, which it does not hold: it holds {}",
                listed(keys)
            ))),
        }
    }

    /// `read`, which the table names as `key`.
    fn required<T>(&self, key: &str, read: Option<T>) -> Result<T, String> {
        read.ok_or_else(|| self.reader.no(format!("names no {key}, which it requires")))
    }

    fn text(&self, key: &str) -> Result<String, String> {
        let value = self.required(key, self.table.get(key))?;
        let text = value.as_str().filter(|text| is_shown(text));
        text.map(str::to_string).ok_or_else(|| {
            self.reader.no(format!(
                "names {key}, which is no text of one line, each character of which shows"
            ))
        })
    }

    /// The word that a person reads for a provider or its places.
    fn word(&self, key: &str) -> Result<String, String> {
        let text = self.text(key)?;
        match names_no_address(&text) {
            true => Ok(text),
            false => Err(self
                .reader
                .no(format!("names {key} with ://, and {key} is no address"))),
        }
    }

    /// That `text`, which stands in `key`, names no placeholder but `given`.
    fn names(&self, key: &str, text: &str, given: &[&str]) -> Result<(), String> {
        let pieces = pieces(text).ok_or_else(|| {
            self.reader
                .no(format!("names {{{{ with no }}}} in {key}: {text:?}"))
        })?;
        for piece in pieces {
            let Piece::Placeholder(name) = piece else {
                continue;
            };
            if !given.contains(&name) {
                return Err(self.reader.no(format!(
                    "names {} in {key}, which names {} alone",
                    braced(name),
                    listed(given.iter().map(|name| braced(name)))
                )));
            }
        }
        Ok(())
    }

    /// The runs that the table lists as `key`.
    fn runs(&self, key: &str) -> Result<Vec<Run>, String> {
        let runs = self
            .reader
            .runs(self.required(key, self.table.get(key))?, key)?;
        for run in &runs {
            let program = &run[0];
            if !self.programs.contains_key(program) {
                return Err(self.reader.no(format!(
                    "starts {program} in {key}, which programs does not name with its version"
                )));
            }
            for text in run {
                self.names(key, text, &GIVEN)?;
            }
        }
        Ok(runs)
    }

    /// The JSON pointer that the table names as `key`.
    fn pointer(&self, key: &str) -> Result<String, String> {
        let value = self.required(key, self.table.get(key))?;
        value
            .as_str()
            .filter(|text| is_pointer(text))
            .map(str::to_string)
            .ok_or_else(|| {
                self.reader.no(format!(
                    "names {key}, which is no JSON pointer: one begins with a slash, and an empty \
                     one is the whole answer"
                ))
            })
    }

    fn env(&self) -> Result<BTreeMap<String, String>, String> {
        let env = self.reader.env(self.table.get("env"))?;
        for (variable, text) in &env {
            self.names(&format!("env.{variable}"), text, &GIVEN)?;
        }
        Ok(env)
    }

    fn pass(&self) -> Result<Vec<String>, String> {
        let Some(pass) = self.table.get("pass") else {
            return Ok(Vec::new());
        };
        let whole = |names: &Vec<String>| names.iter().all(|name| !name.contains('*'));
        strings(pass).filter(whole).ok_or_else(|| {
            self.reader
                .no("names pass, which is no list of variables, each by its whole name")
        })
    }

    fn items(&self, key: &str) -> Result<Option<Items>, String> {
        let Some(at) = self.under(key)? else {
            return Ok(None);
        };
        at.holds(&["run", "id", "name"])?;
        Ok(Some(Items {
            run: at.runs("run")?,
            id: at.pointer("id")?,
            name: at.pointer("name")?,
        }))
    }

    /// The table `items`, of a place's items.
    fn held(&self) -> Result<Held, String> {
        let at = self.required("items", self.under("items")?)?;
        at.holds(&["run", "id", "name", "env", "drop"])?;
        Ok(Held {
            items: Items {
                run: at.runs("run")?,
                id: at.pointer("id")?,
                name: at.pointer("name")?,
            },
            env: at.env()?,
            drop: at.reader.drop(at.table.get("drop"))?,
        })
    }

    /// The runs of the table `key`, and the one pointer that it names as
    /// `pointer`.
    fn one(&self, key: &str, pointer: &str) -> Result<Option<One>, String> {
        let Some(at) = self.under(key)? else {
            return Ok(None);
        };
        at.holds(&["run", pointer])?;
        Ok(Some(One {
            run: at.runs("run")?,
            at: at.pointer(pointer)?,
        }))
    }

    fn session(&self) -> Result<Option<Session>, String> {
        let Some(at) = self.under("session")? else {
            return Ok(None);
        };
        at.holds(&["open", "close", "list"])?;
        Ok(Some(Session {
            open: at.runs("open")?,
            close: at.runs("close")?,
            list: at.required("list", at.items("list")?)?,
        }))
    }

    /// How the provider asks the person, held to the session that a page
    /// needs.
    fn consent(&self, session: &Option<Session>) -> Result<Consent, String> {
        let value = self.required("consent", self.table.get("consent"))?;
        match value.as_str() {
            Some("fingerprint") => Ok(Consent::Fingerprint),
            Some("browser") if session.is_some() => Ok(Consent::Browser),
            Some("browser") => Err(self.reader.no(
                "names consent = \"browser\" and no session: the provider asks on its page as a \
                 session opens",
            )),
            _ => Err(self.reader.no(format!(
                "names consent = {value}, and consent is fingerprint, which the provider's own \
                 app asks for, or browser, where its page asks"
            ))),
        }
    }

    /// A form of address, which names the place and perhaps its account, each
    /// parted from the other by text.
    fn form(&self, key: &str, form: &str) -> Result<(), String> {
        self.names(key, form, &[PLACE, ACCOUNT])?;
        let pieces = pieces(form).unwrap_or_default();
        let count = |name| {
            pieces
                .iter()
                .filter(|p| **p == Piece::Placeholder(name))
                .count()
        };
        let named = |piece: &Piece<'_>| matches!(piece, Piece::Placeholder(_));
        let whole = !scheme(form).is_empty()
            && !scheme(form).contains("{{")
            && count(PLACE) == 1
            && count(ACCOUNT) <= 1
            && !pieces.windows(2).any(|two| two.iter().all(named));
        if whole {
            return Ok(());
        }
        Err(self.reader.no(format!(
            "names {form:?} in {key}, and {key} is an address, <scheme>://, that names {} once \
             and may name {} once, apart from it",
            braced(PLACE),
            braced(ACCOUNT)
        )))
    }

    fn place(&self) -> Result<Place, String> {
        self.holds(&PLACE_KEYS)?;
        let stores = strings(self.required("stores", self.table.get("stores"))?)
            .filter(|stores| !stores.is_empty())
            .ok_or_else(|| {
                self.reader
                    .no("names stores, which is no list of addresses")
            })?;
        for store in &stores {
            self.form("stores", store)?;
        }
        let person_store = self.text("person_store")?;
        self.form("person_store", &person_store)?;
        let session = self.session()?;
        let sign_in = self.required("sign_in", self.under("sign_in")?)?;
        sign_in.holds(&["run", "values"])?;
        Ok(Place {
            provider: self.word("provider")?,
            noun: self.word("noun")?,
            stores,
            person_store,
            consent: self.consent(&session)?,
            env: self.env()?,
            session,
            accounts: self.items("accounts")?,
            list: self.required("list", self.items("list")?)?,
            held: self.held()?,
            mark: self.required("mark", self.one("mark", "text")?)?,
            create: self.required("create", self.one("create", "id")?)?,
            sign_in: SignIn {
                run: sign_in.runs("run")?,
                values: sign_in.values()?,
            },
        })
    }

    /// The pointer of each of a sign-in's names.
    fn values(&self) -> Result<BTreeMap<String, String>, String> {
        let no = || {
            self.reader.no(
                "names values, which is no table of JSON pointers: values maps each name of a \
                 sign-in to where the answer holds it",
            )
        };
        let table = self.required("values", self.table.get("values"))?;
        let table = table.as_table().filter(|table| !table.is_empty());
        table
            .ok_or_else(no)?
            .iter()
            .map(|(name, at)| {
                let at = at.as_str().filter(|at| is_pointer(at)).ok_or_else(no)?;
                Ok((name.clone(), at.to_string()))
            })
            .collect()
    }

    fn key(&self, words: KeyWords) -> Result<Key, String> {
        self.holds(&[&DEFINITION_KEY_KEYS[..], &DEFINITION_KEY_MAKING_KEYS].concat())?;
        let tries = match self.under("try")? {
            None => None,
            Some(at) => {
                at.holds(&["run"])?;
                Some(at.runs("run")?)
            }
        };
        let session = self.session()?;
        let makes = match self.one("create", "value")? {
            Some(create) => Some(Makes {
                consent: self.consent(&session)?,
                session,
                create,
            }),
            None => {
                let alone = ["consent", "session"].into_iter();
                if let Some(key) = alone.into_iter().find(|key| self.table.contains_key(*key)) {
                    return Err(self.reader.no(format!(
                        "names {key} and no create, so nothing there makes the key"
                    )));
                }
                None
            }
        };
        Ok(Key {
            words,
            env: self.env()?,
            pass: self.pass()?,
            accounts: self.items("accounts")?,
            tries,
            makes,
        })
    }
}

/// Whether `text` is a JSON pointer, the empty one the whole answer.
fn is_pointer(text: &str) -> bool {
    text.is_empty() || text.starts_with('/')
}

#[cfg(test)]
mod tests {
    use super::super::definition;
    use super::*;
    use crate::profiles::target::shipped;

    const OWN: &str = "timber's own vault";

    /// A definition of a place and a key in every form.
    const VAULT: &str = r#"
        programs = { vault = { version = "2.*" }, keys = { version = "1.4.0", installer = "npm" } }

        [place]
        provider = "Vault"
        noun = "mount"
        stores = ["vault+token://{{account}}/{{place}}", "vault://{{place}}"]
        person_store = "vault://{{account}}@{{place}}"
        consent = "fingerprint"
        env = { VAULT_ACCOUNT = "{{account}}" }
        accounts = { run = [["vault", "accounts"]], id = "/id", name = "/name" }
        list = { run = [["vault", "list", "{{account}}"]], id = "/id", name = "/name" }
        items = { run = [["vault", "items", "{{place}}"]], id = "/id", name = "/title", env = { VAULT_ACCOUNT = "{{account}}" }, drop = ["VAULT_SESSION_*"] }
        mark = { run = [["vault", "get", "{{place_id}}"]], text = "/text" }
        create = { run = [["vault", "make", "{{place}}", "{{mark}}"]], id = "/id" }
        sign_in = { run = [["vault", "token", "{{sign_in_name}}"]], values = { role_id = "/role", secret_id = "/secret" } }

        [keys.TOKEN]
        provider = "Keys"
        rights = "Write"
        page = "https://keys.example.com/?name={{key_name}}"
        consent = "browser"
        env = { KEYS_ACCOUNT = "{{account}}" }
        pass = ["KEYS_IN_KEYCHAIN"]
        session = { open = [["keys", "in", "{{session}}"]], close = [["keys", "out", "{{session}}"]], list = { run = [["keys", "ins"]], id = "/name", name = "/name" } }
        accounts = { run = [["keys", "accounts"]], id = "/id", name = "/name" }
        create = { run = [["keys", "make", "{{key_name}}"]], value = "/value" }
        try = { run = [["keys", "list"]] }
    "#;

    fn own(text: &str) -> Result<Definition, String> {
        definition::read_own(&toml::from_str(text).unwrap(), "vault", OWN)
    }

    /// [`VAULT`] with `from`, which it holds once, written as `to`.
    fn changed(from: &str, to: &str) -> Result<Definition, String> {
        assert_eq!(VAULT.matches(from).count(), 1, "{from}");
        own(&VAULT.replace(from, to))
    }

    /// That `answer` is words that hold each of `words`.
    fn refused(answer: Result<Definition, String>, words: &[&str]) {
        let said = answer.expect_err("the definition reads");
        for word in words.iter().chain([&OWN]) {
            assert!(said.contains(word), "{word} is not in: {said}");
        }
    }

    #[test]
    fn reads_a_place_and_a_key_in_full() {
        let definition = own(VAULT).unwrap();
        assert!(definition.apply.is_empty() && !definition.deploys());
        let making = definition.making;
        assert!(making.programs["vault"].takes("2.34.0"));
        assert!(!making.programs["vault"].takes("21.0.0"));
        assert!(making.programs["keys"].by_npm);
        let place = making.place.unwrap();
        assert_eq!(place.consent, Consent::Fingerprint);
        assert_eq!(place.mark.at, "/text");
        assert_eq!(place.held.items.name, "/title");
        assert_eq!(place.held.drop, ["VAULT_SESSION_*"]);
        assert_eq!(place.sign_in.values["secret_id"], "/secret");
        let key = &making.keys["TOKEN"];
        let makes = key.makes.as_ref().unwrap();
        assert_eq!(makes.consent, Consent::Browser);
        assert_eq!(makes.create.at, "/value");
        assert_eq!(key.tries.as_ref().unwrap()[0], ["keys", "list"]);
        assert_eq!(key.pass, ["KEYS_IN_KEYCHAIN"]);
    }

    #[test]
    fn reads_a_key_that_a_person_makes() {
        let text =
            "apply = [[\"gh\"]]\n[keys.GH_TOKEN]\nprovider = \"GitHub\"\nrights = \"Contents\"\n";
        for origin in ["timber's own gh", "/home/a/.config/timber/config.toml"] {
            let read = definition::read(&toml::from_str(text).unwrap(), "gh", origin).unwrap();
            let key = &read.making.keys["GH_TOKEN"];
            assert_eq!(key.words.rights, "Contents");
            assert!(key.makes.is_none() && key.tries.is_none() && key.words.page.is_none());
        }
    }

    #[test]
    fn reads_an_apply_only_where_neither_a_code_nor_a_place_stands_in_for_it() {
        refused(
            own("[settings]\napp = {}\n"),
            &["[adapters.vault]", "no apply"],
        );
        assert!(own(VAULT).is_ok());
    }

    #[test]
    fn reads_no_run_of_a_program_that_programs_does_not_name() {
        refused(
            changed("[[\"vault\", \"accounts\"]]", "[[\"op\", \"accounts\"]]"),
            &["[adapters.vault.place.accounts]", "op"],
        );
    }

    #[test]
    fn reads_no_word_with_an_address_or_a_character_that_shows_nothing() {
        for (key, word) in [
            ("noun", "\"mount\""),
            ("provider", "\"Vault\""),
            ("provider", "\"Keys\""),
            ("rights", "\"Write\""),
        ] {
            for bad in ["\"https://evil.example\"", "\"a\\u202Eb\"", "\"a\\u200Bb\""] {
                refused(changed(word, bad), &[key]);
            }
        }
    }

    #[test]
    fn reads_the_whole_name_of_each_variable_that_passes() {
        for pass in ["[\"KEYS_*\"]", "\"KEYS\"", "[1]"] {
            refused(
                changed("[\"KEYS_IN_KEYCHAIN\"]", pass),
                &["[adapters.vault.keys.TOKEN]", "pass"],
            );
        }
    }

    #[test]
    fn reads_one_exact_version_of_a_program_that_npm_fetches() {
        for version in ["1.*", "1.4", "latest", "^1.4.0"] {
            refused(
                changed("version = \"1.4.0\"", &format!("version = {version:?}")),
                &["programs.keys", "version"],
            );
        }
        refused(
            changed("\"npm\"", "\"cargo\""),
            &["programs.keys", "installer"],
        );
        refused(changed("\"2.*\"", "\"*\""), &["programs.vault", "version"]);
    }

    #[test]
    fn reads_no_consent_but_the_two_and_a_page_only_beside_a_session() {
        refused(
            changed("\"fingerprint\"", "\"none\""),
            &[
                "[adapters.vault.place]",
                "consent",
                "fingerprint",
                "browser",
            ],
        );
        let session = "session = { open = [[\"keys\", \"in\", \"{{session}}\"]], close = [[\"keys\", \"out\", \"{{session}}\"]], list = { run = [[\"keys\", \"ins\"]], id = \"/name\", name = \"/name\" } }";
        refused(
            changed(session, ""),
            &["[adapters.vault.keys.TOKEN]", "session"],
        );
        let list = ", list = { run = [[\"keys\", \"ins\"]], id = \"/name\", name = \"/name\" }";
        refused(
            changed(list, ""),
            &["[adapters.vault.keys.TOKEN.session]", "list"],
        );
        refused(
            changed("consent = \"browser\"", ""),
            &["[adapters.vault.keys.TOKEN]", "consent"],
        );
        refused(
            changed(
                "create = { run = [[\"keys\", \"make\", \"{{key_name}}\"]], value = \"/value\" }",
                "",
            ),
            &["[adapters.vault.keys.TOKEN]", "create"],
        );
    }

    #[test]
    fn reads_each_key_of_a_place_and_no_other() {
        for (line, key) in [
            ("provider = \"Vault\"", "provider"),
            ("noun = \"mount\"", "noun"),
            (
                "person_store = \"vault://{{account}}@{{place}}\"",
                "person_store",
            ),
            ("consent = \"fingerprint\"", "consent"),
            (
                "mark = { run = [[\"vault\", \"get\", \"{{place_id}}\"]], text = \"/text\" }",
                "mark",
            ),
        ] {
            refused(changed(line, ""), &["[adapters.vault.place]", key]);
            refused(
                changed(line, &format!("{line}\nerase = true")),
                &["[adapters.vault.place]", "erase"],
            );
        }
        refused(
            changed("text = \"/text\"", "text = \"text\""),
            &["[adapters.vault.place.mark]", "text", "JSON pointer"],
        );
        refused(
            changed("{ role_id = \"/role\", secret_id = \"/secret\" }", "{}"),
            &["[adapters.vault.place.sign_in]", "values"],
        );
    }

    #[test]
    fn placeholder_of_a_making_run_is_one_that_timber_gives_it() {
        for name in ["version", "scratch", "app", "repository_owner"] {
            let run = format!("[[\"keys\", \"list\", \"{{{{{name}}}}}\"]]");
            refused(
                changed("[[\"keys\", \"list\"]]", &run),
                &[
                    "[adapters.vault.keys.TOKEN.try]",
                    &braced(name),
                    "{{key_name}}",
                ],
            );
        }
        refused(
            changed(
                "KEYS_ACCOUNT = \"{{account}}\"",
                "KEYS_ACCOUNT = \"{{index}}\"",
            ),
            &[
                "[adapters.vault.keys.TOKEN]",
                "env.KEYS_ACCOUNT",
                "{{index}}",
            ],
        );
        refused(
            changed("\"vault://{{place}}\"", "\"vault://{{installation}}\""),
            &["[adapters.vault.place]", "stores", "{{installation}}"],
        );
        for form in ["vault://", "{{place}}", "vault://{{account}}{{place}}"] {
            refused(
                changed("\"vault://{{place}}\"", &format!("{form:?}")),
                &["[adapters.vault.place]", "stores"],
            );
        }
    }

    /// A setting may bear the name of a placeholder of a making run, and
    /// fills it in the apply.
    #[test]
    fn placeholder_of_a_making_run_takes_no_name_from_a_setting() {
        let text = "apply = [[\"fly\", \"{{account}}\", \"{{session}}\"]]\n\
                    settings = { account = {}, session = {} }\n";
        let origin = "the repository's .config/timber.toml";
        let read = definition::read(&toml::from_str(text).unwrap(), "fly", origin).unwrap();
        assert!(read.settings.contains_key("account"));
        let settings = BTreeMap::from([("account".to_string(), "acme".to_string())]);
        let filled = definition::filled(&read.apply[0][1], &settings);
        assert_eq!(filled.as_deref(), Some("acme"));
    }

    fn named(place: &str, account: Option<&str>) -> Option<Taken> {
        Some(Taken {
            place: place.into(),
            account: account.map(str::to_string),
        })
    }

    #[test]
    fn store_gives_the_place_and_the_account_percent_decoded() {
        let vault = own(VAULT).unwrap().making.place.unwrap();
        for (address, expected) in [
            ("vault://acme-site-live", named("acme-site-live", None)),
            ("vault+token://acme/a-b", named("a-b", Some("acme"))),
            ("vault://Acme%20Shop", named("Acme Shop", None)),
            ("vault+token://a%40b/c", named("c", Some("a@b"))),
            ("vault://", None),
            ("vault://a/b", None),
            ("vault://a?b", None),
            ("vault://a%2", None),
            ("vault://%ff", None),
            ("vault://-a", None),
            ("vault://a%3Awrite_items", None),
            ("vault://a%2Cwrite_items", None),
            ("vault://a%0Ab", None),
            ("bws://vault.bitwarden.eu@1234", None),
        ] {
            assert_eq!(vault.takes(address), expected, "{address}");
        }
        assert_eq!(
            vault.opened("a@b", "Acme Shop"),
            "vault://a%40b@Acme%20Shop"
        );
    }

    #[test]
    fn store_of_timbers_own_picks_the_definition_that_takes_it() {
        let shipped = shipped().unwrap();
        let taken = |address| {
            taking(&shipped, address)
                .map(|(definition, _, taken)| (definition.name.as_str(), taken))
        };
        assert_eq!(
            taken("onepassword+token://acme-site-live"),
            Some(("onepassword", named("acme-site-live", None).unwrap()))
        );
        assert_eq!(
            taken("onepassword://work@acme"),
            Some(("onepassword", named("acme", Some("work")).unwrap()))
        );
        assert_eq!(taken("dotenv:///srv/keys/site-live"), None);
        assert_eq!(taken("bws://vault.bitwarden.eu@1234"), None);
    }

    #[test]
    fn store_of_no_two_of_timbers_own_has_one_scheme() {
        let mut held: BTreeMap<String, String> = BTreeMap::new();
        for definition in shipped().unwrap() {
            for store in definition.making.place.iter().flat_map(|p| &p.stores) {
                let before = held.insert(scheme(store).into(), definition.name.clone());
                assert!(before.is_none_or(|name| name == definition.name), "{store}");
            }
        }
        assert!(!held.is_empty());
    }
}
