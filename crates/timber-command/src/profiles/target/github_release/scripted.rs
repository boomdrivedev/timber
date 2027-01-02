//! A GitHub that answers as a test sets, in place of the definition's
//! runs of `gh`, so the code's refusals, its order of steps, current,
//! report and the target group run in `check-subcutaneous` over the adapter on
//! timber's own definition. It holds the repository's tags, each as a
//! ref with its own object id and the commit it names, its releases with
//! their assets and digests, and which release is latest, in memory. It
//! moves a ref only from the object a move names, as GitHub's `updateRefs`
//! does. An immutable release takes no asset, as GitHub refuses one.
//! Any operation fails with words a test gives, and every
//! operation whose runs the adapter hands a token a test names fails with
//! that token's words; every operation asked is recorded in order, with
//! the token the operation hands its runs in `GH_TOKEN`. A write's notes
//! are what the file the operation hands its runs holds.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use timber_seams::{Digest, Revision, SeamError, SeamResult, Source};

use super::gh::{Asset, At, Backend, Latest, Listed, Reference, Release, Tagged};

/// When GitHub says each release it publishes was last updated.
pub(super) const CLOCK: &str = "2026-11-18T20:22:59Z";

/// The repository's node id, as GitHub answers it with a ref.
pub(super) const NODE: &str = "R_kgDOscripted";

/// An operation asked, with what it was asked of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Asked {
    /// A read of this tag's commit.
    Tag(String),
    /// A read of this tag's release.
    Release(String),
    /// A draft of this tag made, holding these notes.
    Create { tag: String, notes: String },
    /// These assets, by name, uploaded to this tag's release.
    Upload { tag: String, assets: Vec<String> },
    /// This tag's release published, holding these notes.
    Publish { tag: String, notes: String },
    /// This tag's release titled by it and holding these notes, nothing
    /// more of it written.
    Write { tag: String, notes: String },
    /// A read of this tag's ref.
    Reference(String),
    /// This tag set to `after`, from the object `before`, or from none.
    Set {
        tag: String,
        before: Option<String>,
        after: String,
    },
    /// A list of every tag.
    Tags,
    /// A list of every release.
    Releases,
    /// A read of the release marked latest.
    Latest,
}

impl Asked {
    /// The operation's name, as a test lists what ran.
    pub fn name(&self) -> &'static str {
        match self {
            Asked::Tag(_) => "tag",
            Asked::Release(_) => "release",
            Asked::Create { .. } => "create",
            Asked::Upload { .. } => "upload",
            Asked::Publish { .. } => "publish",
            Asked::Write { .. } => "write",
            Asked::Reference(_) => "reference",
            Asked::Set { .. } => "set",
            Asked::Tags => "tags",
            Asked::Releases => "releases",
            Asked::Latest => "latest",
        }
    }
}

/// A release as the scripted GitHub holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Held {
    pub draft: bool,
    pub immutable: bool,
    pub prerelease: bool,
    pub title: String,
    pub notes: String,
    pub assets: BTreeMap<String, Asset>,
    pub updated_at: Option<String>,
}

impl Held {
    /// A release of `tag` holding `notes` and no asset, published or a
    /// draft.
    pub fn of(tag: &str, notes: &str, draft: bool) -> Held {
        Held {
            draft,
            immutable: false,
            prerelease: false,
            title: tag.into(),
            notes: notes.into(),
            assets: BTreeMap::new(),
            updated_at: (!draft).then(|| "2026-11-01T00:00:00Z".into()),
        }
    }

    /// The release as GitHub says it was last updated at `at`.
    pub fn updated(mut self, at: &str) -> Held {
        self.updated_at = Some(at.into());
        self
    }

    /// The release as GitHub locks it at its publish.
    pub fn locked(mut self) -> Held {
        self.immutable = true;
        self
    }

    /// The release holding `bytes` uploaded as the asset `name`.
    pub fn with(mut self, name: &str, bytes: &[u8]) -> Held {
        self.assets.insert(
            name.into(),
            Asset {
                name: name.into(),
                state: "uploaded".into(),
                digest: Some(Digest::of(bytes)),
            },
        );
        self
    }
}

/// A tag as GitHub holds it: the object id its ref names, its own, and
/// the commit that peels to.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Ref {
    id: Revision,
    commit: Revision,
}

