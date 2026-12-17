//! The installation's `nix_cache` table, read at every operation of the
//! target: the cache, named once, by `attic`, the cache as attic's own
//! command names it, or by `cachix`, the cache's name on Cachix, with
//! `credential`, the name of the host's credential holding its token;
//! `closures`, the outputs whose artifacts name closures; where its
//! apply makes the list's paths, `build`, the one attribute of the flake
//! whose packages are keyed by system, such as `packages`, never a
//! system, which is the applying machine's own
//! (the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies);
//! and no other key, so no credential sits in the repository's file
//! (timber-keeps-no-credential, the-host-binds-its-seams-in-one-file).

use std::collections::BTreeSet;
use std::fmt;

use serde_json::{Map, Value};
use timber_seams::{Installation, OutputName, SeamError, SeamResult, Source};

use super::PROFILE;

/// The key naming an attic cache.
const ATTIC: &str = "attic";

/// The key naming a Cachix cache.
const CACHIX: &str = "cachix";

/// The key naming the host's credential a Cachix cache's token is in.
const CREDENTIAL: &str = "credential";

/// The key naming the closure outputs.
const CLOSURES: &str = "closures";

/// The key naming the flake attribute whose packages apply makes.
const BUILD: &str = "build";

/// Every key the table reads.
const KEYS: [&str; 5] = [ATTIC, CACHIX, CREDENTIAL, CLOSURES, BUILD];

/// The form attic's own command names a cache in.
pub(super) const CACHE_FORM: &str = "<server>:<cache>";

/// The cache a table names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Cache {
    /// An attic cache, `<server>:<cache>`, attic reading the server and
    /// the token from its own configuration on the host.
    Attic(String),
    /// A Cachix cache by its name on Cachix, its token in the host's
    /// credential `credential` names.
    Cachix { name: String, credential: String },
}

impl fmt::Display for Cache {
    /// The cache as an answer names it: `fleet:swancloud`, or `boomdrive
    /// on Cachix`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cache::Attic(attic) => f.write_str(attic),
            Cache::Cachix { name, .. } => write!(f, "{name} on Cachix"),
        }
    }
}

/// What an installation's table names: the cache, one or more closure
/// outputs, each once, and the flake attribute whose packages apply
/// makes, where it names one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Table {
    pub cache: Cache,
    pub closures: Vec<OutputName>,
    pub build: Option<String>,
}

/// An installation as an answer names it: by its name and its component.
pub(super) struct Named<'a>(pub &'a Installation);

impl fmt::Display for Named<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let installation = self.0;
        write!(
            f,
            "installation {} of {}",
            installation.name,
            installation.channel.component_name()
        )
    }
}

