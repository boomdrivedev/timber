//! The clan push profile, bound as `clan`: one machine of a clan fleet
//! converged on the closure its version names, from the host that holds
//! the machine's key, with clan's own deploy.
//!
//! An installation names it in its `target` table, which names the
//! machine as the fleet's inventory names it and the component's output
//! whose closure file names the machine's closure, and nothing else
//! (timber-keeps-no-credential):
//!
//! ```toml
//! [installations.swancloud-srv.srv]
//! channel = "stable"
//! target.clan = { machine = "swancloud-srv", closure = "swancloud-srv" }
//! ```
//!
//! Apply runs these steps, and nothing runs on the machine before every
//! check before it holds (a-reconciler-verifies-before-every-apply):
//!
//! 1. The verified version's index, read through the profile's own store
//!    by digest, and the revision and the publishing repository it names
//!    (an-artifacts-name-points-at-its-versions-index); the closure file
//!    of the table's output, read by digest through [`nix_closure`],
//!    naming exactly one root.
//! 2. A detached worktree of the checkout at that revision, under
//!    `<common>/timber/fleet/<commit>`, made once and reused.
//! 3. The machine's toplevel evaluated from the worktree's flake, under
//!    `nixosConfigurations` or else `darwinConfigurations`, which must be
//!    the root.
//! 4. The root realised in this host's Nix store from its substituters
//!    alone, `nix-store --realise <root> --option max-jobs 0 --option
//!    builders ''`, so a path no substituter holds refuses the apply in
//!    Nix's words, and no builder the host's Nix names builds it.
//! 5. One `clan machines update <machine> --flake <worktree> --build-host
//!    localhost --host-key-check strict`, which finds the root realised,
//!    copies it to the machine, uploads its vars and switches it.
//! 6. The marker written on the machine (see [`marker`]), then read back:
//!    the machine must run the root and its marker name the index.
//!
//! clan reaches the machine through the host's own ssh configuration and
//! keys, checking its host key against the host's known hosts and asking
//! no person; timber reads, writes and passes no key and keeps nothing of
//! the session (timber-keeps-no-credential).
//!
//! current and report read what the machine runs and the installation's
//! marker in one `clan ssh`, through the checkout's flake, and answer the
//! marker's index where the machine runs the closure the marker names;
//! otherwise they answer unread, naming what runs and what the marker
//! says, and never guess. desired answers the head the core hands it.
//!
//! The marker's path names the repository this checkout is of, as its
//! landing's remote names it; an index naming another publishing
//! repository is refused, since its marker would be one current never
//! reads.

mod fleet;
mod marker;
#[cfg(test)]
mod scripted;
mod table;
#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde_json::Value;
use timber_seams::{
    AppliedBy, CredentialName, Digest, Given, Head, IndexMeta, Installation, OutputSetting,
    RepositoryName, Revision, Running, Seam, SeamError, SeamResult, Source, Store, Stores, Target,
    TargetPlace, Verified, Why,
};

use super::super::adapter::held_back::{self, passed, HeldBack};
use super::super::nix_closure::{self, ClosureFile, StorePath};
use crate::profiles::run::{Ran, Tool, GIT_REPOSITORY_ENV};
use crate::profiles::tree::git_with_no_hook;
use fleet::{Clan, Fleet, NEEDED};
use marker::{Marker, MarkerPath, Read};
use table::{Named, Table};

/// The profile name an installation's `target` table names this target by.
pub const PROFILE: &str = "clan";

/// The clan push target over the checkout at `checkout`, reading each
/// version in the store its record names, opened through the binding's
/// opener and never made
/// (a-published-version-stays-where-it-was-published).
pub struct ClanPush {
    stores: Box<dyn Stores>,
    checkout: PathBuf,
    repository: SeamResult<RepositoryName>,
    git: Tool,
    fleet: Box<dyn Fleet>,
    source: Source,
}

