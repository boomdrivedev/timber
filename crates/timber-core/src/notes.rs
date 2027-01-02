//! A version's notes: the commits the version is derived from, rendered
//! by the version rule's own tool, git-cliff, under the repository's own
//! template for it, the `cliff.toml` the version's revision holds, and
//! git-cliff's own default where it holds none; timber imposes no
//! template of its own
//! (the-version-is-derived-from-history-after-the-landing,
//! a-versions-notes-are-rendered-by-the-version-rules-tool). The release
//! is handed to the template as git-cliff's own run hands a tagged one:
//! the tag, the tagged commit and its time, the last release tag, and
//! each commit as the history holds it. Nothing timber hands it reads the
//! clock, the host, its environment or the checkout's path, so the same
//! revision renders the same notes on every host.

use git_cliff_core::changelog::Changelog;
use git_cliff_core::config::Config;
use git_cliff_core::embed::EmbeddedConfig;
use git_cliff_core::release::Release;
use git_cliff_core::CONFIG_FILES;
use timber_seams::{
    ComponentName, Revision, SeamError, SeamResult, Seams, Source, UnknownKey, Version,
};
use toml::{Table, Value};

// `derive` by its module's path: imported through the root's globs,
// which take in this module's own, the compiler cannot settle the
// attribute of the same name.
use crate::version::{derive, Derived, VersionsOf};
use crate::{also, declared_judged, At, History, Landed, Versioned, LOCAL};

/// What a version's notes were rendered from, as the drive store records it
/// with each publish (a-versions-notes-are-rendered-by-the-version-rules-tool).
pub type Noted = timber_seams::NotesFrom;

/// What `versioned`'s notes are rendered from: the last release tag as
/// the history spells it, and each commit's revision in the order the
/// history gives them.
pub fn noted_of(versioned: &Versioned) -> Noted {
    Noted {
        last: versioned.last.as_ref().map(|t| t.name.clone()),
        commits: versioned.since.iter().map(|c| c.revision.clone()).collect(),
    }
}

/// The ecosystem of a version's notes, reserved: no output is packed in
/// it.
pub use timber_seams::NOTES;

/// A version's notes as rendered: Markdown, ending in one newline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rendered {
    pub text: String,
}

impl Rendered {
    /// The bytes the store holds the notes as: the text, UTF-8.
    pub fn bytes(&self) -> &[u8] {
        self.text.as_bytes()
    }
}

/// The notes of `component` at `version`, tagged `tag` at `at`, rendered
/// from what `noted` names, the last release tag as the history spells
/// it and the commits the version was derived from, under the template
/// `at` holds (a-versions-notes-are-rendered-by-the-version-rules-tool).
/// A commit the history no longer holds, and git-cliff's words on the
/// template, make them unreadable naming the component and the version
/// (absent-refused-and-unreadable-are-three-answers).
pub fn render(
    history: &History,
    component: &ComponentName,
    version: &Version,
    tag: &str,
    at: &Revision,
    noted: &Noted,
) -> SeamResult<Rendered> {
    let what = format!("the notes of {component} {version}");
    let failed = |said: String| SeamError::unreadable(&Source::history(LOCAL), &what, Some(said));
    let config = template(history, at)?;

    let mut commits = Vec::new();
    for revision in &noted.commits {
        commits.push(history.cliff_commit(revision).map_err(|not| match not {
            SeamError::Absent(_) => SeamError::unreadable(
                &Source::history(LOCAL),
                format!("{what}, rendered from {revision}"),
                Some(format!("the history holds no commit {revision}")),
            ),
            not => not,
        })?);
    }
    // The history gives the newest first; git-cliff hands a release's
    // commits oldest first unless the template sorts them newest first.
    if config.git.sort_commits != "newest" {
        commits.reverse();
    }
    let tagged = history.cliff_commit(at)?;

    // A previous release, with no version where there is no last tag,
    // keeps a release with no commits rendered where the template renders
    // one always.
    let previous = Release {
        version: noted.last.clone(),
        ..Release::default()
    };
    let release = Release {
        version: Some(tag.to_string()),
        commit_id: Some(tagged.id),
        timestamp: Some(tagged.committer.timestamp),
        commits,
        previous: Some(Box::new(previous)),
        ..Release::default()
    };
    let changelog =
        Changelog::new(vec![release], config, None).map_err(|e| failed(e.to_string()))?;
    let mut out = Vec::new();
    changelog
        .generate(&mut out)
        .map_err(|e| failed(e.to_string()))?;
    let text = String::from_utf8(out).map_err(|e| failed(e.to_string()))?;
    Ok(Rendered {
        text: format!("{}\n", text.trim()),
    })
}