impl Table {
    /// `installation`'s settings read as the table, or unreadable naming
    /// the installation and the first key found wanting: one the target
    /// does not read; both caches, naming `cachix`; a `credential` beside
    /// `attic`; an `attic` that is not `<server>:<cache>`; a `cachix`
    /// that is no cache's name, or one with no `credential`; a
    /// `credential` that is no credential's name; a `closures` that
    /// names no output, or one twice; or a `build` that is no attribute's
    /// name. A table naming no cache is unreadable naming the table.
    pub fn read(installation: &Installation, source: &Source) -> SeamResult<Table> {
        let named = Named(installation);
        let table = || format!("the {PROFILE} table of {named}");
        let wanting = |key: &str, said: String| {
            SeamError::unreadable(source, format!("setting {key} of {named}"), Some(said))
        };
        let Some(settings) = installation.settings.as_object() else {
            return Err(SeamError::unreadable(
                source,
                table(),
                Some(format!(
                    "it is {}, and the {PROFILE} target reads a table naming its cache, by \
                     {ATTIC} or by {CACHIX} with {CREDENTIAL}, and {CLOSURES}, and {BUILD} where \
                     its apply makes the list's paths",
                    installation.settings
                )),
            ));
        };
        if let Some(key) = settings.keys().find(|k| !KEYS.contains(&k.as_str())) {
            return Err(wanting(
                key,
                format!(
                    "the {PROFILE} target reads {ATTIC}, or {CACHIX} with {CREDENTIAL}, and \
                     {CLOSURES}, and {BUILD} where its apply makes the list's paths, and no \
                     setting {key}; attic reads the cache's token from its \
                     own configuration on the host that pushes, and a Cachix cache's token is \
                     in the host's credential {CREDENTIAL} names"
                ),
            ));
        }
        let cache = match (settings.get(ATTIC), settings.get(CACHIX)) {
            (Some(_), Some(_)) => {
                return Err(wanting(
                    CACHIX,
                    format!(
                        "the table names {ATTIC} too, and names one cache, by {ATTIC} or by \
                         {CACHIX}"
                    ),
                ))
            }
            (None, None) => {
                return Err(SeamError::unreadable(
                    source,
                    table(),
                    Some(format!(
                        "it names no cache, by {ATTIC}, the cache as {CACHE_FORM}, or by \
                         {CACHIX}, the cache's name on Cachix, with {CREDENTIAL}"
                    )),
                ))
            }
            (Some(attic), None) => Cache::Attic(attic_of(attic, settings, &wanting)?),
            (None, Some(cachix)) => cachix_of(cachix, settings, &wanting)?,
        };
        let closures = match settings.get(CLOSURES) {
            None => {
                return Err(wanting(
                    CLOSURES,
                    format!("the table names no {CLOSURES}, the outputs that name closures"),
                ))
            }
            Some(Value::Array(closures)) => closures,
            Some(other) => {
                return Err(wanting(
                    CLOSURES,
                    format!("{CLOSURES} is {other}, and is a list of output names"),
                ))
            }
        };
        if closures.is_empty() {
            return Err(wanting(
                CLOSURES,
                format!("{CLOSURES} names no output, and names one or more"),
            ));
        }
        let mut seen = BTreeSet::new();
        let mut outputs = Vec::new();
        for closure in closures {
            let name = match closure {
                Value::String(name) if !name.is_empty() => name,
                other => {
                    return Err(wanting(
                        CLOSURES,
                        format!("{CLOSURES} holds {other}, which is no output's name"),
                    ))
                }
            };
            if !seen.insert(name) {
                return Err(wanting(CLOSURES, format!("{CLOSURES} names {name} twice")));
            }
            outputs.push(OutputName::new(name.as_str()));
        }
        let build = settings
            .get(BUILD)
            .map(|build| build_of(build, &wanting))
            .transpose()?;
        Ok(Table {
            cache,
            closures: outputs,
            build,
        })
    }
}

/// `build`, the name of one attribute of the flake whose packages are
/// keyed by system, such as `packages`: one or more letters, digits, `_`,
/// `-` and `'`, beginning with a letter or `_`, a Nix identifier and
/// never a path. One holding a `.` names a system too, which is the
/// applying machine's own.
fn build_of(build: &Value, wanting: &dyn Fn(&str, String) -> SeamError) -> SeamResult<String> {
    const BUILD_FORM: &str = "the name of one attribute of the flake whose packages are keyed by \
                              system, such as `packages`: one or more letters, digits, `_`, `-` \
                              and `'`, beginning with a letter or `_`";
    let build = match build {
        Value::String(build) => build,
        other => {
            return Err(wanting(
                BUILD,
                format!("{BUILD} is {other}, and is {BUILD_FORM}"),
            ))
        }
    };
    if build.contains('.') {
        return Err(wanting(
            BUILD,
            format!(
                "{BUILD} is {build:?}, and the system is the applying machine's own, so {BUILD} \
                 names one attribute of the flake, such as `packages`, and no system"
            ),
        ));
    }
    if let Some(problem) = build_problem(build) {
        return Err(wanting(
            BUILD,
            format!("{BUILD} is {build:?}, and is {BUILD_FORM}: {problem}"),
        ));
    }
    Ok(build.clone())
}