impl ClanPush {
    /// The target reading each version through `stores`, its markers
    /// under `repository`, the checkout's, running git in the checkout at
    /// `checkout` and the fleet's `clan`, `nix` and `nix-store` as found
    /// on `PATH`.
    pub fn new(
        stores: Box<dyn Stores>,
        checkout: &Path,
        repository: SeamResult<RepositoryName>,
    ) -> ClanPush {
        ClanPush::with_programs(stores, checkout, repository, "clan", "nix", "nix-store")
    }

    /// The target as [`ClanPush::new`] makes it, running clan as `clan`,
    /// nix as `nix` and nix-store as `nix_store`.
    pub fn with_programs(
        stores: Box<dyn Stores>,
        checkout: &Path,
        repository: SeamResult<RepositoryName>,
        clan: impl Into<PathBuf>,
        nix: impl Into<PathBuf>,
        nix_store: impl Into<PathBuf>,
    ) -> ClanPush {
        let fleet = Clan::with_programs(clan, nix, nix_store, &ClanPush::source());
        ClanPush::with_fleet(stores, checkout, repository, Box::new(fleet))
    }

    fn with_fleet(
        stores: Box<dyn Stores>,
        checkout: &Path,
        repository: SeamResult<RepositoryName>,
        fleet: Box<dyn Fleet>,
    ) -> ClanPush {
        ClanPush {
            stores,
            checkout: checkout.to_path_buf(),
            repository,
            git: Tool::new("git", ClanPush::source()),
            fleet,
            source: ClanPush::source(),
        }
    }

    /// The target seam and this profile, as every answer names them.
    pub fn source() -> Source {
        Source::new(Seam::Target, PROFILE)
    }

    /// Refused, by this target, for `said`.
    fn refused(&self, said: String) -> SeamError {
        SeamError::refused(&self.source, Why::Said, Some(said))
    }

    /// Where `installation`'s marker is on its machine, or why there is
    /// none: the checkout's repository unread, or a part of the path
    /// that is no part of one.
    fn marker(&self, installation: &Installation) -> SeamResult<(RepositoryName, MarkerPath)> {
        let repository = self.repository.clone()?;
        let path = MarkerPath::of(&repository, installation, &self.source)?;
        Ok((repository, path))
    }

    /// The marker `read` holds, where the machine runs the closure it
    /// names; otherwise unread naming what the machine runs and what the
    /// marker says, or that it holds none.
    fn held(
        &self,
        installation: &Installation,
        table: &Table,
        path: &MarkerPath,
        read: Read,
    ) -> SeamResult<Marker> {
        let (machine, runs) = (&table.machine, &read.runs);
        let unread = |said: String| {
            SeamError::unreadable(
                &self.source,
                format!("what {} runs", Named(installation)),
                Some(said),
            )
        };
        let Some(bytes) = read.marker else {
            return Err(unread(format!(
                "{machine} runs {runs}, and holds no marker of timber's at {path}"
            )));
        };
        let marker: Marker = serde_json::from_slice(&bytes).map_err(|e| {
            SeamError::unreadable(
                &self.source,
                format!("the marker {path} on {machine}"),
                Some(format!("it is no marker timber wrote: {e}")),
            )
        })?;
        if &marker.closure != runs {
            return Err(unread(format!(
                "{machine} runs {runs}, and its marker at {path} names {}, so it was switched \
                 since timber applied it",
                marker.closure
            )));
        }
        Ok(marker)
    }

    /// What `installation` runs, read through the checkout's flake.
    fn running(&self, installation: &Installation, given: &Given) -> SeamResult<Marker> {
        let table = Table::read(installation, &self.source)?;
        let (_, path) = self.marker(installation)?;
        let named = passed(NEEDED, &table.pass_env, given);
        let read = self
            .fleet
            .read(&self.checkout, &table.machine, &path, &named)?;
        self.held(installation, &table, &path, read)
    }