impl Ref {
    /// A plain ref at `commit`, as a push or a move makes one.
    fn at(commit: &Revision) -> Ref {
        Ref {
            id: commit.clone(),
            commit: commit.clone(),
        }
    }
}

#[derive(Default)]
struct State {
    tags: BTreeMap<String, Ref>,
    moves: BTreeMap<String, Revision>,
    releases: BTreeMap<String, Held>,
    latest: Option<String>,
    /// The bytes of each asset uploaded, by their digest.
    bytes: BTreeMap<Digest, Vec<u8>>,
    fails: BTreeMap<&'static str, String>,
    refused: BTreeMap<String, String>,
    asked: Vec<(Asked, String)>,
}

/// The scripted GitHub; a clone shares its state.
#[derive(Clone)]
pub(super) struct Scripted {
    state: Rc<RefCell<State>>,
    source: Source,
}

impl Scripted {
    pub fn new(source: &Source) -> Scripted {
        Scripted {
            state: Rc::default(),
            source: source.clone(),
        }
    }

    /// GitHub holds `tag` at `revision`, as a publish pushed it.
    pub fn holds_tag(&self, tag: &str, revision: &str) {
        let mut state = self.state.borrow_mut();
        state
            .tags
            .insert(tag.into(), Ref::at(&Revision::new(revision)));
    }

    /// GitHub holds the major version tag `name` at `commit`, a plain ref,
    /// as an earlier apply or a hand set it.
    pub fn holds_major(&self, name: &str, commit: &str) {
        self.holds_tag(name, commit);
    }

    /// The tag `name` moves to `commit` once a read of its ref has
    /// answered, before any move the reader runs, as a hand or another
    /// apply may move it.
    pub fn moves_after_read(&self, name: &str, commit: &str) {
        let mut state = self.state.borrow_mut();
        state.moves.insert(name.into(), Revision::new(commit));
    }

    /// The commit the tag `name` names, where GitHub holds it.
    pub fn major(&self, name: &str) -> Option<String> {
        let state = self.state.borrow();
        state.tags.get(name).map(|held| held.commit.to_string())
    }

    /// Whether `tag`'s release is published; false where it is a draft or
    /// there is none.
    pub fn published(&self, tag: &str) -> bool {
        self.release_of(tag).is_some_and(|release| !release.draft)
    }

    /// The tag of each release GitHub holds published, none of them drafts.
    pub fn published_tags(&self) -> Vec<String> {
        let state = self.state.borrow();
        let published = state.releases.iter().filter(|(_, held)| !held.draft);
        published.map(|(tag, _)| tag.clone()).collect()
    }

    /// GitHub holds `release` of `tag`, as a hand or an earlier apply left
    /// it.
    pub fn holds_release(&self, tag: &str, release: Held) {
        self.state.borrow_mut().releases.insert(tag.into(), release);
    }

    /// GitHub marks `tag`'s release latest.
    pub fn marks_latest(&self, tag: &str) {
        self.state.borrow_mut().latest = Some(tag.into());
    }

    /// `tag`'s release as GitHub holds it, where it holds one.
    pub fn release_of(&self, tag: &str) -> Option<Held> {
        self.state.borrow().releases.get(tag).cloned()
    }

    /// The bytes that an apply uploaded as the asset `name` of `tag`'s
    /// release, where it holds such an asset.
    pub fn uploaded(&self, tag: &str, name: &str) -> Option<Vec<u8>> {
        let digest = self.release_of(tag)?.assets.get(name)?.digest.clone()?;
        self.state.borrow().bytes.get(&digest).cloned()
    }

    /// GitHub locks `tag`'s release, as it does a publish where the
    /// repository asks for immutable releases.
    pub fn locks(&self, tag: &str) {
        let held = self.release_of(tag).expect("a release to lock");
        self.holds_release(tag, held.locked());
    }

    /// The tag of the release GitHub marks latest, where it marks one.
    pub fn latest_tag(&self) -> Option<String> {
        self.state.borrow().latest.clone()
    }

    /// Every asking of `operation`, by its name in [`Asked::name`], fails,
    /// `gh` saying `words`.
    pub fn fails(&self, operation: &'static str, words: &str) {
        let mut state = self.state.borrow_mut();
        state.fails.insert(operation, words.into());
    }