/// What keeps `build` from being a Nix identifier: nothing, a first
/// character that is no letter and no `_`, or a character that is no
/// letter, digit, `_`, `-` or `'`.
fn build_problem(build: &str) -> Option<String> {
    let mut chars = build.chars();
    let Some(first) = chars.next() else {
        return Some("it is empty".into());
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return Some(format!(
            "it begins {first:?}, which is no letter and no `_`"
        ));
    }
    chars
        .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '\'')))
        .map(|c| format!("it holds {c:?}, which is no letter, digit, `_`, `-` or `'`"))
}

/// An attic cache, `attic`, as `<server>:<cache>`, with no `credential`
/// beside it, since attic reads its token from its own configuration.
fn attic_of(
    attic: &Value,
    settings: &Map<String, Value>,
    wanting: &dyn Fn(&str, String) -> SeamError,
) -> SeamResult<String> {
    if settings.contains_key(CREDENTIAL) {
        return Err(wanting(
            CREDENTIAL,
            format!(
                "the table names {ATTIC}, and attic reads its token from its own configuration \
                 on the host that pushes, so an attic cache takes no {CREDENTIAL}"
            ),
        ));
    }
    let attic = match attic {
        Value::String(attic) => attic,
        other => {
            return Err(wanting(
                ATTIC,
                format!("{ATTIC} is {other}, and names the cache as {CACHE_FORM}"),
            ))
        }
    };
    if let Some(problem) = attic_problem(attic) {
        return Err(wanting(
            ATTIC,
            format!(
                "{ATTIC} is {attic:?}, and attic's own command names a cache {CACHE_FORM}: \
                 {problem}"
            ),
        ));
    }
    Ok(attic.clone())
}

/// A Cachix cache, `cachix`, by its name, with the `credential` its token
/// is in.
fn cachix_of(
    cachix: &Value,
    settings: &Map<String, Value>,
    wanting: &dyn Fn(&str, String) -> SeamError,
) -> SeamResult<Cache> {
    const NAME_FORM: &str = "the cache's name on Cachix, as `cachix push` takes it and never its \
                             address: one or more lowercase letters, digits and `-`, beginning \
                             with no `-`";
    let name = match cachix {
        Value::String(name) => name,
        other => {
            return Err(wanting(
                CACHIX,
                format!("{CACHIX} is {other}, and is {NAME_FORM}"),
            ))
        }
    };
    if let Some(problem) = cachix_problem(name) {
        return Err(wanting(
            CACHIX,
            format!("{CACHIX} is {name:?}, and is {NAME_FORM}: {problem}"),
        ));
    }
    const CREDENTIAL_FORM: &str = "the name of the host's credential holding the cache's token, \
                                   as its bindings file's [credentials] names it: a name with no \
                                   whitespace";
    let credential = match settings.get(CREDENTIAL) {
        None => {
            return Err(wanting(
                CREDENTIAL,
                format!(
                    "the table names {CACHIX} and no {CREDENTIAL}, {CREDENTIAL_FORM}, and a \
                     Cachix cache is pushed to with its own token alone"
                ),
            ))
        }
        Some(Value::String(credential)) => credential,
        Some(other) => {
            return Err(wanting(
                CREDENTIAL,
                format!("{CREDENTIAL} is {other}, and is {CREDENTIAL_FORM}"),
            ))
        }
    };
    let problem = if credential.is_empty() {
        Some("it is empty")
    } else if credential.chars().any(char::is_whitespace) {
        Some("it holds whitespace")
    } else {
        None
    };
    if let Some(problem) = problem {
        return Err(wanting(
            CREDENTIAL,
            format!("{CREDENTIAL} is {credential:?}, and is {CREDENTIAL_FORM}: {problem}"),
        ));
    }
    Ok(Cache::Cachix {
        name: name.clone(),
        credential: credential.clone(),
    })
}