    /// The one root the closure file of the table's output names in
    /// `index`: absent where the index names no file of the output, and
    /// refused where its file names no root or several.
    fn root(
        &self,
        store: &dyn Store,
        table: &Table,
        version: &Verified,
        index: &IndexMeta,
    ) -> SeamResult<StorePath> {
        let artifact = index.file_of(&table.closure).ok_or_else(|| {
            SeamError::absent(
                &self.source,
                format!(
                    "the file artifact of the output {} in the index {} of version {}",
                    table.closure,
                    version.index(),
                    version.version()
                ),
            )
        })?;
        let bytes = nix_closure::bytes(store, artifact, &self.source)?;
        let roots = nix_closure::roots(artifact, &bytes, &nix_closure::store_dir(), &self.source)?;
        match <[StorePath; 1]>::try_from(roots) {
            Ok([root]) => Ok(root),
            Err(roots) => Err(self.refused(format!(
                "{} names {} roots, {}, and a machine's closure is one",
                ClosureFile(artifact),
                roots.len(),
                roots
                    .iter()
                    .map(StorePath::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            ))),
        }
    }

    /// git run in the checkout with `args`, answering when it exits with
    /// one of `allowed`.
    fn git<S: AsRef<OsStr>>(&self, args: &[S], allowed: &[i32]) -> SeamResult<Ran> {
        let mut all = vec![OsStr::new("-C"), self.checkout.as_os_str()];
        all.extend(args.iter().map(AsRef::as_ref));
        self.git
            .output(None, &all, GIT_REPOSITORY_ENV, &[], allowed)
    }

    /// The checkout of `revision`: a detached worktree under the
    /// checkout's common git directory, `<common>/timber/fleet/<commit>`,
    /// made by `git worktree add --detach` the first time and reused
    /// after; absent where the checkout holds no such revision. `git` writes it.
    fn worktree(&self, revision: &Revision, git: &Tool) -> SeamResult<PathBuf> {
        let common = self.git(
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
            &[0],
        )?;
        let common = PathBuf::from(String::from_utf8_lossy(&common.stdout).trim_end_matches('\n'));
        let commit = self.git(
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{revision}^{{commit}}"),
            ],
            &[0, 1],
        )?;
        if commit.code != Some(0) {
            return Err(SeamError::absent(
                &self.source,
                format!(
                    "revision {revision} in the checkout at {}",
                    self.checkout.display()
                ),
            ));
        }
        let commit = String::from_utf8_lossy(&commit.stdout).trim().to_string();
        let at = common.join("timber").join("fleet").join(&commit);
        if !at.join(".git").is_file() {
            git_with_no_hook(
                git,
                &self.checkout,
                &[
                    OsStr::new("worktree"),
                    OsStr::new("add"),
                    OsStr::new("--quiet"),
                    OsStr::new("--detach"),
                    OsStr::new("--force"),
                    at.as_os_str(),
                    OsStr::new(&commit),
                ],
            )?;
        }
        Ok(at)
    }
}

/// The words `not` carries: its source's own where it gave any, else what
/// it names.
fn words(not: &SeamError) -> String {
    match not {
        SeamError::Unreadable(u) => u.said.clone().unwrap_or_else(|| u.what.clone()),
        SeamError::Refused(r) => r.said.clone().unwrap_or_else(|| format!("{:?}", r.why)),
        SeamError::Absent(a) => format!("{} is not there", a.what),
    }
}

impl Target for ClanPush {
    /// The head the core handed, as a target that is pushed to answers
    /// it, once the table is read.
    fn desired(&self, installation: &Installation, head: Head<'_>) -> SeamResult<Digest> {
        Table::read(installation, &self.source)?;
        head()
    }

    /// None, once the table is read: the push reaches its machine over
    /// SSH as the host's own user, and names no credential.
    fn credentials(&self, installation: &Installation) -> SeamResult<Vec<CredentialName>> {
        Table::read(installation, &self.source)?;
        Ok(vec![])
    }

    /// As written: the target fills in nothing.
    fn settings_handed(&self, written: &Value, _runs: Option<&AppliedBy>) -> SeamResult<Value> {
        Ok(written.clone())
    }

    /// No: nothing that runs an installation gives its credentials.
    fn run_gives_credentials(&self, _runs: &AppliedBy) -> SeamResult<bool> {
        Ok(false)
    }

