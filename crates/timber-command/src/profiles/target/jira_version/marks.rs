//! The two marks that timber keeps in a project of Jira's: the line in a
//! version's description, which says whose the version is, and the marker, a
//! property of the project, which says what an installation runs.
//!
//! The versions alone cannot say what runs, since one with no issue is not
//! sent. The marker's key is `timber-` and the first 32 hexadecimal
//! characters of the SHA-256 of `<owner>/<name>/<component>/<installation>`,
//! as the Dash0 target names its own, so each installation of each
//! repository keeps one in a project. Jira's pages show no property.

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use timber_seams::{Digest, Installation, IssueKey, RepositoryName, Verified, Version};

/// The form of the marker's value.
pub(super) const FORM: &str = "timber/jira/v1";

/// What timber's line in a description begins with.
const LINE: &str = "timber: ";

/// How many hexadecimal characters of the SHA-256 the key holds.
const HASH_LEN: usize = 32;

/// How many issues that Jira does not hold the marker names.
const UNKNOWN: usize = 20;

/// Whose a mark is: the checkout's repository, and the installation by its
/// component and its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Whose {
    pub repository: String,
    component: String,
    installation: String,
}

/// A version of a [`Line`] or a [`Marker`]: its version and its index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Applying {
    pub index: Digest,
    pub version: Version,
}

impl Applying {
    pub fn of(version: &Verified) -> Applying {
        Applying {
            index: version.index().clone(),
            version: version.version().clone(),
        }
    }
}

/// Timber's line in the description of a version:
/// `timber: acme/shop cli/jira 1.2.0 sha256:4f2a…`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Line {
    pub repository: String,
    /// The component and the installation, with a `/` between them.
    pub installation: String,
    pub version: Version,
    pub index: Digest,
}

impl Line {
    /// The last line of `description` that has the form of timber's.
    pub fn read(description: &str) -> Option<Line> {
        description.lines().rev().find_map(Line::of)
    }

    fn of(line: &str) -> Option<Line> {
        let mut words = line.trim().strip_prefix(LINE)?.split(' ');
        let (repository, installation) = (words.next()?, words.next()?);
        let (version, index) = (words.next()?, words.next()?);
        let named = repository.contains('/') && installation.contains('/');
        (named && words.next().is_none()).then_some(())?;
        Some(Line {
            repository: repository.into(),
            installation: installation.into(),
            version: Version::new(version),
            index: Digest::parse(index).ok()?,
        })
    }

    /// `description` with this line, in place of each of timber's in it or
    /// below what a person wrote.
    pub fn in_description(&self, description: &str) -> String {
        let kept = description.lines().filter(|line| Line::of(line).is_none());
        let kept = kept.collect::<Vec<&str>>().join("\n");
        match kept.trim_end() {
            "" => self.to_string(),
            kept => format!("{kept}\n{self}"),
        }
    }
}

impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{LINE}{} {} {} {}",
            self.repository, self.installation, self.version, self.index
        )
    }
}

/// The value of the marker.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Marker {
    marker: String,
    repository: String,
    component: String,
    installation: String,
    /// What was applied in full, none before the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied: Option<Applied>,
    /// The version of an apply that is not finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applying: Option<Applying>,
}

/// A version applied in full, and what of it Jira was not sent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Applied {
    pub index: Digest,
    pub version: Version,
    /// The version's name in Jira, which its tag is.
    pub tag: String,
    /// When, as an RFC 3339 time.
    pub at: String,
    /// Whether the project has the version as one of its own.
    pub sent: bool,
    /// The first of the version's issues that Jira does not hold in the
    /// project, [`UNKNOWN`] at the most.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown: Vec<IssueKey>,
    /// How many there are beside those.
    #[serde(default, skip_serializing_if = "is_none")]
    pub more: usize,
}

fn is_none(number: &usize) -> bool {
    *number == 0
}