/// What keeps `attic` from naming a cache as attic's own command names
/// one: no `:`, nothing before it or after it, a second one, or a
/// server beginning `-`, which attic would read as an option.
fn attic_problem(attic: &str) -> Option<&'static str> {
    let Some((server, cache)) = attic.split_once(':') else {
        return Some("it names no `:`");
    };
    if server.is_empty() {
        Some("it names no server before its `:`")
    } else if cache.is_empty() {
        Some("it names no cache after its `:`")
    } else if cache.contains(':') {
        Some("it names more than one `:`")
    } else if server.starts_with('-') {
        Some("its server begins `-`, which attic reads as an option")
    } else {
        None
    }
}

/// What keeps `name` from being a cache's name on Cachix: nothing, a
/// first `-`, which cachix would read as an option, or a character that
/// is no lowercase letter, digit or `-`, as an address's `:` and `.`.
fn cachix_problem(name: &str) -> Option<String> {
    if name.is_empty() {
        Some("it is empty".into())
    } else if name.starts_with('-') {
        Some("it begins `-`, which cachix reads as an option".into())
    } else {
        name.chars()
            .find(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-'))
            .map(|c| format!("it holds {c:?}, which is no lowercase letter, digit or `-`"))
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{ChannelId, ChannelName, ComponentName, InstallationName, Seam};

    use super::*;

    fn source() -> Source {
        Source::new(Seam::Target, PROFILE)
    }

    fn cache(settings: Value) -> Installation {
        Installation {
            name: InstallationName::new("cache"),
            channel: ChannelId::new(
                Some(ComponentName::new("swancloud-srv")),
                ChannelName::new("beta"),
            ),
            waits: false,
            settings,
        }
    }

    // Requirement: The table's build is one attribute of the flake

    /// The scenarios "Boomdrive's cache for one system" and "A build
    /// beside attic": `build` is read beside `cachix` and beside `attic`,
    /// and a table naming none reads none.
    #[test]
    fn a_build_is_read_beside_cachix_and_beside_attic() {
        let cachix = Table::read(
            &cache(serde_json::json!({
                "cachix": "boomdrive",
                "credential": "cachix-boomdrive",
                "closures": ["set-aarch64-darwin"],
                "build": "packages",
            })),
            &source(),
        )
        .unwrap();
        assert_eq!(
            cachix,
            Table {
                cache: Cache::Cachix {
                    name: "boomdrive".into(),
                    credential: "cachix-boomdrive".into(),
                },
                closures: vec![OutputName::new("set-aarch64-darwin")],
                build: Some("packages".into()),
            }
        );
        let attic = Table::read(
            &cache(serde_json::json!({
                "attic": "fleet:swancloud",
                "closures": ["swancloud-srv"],
                "build": "packages",
            })),
            &source(),
        )
        .unwrap();
        assert_eq!(
            attic,
            Table {
                cache: Cache::Attic("fleet:swancloud".into()),
                closures: vec![OutputName::new("swancloud-srv")],
                build: Some("packages".into()),
            }
        );
        let none = Table::read(
            &cache(serde_json::json!({
                "attic": "fleet:swancloud",
                "closures": ["swancloud-srv"],
            })),
            &source(),
        )
        .unwrap();
        assert_eq!(none.build, None);
    }

    // Requirement: A table that breaks its form is unreadable, naming the
    // key

    /// Each case of `wrong/`, a nix_cache table with one kind of refusal,
    /// read for its installation and the answer compared with its
    /// snapshot (wrong-input-is-one-table-of-cases-for-each-input).
    #[test]
    fn each_wrong_table_answers_as_its_snapshot() {
        insta::with_settings!({ prepend_module_to_snapshot => false }, {
            insta::glob!("wrong/*.toml", |case| {
                let read = Table::read(&cache(crate::wrong::settings(case)), &source());
                insta::assert_snapshot!(crate::wrong::answers([("read".to_string(), read)]));
            });
        });
    }
}