    /// The table's `closure`, which every table gives.
    fn outputs(&self, installation: &Installation) -> SeamResult<Vec<OutputSetting>> {
        let table = Table::read(installation, &self.source)?;
        Ok(vec![OutputSetting {
            key: "closure".into(),
            required: true,
            names: vec![table.closure],
        }])
    }

    /// The machine, which runs one closure.
    fn place(&self, installation: &Installation) -> SeamResult<Option<TargetPlace>> {
        let table = Table::read(installation, &self.source)?;
        Ok(Some(TargetPlace {
            place: format!("the machine {}", table.machine),
            also: None,
            setting: Some("machine".into()),
            holds_the_channel: false,
            not_taken: None,
        }))
    }

    /// The marker's index, where the machine runs the closure the
    /// marker names.
    fn current(&self, installation: &Installation, given: &Given) -> SeamResult<Digest> {
        self.running(installation, given).map(|marker| marker.index)
    }

    /// The version's one root, checked against the revision's flake and
    /// realised from substituters alone, switched to with one update of
    /// the machine, then marked and read back.
    fn apply(
        &self,
        installation: &Installation,
        version: &Verified,
        given: &Given,
    ) -> SeamResult<()> {
        let table = Table::read(installation, &self.source)?;
        let (repository, path) = self.marker(installation)?;
        let store = self.stores.open(version.store())?;
        let index = nix_closure::index(store.as_ref(), version, &self.source)?;
        if let Some(named) = index.repository().filter(|named| **named != repository) {
            return Err(self.refused(format!(
                "the index {} of version {} names the publishing repository {named}, and this \
                 checkout is of {repository}, under which the marker of {} is kept",
                version.index(),
                version.version(),
                Named(installation)
            )));
        }
        let root = self.root(store.as_ref(), &table, version, &index)?;
        let revision = index.revision().ok_or_else(|| {
            self.refused(format!(
                "the index {} of version {} names no revision, so no flake can be evaluated \
                 where it was published",
                version.index(),
                version.version()
            ))
        })?;
        let git = held_back::git(&self.git, &table.pass_env, given);
        let worktree = self.worktree(revision, &git)?;
        let machine = &table.machine;
        let named = &passed(NEEDED, &table.pass_env, given);
        let held_back =
            HeldBack::none(installation, PROFILE).of(NEEDED, &table.pass_env, given, |_| false);
        let evaluated = self.fleet.eval_toplevel(&worktree, machine, named);
        let evaluated = evaluated.map_err(|not| held_back.beside(not))?;
        if evaluated != root.as_str() {
            return Err(self.refused(format!(
                "the flake at revision {revision} evaluates the toplevel of {machine} to \
                 {evaluated}, and version {} names {root}",
                version.version()
            )));
        }
        let realised = self.fleet.realise(&root, named);
        realised.map_err(|not| held_back.beside_refusal(not))?;
        let updated = self.fleet.update(&worktree, machine, named);
        updated.map_err(|not| held_back.beside(not))?;
        let head = Marker::head(version.index(), version.version(), root.as_str());
        self.fleet
            .mark(&worktree, machine, &path, &head, named)
            .map_err(|not| {
                SeamError::unreadable(
                    &self.source,
                    format!("the marker {path} on {machine}"),
                    Some(format!(
                        "the switch to {root} was made, and the marker could not be written: {}",
                        words(&not)
                    )),
                )
            })?;
        let read = self.fleet.read(&worktree, machine, &path, named)?;
        let marker = self.held(installation, &table, &path, read)?;
        if marker.closure != root.as_str() || &marker.index != version.index() {
            return Err(SeamError::unreadable(
                &self.source,
                format!("what {} runs", Named(installation)),
                Some(format!(
                    "after the switch to {root} at {}, {machine} runs {} and its marker names {}",
                    version.index(),
                    marker.closure,
                    marker.index
                )),
            ));
        }
        held_back.say();
        Ok(())
    }

    /// The marker's index and the time it was written, where the
    /// machine runs the closure the marker names.
    fn report(&self, installation: &Installation, given: &Given) -> SeamResult<Running> {
        self.running(installation, given).map(|marker| Running {
            digest: marker.index,
            converged_at: marker.at,
            note: None,
        })
    }
}