    /// Every operation handed `token` fails, `gh` saying `words`.
    pub fn refuses(&self, token: &str, words: &str) {
        let mut state = self.state.borrow_mut();
        state.refused.insert(token.into(), words.into());
    }

    /// Every operation asked, in order.
    pub fn asked(&self) -> Vec<Asked> {
        let state = self.state.borrow();
        state.asked.iter().map(|(asked, _)| asked.clone()).collect()
    }

    /// The names of every operation asked, in order.
    pub fn ran(&self) -> Vec<&'static str> {
        let state = self.state.borrow();
        state.asked.iter().map(|(asked, _)| asked.name()).collect()
    }

    /// The token each operation asked was handed, in order.
    pub fn tokens(&self) -> Vec<String> {
        let state = self.state.borrow();
        state.asked.iter().map(|(_, token)| token.clone()).collect()
    }

    /// `asked` recorded with the token the operation hands its runs in
    /// `GH_TOKEN`, then the words it fails with, where it fails: for its
    /// token, or as the test set it to.
    fn ask(&self, asked: Asked, at: &At<'_>) -> SeamResult<()> {
        let name = asked.name();
        let mut state = self.state.borrow_mut();
        let token = at
            .roles
            .handed("GH_TOKEN")
            .map(|token| token.to_string_lossy().into_owned())
            .unwrap_or_default();
        state.asked.push((asked, token.clone()));
        let what = format!("gh {name} in github.com/{}", at.repository);
        let words = state.refused.get(&token).or_else(|| state.fails.get(name));
        match words {
            Some(words) => Err(SeamError::unreadable(
                &self.source,
                what,
                Some(words.clone()),
            )),
            None => Ok(()),
        }
    }

    /// The notes the operation hands its runs, as the file holds them.
    fn notes(at: &At<'_>) -> String {
        let file = at.roles.notes().expect("an apply hands its runs the notes");
        fs::read_to_string(file).unwrap()
    }

    /// Unreadable as `gh` would be where a release a write names is not
    /// there.
    fn not_found(&self, tag: &str) -> SeamError {
        SeamError::unreadable(
            &self.source,
            format!("gh release of {tag}"),
            Some("release not found".into()),
        )
    }
}