/// The commits `tag`'s notes were rendered from, derived again at `at`,
/// its landed revision, under the declarations its publish read, those at the
/// judging revision its landing names, or its own where it names none
/// (the-policy-is-read-from-a-landed-revision), as the publish of it
/// derived them: what a rebuild keeps, and what status renders a channel's
/// changelog from
/// (a-versions-notes-are-rendered-by-the-version-rules-tool,
/// the-version-is-derived-from-history-after-the-landing). That policy
/// is read as an older revision's, and each key that it is read without is
/// added to `unknown_keys`.
pub(crate) fn noted(
    seams: &Seams,
    history: &History,
    at: &Landed,
    component: &ComponentName,
    tag: &str,
    unknown_keys: &mut Vec<UnknownKey>,
) -> SeamResult<Noted> {
    let judging = at.judging();
    let absent = || {
        SeamError::absent(
            &Source::history(LOCAL),
            format!(
                "component {component} in the policy at {}",
                judging.revision()
            ),
        )
    };
    let policy = seams.policy.older();
    let declared = declared_judged(policy.as_ref(), &judging)?
        .declarations
        .ok_or_else(absent)?;
    also(unknown_keys, policy.unknown_keys(judging.revision())?);
    let found = declared
        .components
        .iter()
        .find(|c| c.name == *component)
        .ok_or_else(absent)?;
    let version = tag.strip_prefix(&found.prefix);
    let version = version.and_then(|version| semver::Version::parse(version).ok());
    let of = version.map_or(VersionsOf::Default, |version| VersionsOf::version(&version));
    match derive(history, at, &of, &declared.rule, found)? {
        Derived::Versioned(versioned) => Ok(noted_of(&versioned)),
        Derived::Unchanged { .. } => Err(SeamError::unreadable(
            &Source::history(LOCAL),
            format!("the commits the notes of {tag} were rendered from"),
            Some(format!(
                "no version of {component} is derived at {}",
                at.revision()
            )),
        )),
    }
}

/// Git-cliff's configuration as the repository keeps it at `at`: the
/// first file of git-cliff's own names its tree holds, laid over
/// git-cliff's default as git-cliff lays it, a table into a table and
/// every other value in place of the default's, and the default alone
/// where the tree holds none
/// (a-versions-notes-are-rendered-by-the-version-rules-tool). Never the
/// working tree's, the host's own configuration or its environment
/// (the-policy-is-read-from-a-landed-revision). A file that is not well
/// formed is unreadable naming it at `at`, with the parser's words.
fn template(history: &History, at: &Revision) -> SeamResult<Config> {
    let unreadable =
        |what: &str, said: String| SeamError::unreadable(&Source::history(LOCAL), what, Some(said));
    let mut what = "git-cliff's default configuration".to_string();
    let mut config = EmbeddedConfig::get_config()
        .map_err(|e| e.to_string())
        .and_then(|text| text.parse::<Table>().map_err(|e| e.to_string()))
        .map_err(|said| unreadable(&what, said))?;
    for file in CONFIG_FILES {
        match history.file(at, file) {
            Ok(bytes) => {
                what = format!("{file} at {at}");
                let own = String::from_utf8(bytes)
                    .map_err(|e| e.to_string())
                    .and_then(|text| text.parse::<Table>().map_err(|e| e.to_string()))
                    .map_err(|said| unreadable(&what, said))?;
                lay(&mut config, own);
                break;
            }
            Err(SeamError::Absent(_)) => {}
            Err(not) => return Err(not),
        }
    }
    Value::Table(config)
        .try_into()
        .map_err(|e: toml::de::Error| unreadable(&what, e.to_string()))
}

/// `over` laid on `under`: a table into the table under it, every other
/// value in place of what is under it.
fn lay(under: &mut Table, over: Table) {
    for (key, value) in over {
        match (under.get_mut(&key), value) {
            (Some(Value::Table(below)), Value::Table(above)) => lay(below, above),
            (_, value) => {
                under.insert(key, value);
            }
        }
    }
}