impl Applied {
    /// `version`, applied `at`, of whose issues in the project Jira does not
    /// hold `unknown`.
    pub fn of(version: &Verified, at: String, sent: bool, unknown: &[IssueKey]) -> Applied {
        Applied {
            index: version.index().clone(),
            version: version.version().clone(),
            tag: version.tag().into(),
            at,
            sent,
            unknown: unknown.iter().take(UNKNOWN).cloned().collect(),
            more: unknown.len().saturating_sub(UNKNOWN),
        }
    }

    /// Whether `other` says the same, whenever each was applied.
    pub fn says(&self, other: &Applied) -> bool {
        let at = other.at.clone();
        Applied { at, ..self.clone() } == *other
    }

    /// The one line that says what of the version `project` was not sent;
    /// none where it was sent whole.
    pub fn note(&self, project: &str) -> Option<String> {
        let tag = &self.tag;
        if self.unknown.is_empty() {
            return (!self.sent).then(|| {
                format!("{tag} was not sent to Jira since its commits name no issue of {project}")
            });
        }
        let unknown: Vec<String> = self.unknown.iter().map(ToString::to_string).collect();
        let unknown = unknown.join(", ");
        let more = match self.more {
            0 => String::new(),
            more => format!(" and {more} more"),
        };
        Some(match self.sent {
            true => format!(
                "Jira holds no issue {unknown}{more} in {project}, so {tag} is on the other \
                 issues of its commits alone"
            ),
            false => format!(
                "{tag} was not sent to Jira since Jira holds none of its issues in {project}: \
                 {unknown}{more}"
            ),
        })
    }
}

impl Whose {
    /// The marks of `installation` in the checkout of `repository`.
    pub fn of(repository: &RepositoryName, installation: &Installation) -> Whose {
        Whose {
            repository: format!("{}/{}", repository.owner, repository.name),
            component: installation.channel.component_name().to_string(),
            installation: installation.name.to_string(),
        }
    }

    /// The component and the installation, with a `/` between them.
    pub fn installation(&self) -> String {
        format!("{}/{}", self.component, self.installation)
    }

    /// The line of `version`.
    pub fn line(&self, version: &Verified) -> Line {
        Line {
            repository: self.repository.clone(),
            installation: self.installation(),
            version: version.version().clone(),
            index: version.index().clone(),
        }
    }

    /// Whether `line` names this repository and installation.
    pub fn is_of(&self, line: &Line) -> bool {
        line.repository == self.repository && line.installation == self.installation()
    }

    /// The marker's key among the project's properties.
    pub fn key(&self) -> String {
        let named = format!("{}/{}", self.repository, self.installation());
        let hash: String = Sha256::digest(named.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        format!("timber-{}", &hash[..HASH_LEN])
    }

    /// The marker that says `applied`, and `applying` where an apply is not
    /// finished.
    pub fn marker(&self, applied: Option<Applied>, applying: Option<Applying>) -> Marker {
        Marker {
            marker: FORM.into(),
            repository: self.repository.clone(),
            component: self.component.clone(),
            installation: self.installation.clone(),
            applied,
            applying,
        }
    }

    /// Whether `marker` is this one, or what it is instead.
    pub fn held(&self, marker: Marker) -> Result<Marker, String> {
        if marker.marker != FORM {
            return Err(format!("it is of another form than {FORM}"));
        }
        let ours = (&self.repository, &self.component, &self.installation);
        match (&marker.repository, &marker.component, &marker.installation) == ours {
            true => Ok(marker),
            false => Err("it names another installation".into()),
        }
    }
}

/// The marks of `installation`, as [`Whose::of`] names them, for a test.
#[cfg(test)]
pub(super) fn key_of(repository: &RepositoryName, installation: &Installation) -> String {
    let whose = Whose::of(repository, installation);
    assert_eq!(
        whose.installation(),
        super::table::Named(installation).to_string()
    );
    whose.key()
}