impl Backend for Scripted {
    fn tag(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Revision>> {
        self.ask(Asked::Tag(tag.into()), at)?;
        Ok(self.state.borrow().tags.get(tag).map(|r| r.commit.clone()))
    }

    fn release(&self, at: &At<'_>, tag: &str) -> SeamResult<Option<Release>> {
        self.ask(Asked::Release(tag.into()), at)?;
        Ok(self.release_of(tag).map(|held| Release {
            draft: held.draft,
            immutable: held.immutable,
            assets: held.assets.into_values().collect(),
        }))
    }

    fn create(&self, at: &At<'_>, tag: &str) -> SeamResult<()> {
        let notes = Scripted::notes(at);
        let asked = Asked::Create {
            tag: tag.into(),
            notes: notes.clone(),
        };
        self.ask(asked, at)?;
        let mut state = self.state.borrow_mut();
        assert!(
            state.tags.contains_key(tag),
            "a draft was made of {tag}, which GitHub does not hold"
        );
        assert!(
            !state.releases.contains_key(tag),
            "a second release was made of {tag}"
        );
        state
            .releases
            .insert(tag.into(), Held::of(tag, &notes, true));
        Ok(())
    }

    fn upload(&self, at: &At<'_>, tag: &str, files: &[&Path]) -> SeamResult<()> {
        let name = |file: &Path| file.file_name().unwrap().to_string_lossy().into_owned();
        let names = files.iter().map(|file| name(file)).collect();
        let asked = Asked::Upload {
            tag: tag.into(),
            assets: names,
        };
        self.ask(asked, at)?;
        let mut state = self.state.borrow_mut();
        let State {
            releases,
            bytes: kept,
            ..
        } = &mut *state;
        let Some(release) = releases.get_mut(tag) else {
            return Err(self.not_found(tag));
        };
        if release.immutable {
            return Err(SeamError::unreadable(
                &self.source,
                format!("gh upload in github.com/{}", at.repository),
                Some("HTTP 422: Cannot upload assets to an immutable release.".into()),
            ));
        }
        for file in files {
            let bytes = fs::read(file).unwrap();
            let digest = Digest::of(&bytes);
            let held = Asset {
                name: name(file),
                state: "uploaded".into(),
                digest: Some(digest.clone()),
            };
            release.assets.insert(name(file), held);
            kept.insert(digest, bytes);
        }
        Ok(())
    }

    fn publish(&self, at: &At<'_>, tag: &str) -> SeamResult<()> {
        let notes = Scripted::notes(at);
        let asked = Asked::Publish {
            tag: tag.into(),
            notes: notes.clone(),
        };
        self.ask(asked, at)?;
        let mut state = self.state.borrow_mut();
        assert!(
            state.tags.contains_key(tag),
            "a release of {tag} was published, which GitHub does not hold"
        );
        let Some(release) = state.releases.get_mut(tag) else {
            return Err(self.not_found(tag));
        };
        release.draft = false;
        release.prerelease = false;
        release.title = tag.into();
        release.notes = notes;
        release.updated_at = Some(CLOCK.into());
        state.latest = Some(tag.into());
        Ok(())
    }

    fn write(&self, at: &At<'_>, tag: &str) -> SeamResult<()> {
        let notes = Scripted::notes(at);
        let asked = Asked::Write {
            tag: tag.into(),
            notes: notes.clone(),
        };
        self.ask(asked, at)?;
        let mut state = self.state.borrow_mut();
        assert!(
            state.tags.contains_key(tag),
            "a release of {tag} was written, which GitHub does not hold"
        );
        let Some(release) = state.releases.get_mut(tag) else {
            return Err(self.not_found(tag));
        };
        // Its draft state, its prerelease mark and the latest mark stay as
        // they were; GitHub dates the edit.
        release.title = tag.into();
        release.notes = notes;
        release.updated_at = Some(CLOCK.into());
        Ok(())
    }

    fn reference(&self, at: &At<'_>, name: &str) -> SeamResult<Reference> {
        self.ask(Asked::Reference(name.into()), at)?;
        let mut state = self.state.borrow_mut();
        let read = Reference {
            repository: NODE.into(),
            oid: state.tags.get(name).map(|r| r.id.clone()),
        };
        if let Some(commit) = state.moves.remove(name) {
            state.tags.insert(name.into(), Ref::at(&commit));
        }
        Ok(read)
    }

    fn set(&self, at: &At<'_>, reference: &Reference, name: &str, to: &Revision) -> SeamResult<()> {
        let asked = Asked::Set {
            tag: name.into(),
            before: reference.oid.as_ref().map(|oid| oid.to_string()),
            after: to.to_string(),
        };
        self.ask(asked, at)?;
        assert_eq!(
            reference.repository, NODE,
            "a move named another repository"
        );
        let mut state = self.state.borrow_mut();
        let held = state.tags.get(name).map(|r| r.id.clone());
        if held != reference.oid {
            let expected = match &reference.oid {
                Some(oid) => format!("to point to {oid}"),
                None => "not to exist".into(),
            };
            return Err(SeamError::unreadable(
                &self.source,
                format!("gh set in github.com/{}", at.repository),
                Some(format!(
                    "GraphQL: Expected refs/tags/{name} {expected}, and it does not (updateRefs)"
                )),
            ));
        }
        state.tags.insert(name.into(), Ref::at(to));
        Ok(())
    }

    fn tags(&self, at: &At<'_>) -> SeamResult<Vec<Tagged>> {
        self.ask(Asked::Tags, at)?;
        let state = self.state.borrow();
        Ok(state
            .tags
            .iter()
            .map(|(name, held)| Tagged {
                name: name.clone(),
                commit: Some(held.commit.clone()),
            })
            .collect())
    }

    fn releases(&self, at: &At<'_>) -> SeamResult<Vec<Listed>> {
        self.ask(Asked::Releases, at)?;
        let state = self.state.borrow();
        Ok(state
            .releases
            .iter()
            .map(|(tag, held)| Listed {
                tag: tag.clone(),
                draft: held.draft,
                updated_at: held.updated_at.clone(),
            })
            .collect())
    }

    fn latest(&self, at: &At<'_>) -> SeamResult<Option<Latest>> {
        self.ask(Asked::Latest, at)?;
        let state = self.state.borrow();
        Ok(state.latest.as_ref().map(|tag| Latest {
            tag: tag.clone(),
            updated_at: state.releases.get(tag).and_then(|r| r.updated_at.clone()),
        }))
    }
}
