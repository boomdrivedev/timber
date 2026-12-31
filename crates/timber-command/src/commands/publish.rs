//! `timber publish [<revision>]`: a landed revision offered as a version
//! of each component it publishes
//! (publish-refuses-a-revision-that-has-not-landed,
//! publish-offers-only-what-the-verdicts-name-and-moves-nothing,
//! every-outputs-outcome-is-read-before-anything-is-offered,
//! the-version-is-derived-from-history-after-the-landing,
//! the-version-is-derived-and-claimed-before-anything-is-packed). It
//! takes no version: the core derives it. The landing's cache entries
//! are rendered into the working tree of the checkout it runs in, and a
//! repository with none is absent before the core is asked
//! (a-host-pushes-only-the-cache-entries-of-its-own-tasks).
//!
//! A publish offers and does nothing more: it moves no channel and tells
//! nothing to move one. A host that signs as one of a channel's promoters
//! runs `timber follow` as a step of its own after it (publish-offers-only-what-the-verdicts-name-and-moves-nothing,
//! the-core-starts-nothing-after-an-offer-or-a-landing,
//! a-channel-move-is-signed-by-whoever-makes-it).
//!
//! With no revision it is the one command that a scheduler, a kind or a
//! person starts after a merge: the newest merged commit of the branch
//! published, and then each move that the policy makes, by
//! [`release::run`], each an act of its own
//! (a-publish-names-what-runs-it-as-an-apply-does). Its answer holds the
//! publish's and each move's, and its exit is the worst of them. The moves are
//! made by the policy of that newest commit, also in a checkout whose own
//! branch is behind it; a landing that reads no remote can't say what landed on
//! the branch's, so there it is refused ([`knows_the_newest`]). With a
//! revision or none, it is refused where the policy binds the publish to a
//! build in AWS ([`in_aws`]).
//!
//! A version's tag is claimed at the remote that the landing reads, and at the
//! one that git names for the branch only where the landing reads none. Where
//! neither names one, and where the repository has no remote at all, the publish
//! is refused before anything is made, with what to write
//! ([`has_a_shared_history`]).
//!
//! `--params` gives the drive and the branch from a file, as a kind's launch
//! carries them ([`params`]).
//!
//! Before the components, the text says the root the publish recorded,
//! or the history it carried from the root the repository left, as the
//! core's answer carries it; then, where the store moved, the store left,
//! the store bound and how many cache entries it carried and found held
//! already, with a line for each the store left did not hold
//! (each-cache-entry-a-branchs-newest-landing-names-stays-in-timbers-store);
//! then the policy it handed the drive store, by its
//! revision and how many installations and channels it declares, or why
//! it handed none (timbers-records-are-events-of-its-store-for-each-drive);
//! then, where the landing named the revision whose gate judged it, that
//! revision, whose declarations the landing is published under, or the
//! policy file it lacks, or why the declarations were not read
//! (a-publish-records-its-landings-policy-after-its-root-and-before-its-components).
//! Beneath each version's line it says whether the version holds a change
//! of its own and each version it took, and, where one could not be read
//! or the index names no cause, why and what follows
//! (each-version-carries-the-path-of-what-caused-it).
//! Where the newest merge that changed a component has no version, a line names
//! the merges that wait for the next one ([`waiting`]).
//! The exit is the worst of the components' answers, of the files that the
//! merge should have and lacks, the policy's and the declarations'; a revision that declares no component fails nothing.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Args;
use ssh_key::rand_core::{OsRng, RngCore as _};
use timber_core::carry::{ChannelCarried, Rooted, VersionCarried};
use timber_core::release::{self, Acting, Caller, Follow, ReleaseAsk, Released};
use timber_core::{
    answer_json, makes_versions, publish, Ask, DeclaredAt, Declares, History, Moved, MovedEntry,
    NotBuilt, Publish, Published, Said, Unsaid, Waiting, LOCAL,
};
use timber_seams::{
    printable, without_secrets, Branch, ComponentName, Mark, Seam, SeamError, SeamResult, SignerId,
    Source, Why, BOUND,
};

use crate::commands::asked::{self, Moves};
use crate::commands::{follow, in_aws, now, params};
use crate::profiles::landing::ORIGIN;
use crate::{render, unsigned, visibility, Binding};

#[derive(Debug, Args)]
pub struct PublishArgs {
    /// The revision to publish, any name git reads for a commit; with none,
    /// the newest merged commit of the branch, and then each move that the
    /// policy makes, as `timber follow` makes it.
    pub revision: Option<String>,
    /// The branch that landed it.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The one component to publish; by default every one the landing
    /// touched.
    #[arg(long)]
    pub component: Option<String>,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else the one that keeps
    /// this repository, else this computer's default drive.
    #[arg(long)]
    pub drive: Option<String>,
    /// Read the arguments from this file, one JSON object with the keys
    /// `drive` and `branch`, each a string. No other argument but `--json`
    /// stands beside it.
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = ["revision", "branch", "component", "drive"]
    )]
    pub params: Option<PathBuf>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

impl PublishArgs {
    /// The drive and the branch that the file of `--params` gives, taken in
    /// place of the arguments; a relative path is of `at`.
    pub(crate) fn take_params(&mut self, at: &Path) -> SeamResult<()> {
        if let Some(file) = &self.params {
            let keys = ["drive", "branch"];
            let [drive, branch] = params::read(&at.join(file), "timber publish", keys)?;
            self.drive = Some(drive);
            self.branch = branch;
        }
        Ok(())
    }
}

pub fn run(
    args: &PublishArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    // Of a branch that makes no versions alone, whose publish is refused.
    // A checkout with no working tree asks the landing nothing.
    let has_a_tree = |b: &Binding| b.history(at).is_ok_and(|h| h.workdir().is_some());
    let left_out = match binding {
        Ok(bound) if has_a_tree(bound) => follow::left_out(binding, at, &args.branch),
        _ => None,
    };
    let mut warnings: Vec<String> = left_out.into_iter().collect();
    warnings.extend(render::warnings_of(binding));
    let Some(revision) = &args.revision else {
        let answer = release_of(args, binding, at);
        let _ = released(out, args.json, &answer, drive, &warnings);
        return released_exit(&answer);
    };
    let answer = ask(args, revision, binding, at);
    let _ = rendered(out, args.json, &answer, drive, &warnings);
    exit(&answer)
}

/// A publish of the branch as text or as one JSON document, `publish` and
/// `follow` beside its drive.
fn released(
    out: &mut dyn Write,
    json_wanted: bool,
    answer: &Released,
    drive: Option<&weir_resident::store::DriveId>,
    warnings: &[String],
) -> io::Result<()> {
    if json_wanted {
        let mut value = serde_json::json!(answer);
        render::in_drive(&mut value, drive);
        render::with_warnings(&mut value, warnings);
        return render::document(out, &value);
    }
    text(out, &answer.publish)?;
    for one in &answer.follow {
        followed(out, one)?;
    }
    render::warning_lines(out, warnings)?;
    render::drive_line(out, drive)
}

/// One of the policy's moves after a publish, as `timber follow` prints it,
/// under whose moves it is of; or its own answer beneath them.
fn followed(out: &mut dyn Write, follow: &Follow) -> io::Result<()> {
    let of = match (&follow.component, &follow.version) {
        (Some(component), Some(version)) => format!("the moves to {version} of {component}"),
        (Some(component), None) => format!("the reports of {component}"),
        (None, _) => "the reports".into(),
    };
    match &follow.answer {
        Ok(followed) => follow::followed_text(out, &of, followed),
        Err(not) => {
            writeln!(out, "{of}:")?;
            render::not(out, "  ", not)
        }
    }
}

/// The worst of the publish's exit and each move's.
fn released_exit(answer: &Released) -> i32 {
    let moves = answer.follow.iter().map(|one| match &one.answer {
        Ok(followed) => follow::exit(followed),
        Err(not) => render::code(not),
    });
    render::worst(moves.chain([exit(&answer.publish)]))
}

/// The answer as text or as one JSON document, with the words of each
/// store's head its writes left out of the ledger.
fn rendered(
    out: &mut dyn Write,
    json_wanted: bool,
    answer: &SeamResult<Publish>,
    drive: Option<&weir_resident::store::DriveId>,
    warnings: &[String],
) -> io::Result<()> {
    if json_wanted {
        json(out, answer, drive, warnings)
    } else {
        text(out, answer)
            .and_then(|()| render::warning_lines(out, warnings))
            .and_then(|()| render::drive_line(out, drive))
    }
}

/// The exit of a publish: the worst of its components' answers, of what each
/// merge that waits should have and lacks, its policy's and its declarations',
/// or its whole refusal's.
fn exit(answer: &SeamResult<Publish>) -> i32 {
    match answer {
        Ok(publish) => render::worst(
            publish
                .components
                .iter()
                .map(|(_, a)| render::exit(a))
                .chain(
                    publish
                        .waiting
                        .iter()
                        .filter_map(|w| w.fault().map(render::code)),
                )
                .chain([
                    render::exit(&publish.policy),
                    render::exit(&publish.declarations),
                ]),
        ),
        Err(not) => render::code(not),
    }
}

/// What each publish is asked over: the history of the checkout, the branch,
/// the one component where it names one, the host's signer and the working tree
/// that cache entries are rendered into. A checkout with no working tree is
/// answered before anything is asked, and a publish that a build in AWS makes,
/// that has no remote for its tag, or that is of a branch with no versions, is
/// refused before the signer is asked for.
struct Over<'a> {
    binding: &'a Binding,
    history: History,
    branch: Branch,
    component: Option<ComponentName>,
    signer: SignerId,
    tree: String,
}

impl<'a> Over<'a> {
    fn of(args: &PublishArgs, binding: &'a SeamResult<Binding>, at: &Path) -> SeamResult<Over<'a>> {
        let binding = binding.as_ref().map_err(SeamError::clone)?;
        let history = binding.history(at)?;
        let branch = Branch::new(&args.branch);
        let tree = history.workdir().ok_or_else(|| {
            SeamError::absent(
                &Source::history(LOCAL),
                format!(
                    "working tree at {}, which the landing's cache entries are rendered into",
                    at.display()
                ),
            )
        })?;
        in_aws::publish(binding, &history, &branch, args.revision.as_deref())?;
        has_a_shared_history(binding, &history, &branch)?;
        makes_versions(binding.seams.landing.as_ref(), &branch)?;
        let signer = binding.signer.clone().ok_or_else(unsigned)?;
        let tree = tree.display().to_string();
        Ok(Over {
            binding,
            history,
            branch,
            component: args.component.as_ref().map(ComponentName::new),
            signer,
            tree,
        })
    }
}

/// The acts of a publish of a branch, each at the clock's moment, and each
/// refused before it writes where it asks for a verdict that no landing gives
/// ([`asked`]).
impl Caller for Over<'_> {
    fn now(&self) -> u64 {
        now()
    }

    fn before(&self, act: Acting<'_>) -> SeamResult<()> {
        let (binding, history, branch) = (self.binding, &self.history, &self.branch);
        match act {
            Acting::Publish(revision) => {
                asked::publish(binding, history, branch, revision, self.component.as_ref())
            }
            Acting::Move {
                policy_at,
                component,
                version,
            } => {
                let moves = Moves {
                    component,
                    version,
                    policy_at: Some(policy_at),
                    ..Moves::default()
                };
                asked::moves(binding, history, branch, moves)
            }
        }
    }
}

/// Refused where neither the landing nor git names a remote for `branch` that
/// the repository has: a version's tag is claimed in the history that every
/// publisher shares before anything is packed, and here it would stand in this
/// clone alone, so another clone would make the same version again
/// (the-version-is-derived-and-claimed-before-anything-is-packed).
fn has_a_shared_history(binding: &Binding, history: &History, branch: &Branch) -> SeamResult<()> {
    let remotes = history.remotes()?;
    if remotes.is_empty() {
        return Err(no_remote(binding, history, branch)?);
    }
    let words = match history.remote(branch)? {
        Some(remote) if History::names_a_remote(&remote) && !remotes.contains(&remote) => {
            let names = match &binding.landing_remote {
                Some(_) => "[landing] in the bindings file".to_string(),
                None => format!("git's branch.{branch}.remote"),
            };
            format!(
                "{names} names the remote {remote}, which this repository does not have, so a \
                 version's tag has nowhere to go. Name one that it has ({}), or add it, then \
                 publish:\n  git remote add {remote} {ADDRESS}",
                remotes.join(", ")
            )
        }
        Some(_) => return Ok(()),
        None => format!(
            "neither [landing] in the bindings file nor git's branch.{branch}.remote names the \
             remote that {branch} lands at, so a version's tag would stay in this clone, and \
             another clone would make the same version again: add remote = \"<name>\" to the \
             profile that [landing] names, and start the publish again. Nothing was published"
        ),
    };
    let source = Source::new(Seam::Landing, BOUND);
    Err(SeamError::refused(&source, Why::Said, Some(words)))
}

/// A remote's address, for the person to write.
const ADDRESS: &str = "<host>:<owner>/<name>.git";

/// The refusal of a publish in a repository with no remote: what is missing,
/// why, and each line that adds it, from the commit or the branch that may be
/// lacking to the bindings file where its `[landing]` names no remote, or gives
/// an address, which the drive store reads no repository by. The address needs a
/// host, since the drive store keeps a repository's records by the owner and
/// name that its remote's address ends in
/// (timbers-records-are-events-of-its-store-for-each-drive).
fn no_remote(binding: &Binding, history: &History, branch: &Branch) -> SeamResult<SeamError> {
    let landing = binding.landing_remote.as_deref();
    let (remote, address) = match landing {
        Some(name) if History::names_a_remote(name) => (name, ADDRESS),
        Some(address) if without_secrets(address) != address => {
            (ORIGIN, "<the address that [landing] names>")
        }
        Some(address) => (ORIGIN, address),
        None => (ORIGIN, ADDRESS),
    };
    let mut lines = Vec::new();
    if lacks(history, branch)? {
        let on = history.checked_out()?;
        if on.as_ref().map_or(Ok(false), |on| lacks(history, on))? {
            lines.push("git commit --allow-empty -m \"chore: the repository\"".to_string());
        }
        if on.as_ref() != Some(branch) {
            lines.push(format!("git branch {branch}"));
        }
    }
    lines.push(format!("git remote add {remote} {address}"));
    lines.push(format!("git push -u {remote} {branch}"));
    let mut words = format!(
        "This repository has no remote, so timber can't tell its versions from another \
         repository's. Add one, then publish:\n  {}",
        lines.join("\n  ")
    );
    if let Some(profile) = binding
        .landing_profile
        .as_ref()
        .filter(|_| landing != Some(remote))
    {
        words.push_str(&format!(
            "\nand in the bindings file, under [landing]:\n  {profile} = {{ remote = \"{remote}\" }}"
        ));
    }
    let source = Source::new(Seam::Landing, BOUND);
    Ok(SeamError::refused(&source, Why::Said, Some(words)))
}

/// Whether the repository has no commit on `branch`.
fn lacks(history: &History, branch: &Branch) -> SeamResult<bool> {
    match history.head(branch) {
        Ok(_) => Ok(false),
        Err(SeamError::Absent(_)) => Ok(true),
        Err(not) => Err(not),
    }
}

/// Refused where the landing reads the checkout's own branches alone and git
/// names a remote for `branch`: a newer landing, with a tighter policy, may be
/// there, and nothing here would say so.
fn knows_the_newest(binding: &Binding, history: &History, branch: &Branch) -> SeamResult<()> {
    if binding.landing_remote.is_some() {
        return Ok(());
    }
    let Some(remote) = history.remote(branch)? else {
        return Ok(());
    };
    Err(SeamError::refused(
        &Source::new(Seam::Landing, BOUND),
        Why::Said,
        Some(format!(
            "[landing] names no remote, so it answers the newest landing of {branch} from this \
             checkout alone, and a newer one at {remote}, with another policy, can't be known: \
             add remote = \"{remote}\" to the profile that [landing] names in the bindings \
             file, and start the publish again"
        )),
    ))
}

/// The publish of the branch's newest merged commit, and then the policy's
/// moves.
fn release_of(args: &PublishArgs, binding: &SeamResult<Binding>, at: &Path) -> Released {
    let asked = Over::of(args, binding, at).and_then(|over| {
        knows_the_newest(over.binding, &over.history, &over.branch)?;
        Ok((over, fresh_mark()?))
    });
    let (over, fresh_mark) = match asked {
        Ok(asked) => asked,
        Err(not) => {
            return Released {
                publish: Err(not),
                follow: Vec::new(),
            }
        }
    };
    let ask = ReleaseAsk {
        visibility: visibility::read(&over.history, &over.branch),
        drive: args.drive.clone(),
        fresh_mark,
        branch: over.branch.clone(),
        component: over.component.clone(),
        signer: over.signer.clone(),
        store: over.binding.store.clone(),
        tree: over.tree.clone(),
    };
    release::run(&over.binding.seams, &over.history, &ask, &over)
}

fn ask(
    args: &PublishArgs,
    revision: &str,
    binding: &SeamResult<Binding>,
    at: &Path,
) -> SeamResult<Publish> {
    let over = Over::of(args, binding, at)?;
    let revision = over.history.resolve(revision)?;
    over.before(Acting::Publish(&revision))?;
    let ask = Ask {
        visibility: visibility::read(&over.history, &over.branch),
        drive: args.drive.clone(),
        fresh_mark: fresh_mark()?,
        branch: over.branch.clone(),
        revision,
        component: over.component.clone(),
        signer: over.signer.clone(),
        store: over.binding.store.clone(),
        tree: over.tree.clone(),
        at: now(),
    };
    publish(&over.binding.seams, &over.history, &ask)
}

/// Digits of the system's random source, which the mark of a component
/// with none is made from.
fn fresh_mark() -> SeamResult<Mark> {
    let mut digits = [0; 16];
    OsRng.try_fill_bytes(&mut digits).map_err(|not| {
        SeamError::unreadable(
            &Source::new(Seam::Host, "random source"),
            "random digits for a component's mark",
            Some(not.to_string()),
        )
    })?;
    Ok(Mark::of(digits))
}

/// The answer as one JSON document: the publish's, in the core's one
/// form.
fn json(
    out: &mut dyn Write,
    answer: &SeamResult<Publish>,
    drive: Option<&weir_resident::store::DriveId>,
    warnings: &[String],
) -> io::Result<()> {
    let mut value = answer_json(answer);
    render::in_drive(&mut value, drive);
    render::with_warnings(&mut value, warnings);
    render::document(out, &value)
}

/// The root a publish recorded, or the history it carried, before its
/// components: a line per version the root left did not hold and per
/// channel whose name the carry made.
fn root(out: &mut dyn Write, rooted: &Rooted) -> io::Result<()> {
    let carried = match rooted {
        Rooted::Recorded { root } => return writeln!(out, "recorded the root {root}"),
        Rooted::Carried(carried) => carried,
    };
    let versions = carried
        .versions
        .iter()
        .filter(|v| v.carried != VersionCarried::NotHeld)
        .count();
    writeln!(
        out,
        "carried {}'s history to {}: {versions} versions, {} channels",
        carried.from,
        carried.to,
        carried.channels.len()
    )?;
    for version in &carried.versions {
        if version.carried == VersionCarried::NotHeld {
            writeln!(
                out,
                "  {} passed over: {} does not hold it",
                version.name, carried.from
            )?;
        }
    }
    for channel in &carried.channels {
        if channel.name == ChannelCarried::Made {
            writeln!(
                out,
                "  {} made at {}, its head {}",
                channel.channel, channel.index, channel.head
            )?;
        }
    }
    Ok(())
}

/// The move of the store a publish read: the store left, the store
/// bound and how many entries were carried and held already, then a line
/// per entry the store left did not hold.
fn moved(out: &mut dyn Write, moved: &Moved) -> io::Result<()> {
    let (carried, held) = moved.counts();
    writeln!(
        out,
        "carried the cache from {} to {}: {carried} carried, {held} held already",
        moved.from.profile, moved.to.profile
    )?;
    for (build, entry) in &moved.entries {
        if *entry == MovedEntry::NotHeld {
            writeln!(out, "  {build} not held in {}", moved.from.profile)?;
        }
    }
    Ok(())
}

/// The declarations a landing was published under: one line where its
/// landing named the revision whose gate judged it, none where it named
/// none, or why they were not read.
fn declarations(out: &mut dyn Write, answer: &SeamResult<DeclaredAt>) -> io::Result<()> {
    match answer {
        Ok(DeclaredAt {
            revision,
            declares: Declares::Lacks(file),
            ..
        }) => writeln!(out, "{revision} holds no {file}: no component declared"),
        Ok(at) if at.named => writeln!(
            out,
            "declarations at {}, whose gate judged {}",
            at.revision, at.landed
        ),
        Ok(_) => Ok(()),
        Err(not) => {
            writeln!(out, "declarations:")?;
            render::not(out, "  ", not)
        }
    }
}

/// What follows for a version whose causes are not known.
const NEW_TO_ALL: &str = "so this version counts as new to every repository that uses it";

/// What caused a version, beneath its line: whether it holds a change of
/// its own, each version it took, and why a cause is not named and what
/// follows (each-version-carries-the-path-of-what-caused-it).
fn caused(out: &mut dyn Write, said: &Said) -> io::Result<()> {
    match said.own {
        Some(true) => writeln!(out, "  holds a change of its own")?,
        Some(false) => writeln!(out, "  holds no change of its own")?,
        None => writeln!(out, "  names no cause, {NEW_TO_ALL}")?,
    }
    for taken in &said.takes {
        let (name, repository) = (&taken.takes.name, &taken.takes.repository);
        write!(out, "  took {name} of {repository}")?;
        match &taken.unread {
            None => writeln!(out)?,
            Some(not) => {
                writeln!(out, ", but what caused it is not known, {NEW_TO_ALL}:")?;
                render::not(out, "    ", not)?;
            }
        }
    }
    for merge in &said.unmerged {
        writeln!(
            out,
            "  counts the merge {} as a change of its own, since git could not make it again:",
            merge.revision
        )?;
        render::not(out, "    ", &merge.why)?;
    }
    match &said.unsaid {
        None => {}
        Some(Unsaid::Visibility(not)) => {
            writeln!(
                out,
                "  names no cause, since it is not known whether anyone can read this repository, {NEW_TO_ALL}:"
            )?;
            render::not(out, "    ", not)?;
        }
        Some(unsaid) => writeln!(out, "  names no cause, since {unsaid}, {NEW_TO_ALL}")?,
    }
    Ok(())
}

/// The one line of a component whose newest merge has no version, which names
/// the merges that wait for the next one, and beneath it why the newest has
/// none.
fn waiting(out: &mut dyn Write, waits: &Waiting) -> io::Result<()> {
    let (nothing, earlier) = if waits.by_this_merge {
        ("", "")
    } else {
        (", it changed nothing there", "earlier ")
    };
    let mut line = format!("{}: no version from this merge{nothing}.", waits.component);
    if waits.first {
        line.push_str(" Its first version waits for a file that is not built.");
    }
    if !waits.merges.is_empty() {
        let merges = render::merges_waiting(&waits.merges, earlier);
        line.push_str(&format!(" {merges}."));
    }
    writeln!(out, "{line}")?;
    if waits.not_built.is_empty() {
        return render::not(out, "  ", &waits.missing);
    }
    for not_built in &waits.not_built {
        match not_built {
            NotBuilt::NoCheck { output, check } => writeln!(
                out,
                "  the branch's policy names no check {check}, which makes {output}"
            )?,
            NotBuilt::NotEnded { output, check } => writeln!(
                out,
                "  {check}, which makes {output}, runs after the merge and has not ended"
            )?,
        }
    }
    Ok(())
}

fn text(out: &mut dyn Write, answer: &SeamResult<Publish>) -> io::Result<()> {
    let publish = match answer {
        Ok(publish) => publish,
        Err(not) => return render::not(out, "", not),
    };
    if let Some(rooted) = &publish.rooted {
        root(out, rooted)?;
    }
    if let Some(carried) = &publish.moved {
        moved(out, carried)?;
    }
    match &publish.policy {
        Ok(policy) => writeln!(
            out,
            "policy at {}: {} installations, {} channels",
            policy.revision,
            policy.installations.len(),
            policy.channels.len()
        )?,
        Err(not) => {
            writeln!(out, "policy:")?;
            render::not(out, "  ", not)?;
        }
    }
    declarations(out, &publish.declarations)?;
    let declared = matches!(
        &publish.declarations,
        Ok(at) if matches!(at.declares, Declares::Components(_))
    );
    if declared && publish.components.is_empty() {
        writeln!(out, "no component was touched since its last release")?;
    }
    for (component, answer) in &publish.components {
        let waits = publish.waiting.iter().find(|w| w.component == *component);
        match answer {
            Ok(Published::Version {
                version,
                tag,
                revision,
                index,
                link,
                artifacts,
                notes,
                caused: said,
                ..
            }) => {
                writeln!(
                    out,
                    "{component} {version} ({tag}) from {revision}: index {index}"
                )?;
                caused(out, said)?;
                // The link to its landing beside the index, before its
                // artifacts (every-publish-signs-a-link-to-its-landing).
                writeln!(out, "  link by {}, envelope {}", link.signer, link.envelope)?;
                for artifact in artifacts {
                    writeln!(
                        out,
                        "  {} {} {}, named {}, from {} by build {}",
                        artifact.ecosystem,
                        artifact.name,
                        artifact.digest,
                        artifact.store_name,
                        artifact.output,
                        printable(artifact.build.as_str())
                    )?;
                    for claim in &artifact.claims {
                        writeln!(
                            out,
                            "    {} by {}, envelope {}",
                            claim.kind, claim.signer, claim.envelope
                        )?;
                    }
                }
                if let Some(notes) = notes {
                    writeln!(out, "  notes {}", notes.digest)?;
                    for claim in &notes.claims {
                        writeln!(
                            out,
                            "    {} by {}, envelope {}",
                            claim.kind, claim.signer, claim.envelope
                        )?;
                    }
                    for line in notes.text.lines() {
                        writeln!(out, "{}", format!("    {line}").trim_end())?;
                    }
                }
                if let Some(waits) = waits {
                    waiting(out, waits)?;
                }
            }
            Ok(Published::Waiting { .. }) => {
                if let Some(waits) = waits {
                    waiting(out, waits)?;
                }
            }
            Ok(Published::Unchanged { last, .. }) => match last {
                Some(last) => writeln!(out, "{component} unchanged since {last}")?,
                None => writeln!(out, "{component} unchanged, and never released")?,
            },
            Err(not) => {
                // A merge that waits says its own fault, which this answer is
                // where the publish made nothing of an earlier one.
                let said = waits.is_some_and(|w| w.fault() == Some(not));
                if let Some(waits) = waits {
                    waiting(out, waits)?;
                }
                if !said {
                    writeln!(out, "{component}:")?;
                    render::not(out, "  ", not)?;
                }
            }
        }
    }
    render::left_out(out, "", &publish.unknown_keys)
}

#[cfg(test)]
mod tests {
    use timber_core::carry::{Carried, CarriedChannel, CarriedVersion, Marked};
    use timber_core::{Taken, Unmerged};
    use timber_seams::{
        ChannelId, ChannelName, DeclaredPolicy, Digest, InstallationName, Name, PolicyChannel,
        PolicyInstallation, RepositoryName, Revision, Takes, Version,
    };

    use super::*;

    fn root(owner: &str, name: &str) -> RepositoryName {
        RepositoryName {
            owner: owner.into(),
            name: name.into(),
        }
    }

    /// A policy of `4f2a9c1` declaring nothing.
    fn nothing() -> DeclaredPolicy {
        DeclaredPolicy {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            installations: vec![],
            channels: vec![],
            publish: None,
            waits: vec![],
        }
    }

    /// The declarations of `lib` that `4f2a9c1` is published under: at
    /// `1b2c3d4`, where its landing `named` it as the revision whose gate
    /// judged it, or at itself.
    fn declared_at(named: bool) -> DeclaredAt {
        DeclaredAt {
            revision: Revision::new(if named { "1b2c3d4" } else { "4f2a9c1" }),
            named,
            landed: Revision::new("4f2a9c1"),
            declares: Declares::Components(vec![ComponentName::new("lib")]),
        }
    }

    /// A publish of `4f2a9c1` under `declarations`, `lib` unchanged where
    /// they declare it.
    fn under(declarations: SeamResult<DeclaredAt>) -> Publish {
        let declared = matches!(
            &declarations,
            Ok(at) if matches!(at.declares, Declares::Components(_))
        );
        Publish {
            rooted: None,
            moved: None,
            policy: Ok(nothing()),
            components: if declared { vec![unchanged()] } else { vec![] },
            waiting: vec![],
            declarations,
            unknown_keys: vec![],
        }
    }

    fn written(publish: Publish) -> String {
        let mut out = Vec::new();
        text(&mut out, &Ok(publish)).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn printed(rooted: Rooted) -> String {
        written(Publish {
            rooted: Some(rooted),
            moved: None,
            policy: Ok(nothing()),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![],
            waiting: vec![],
        })
    }

    /// `lib`, unchanged since `lib-v0.1.0`.
    fn unchanged() -> (ComponentName, SeamResult<Published>) {
        (
            ComponentName::new("lib"),
            Ok(Published::Unchanged {
                component: ComponentName::new("lib"),
                last: Some("lib-v0.1.0".into()),
            }),
        )
    }

    /// `lib` at a publish of a merge that changed it or did not, two merges of
    /// it waiting: the newest lacks its file, for `not_built`.
    fn waits(by_this_merge: bool, not_built: Vec<NotBuilt>) -> Publish {
        let waiting = Waiting {
            component: ComponentName::new("lib"),
            by_this_merge,
            first: false,
            merges: vec![Revision::new("d580a763ce11"), Revision::new("88d9b8263122")],
            missing: SeamError::refused(
                &Source::new(Seam::Landing, BOUND),
                Why::Said,
                Some("no result".into()),
            ),
            not_built,
        };
        let answer = match waiting.fault() {
            Some(fault) => Err(fault.clone()),
            None => Ok(Published::Waiting {
                component: ComponentName::new("lib"),
                last: None,
            }),
        };
        Publish {
            components: vec![(ComponentName::new("lib"), answer)],
            waiting: vec![waiting],
            ..under(Ok(declared_at(false)))
        }
    }

    // Requirement: A publish exits not 0 only for a file that should be there

    #[test]
    fn a_merge_that_changed_nothing_exits_0_and_names_the_merges_that_wait() {
        let publish = waits(false, vec![]);
        assert_eq!(exit(&Ok(publish.clone())), 0);
        let text = written(publish);
        let line = "lib: no version from this merge, it changed nothing there. 2 earlier merges \
                    wait for the next version: d580a763ce, 88d9b82631.\n  ";
        assert!(text.contains(line), "{text}");
        assert_eq!(text.matches("no result").count(), 1, "{text}");
    }

    #[test]
    fn a_merge_whose_file_no_check_was_to_build_exits_0_and_says_which() {
        let output = timber_seams::OutputName::new("pack");
        let check = timber_seams::Check::new("lib:pack");
        for (why, says) in [
            (
                NotBuilt::NoCheck {
                    output: output.clone(),
                    check: check.clone(),
                },
                "the branch's policy names no check lib:pack, which makes pack",
            ),
            (
                NotBuilt::NotEnded { output, check },
                "lib:pack, which makes pack, runs after the merge and has not ended",
            ),
        ] {
            let publish = waits(true, vec![why]);
            assert_eq!(exit(&Ok(publish.clone())), 0);
            let text = written(publish);
            let line = "lib: no version from this merge. 2 merges wait for the next version: ";
            assert!(text.contains(line) && text.contains(says), "{text}");
        }
    }

    #[test]
    fn a_component_with_no_version_says_that_its_first_one_waits() {
        let mut publish = waits(false, vec![]);
        publish.waiting[0].first = true;
        let text = written(publish);
        let line = "lib: no version from this merge, it changed nothing there. Its first version \
                    waits for a file that is not built. 2 earlier merges wait for the next \
                    version: d580a763ce, 88d9b82631.\n";
        assert!(text.contains(line), "{text}");
    }

    /// The fault is said once, and is the exit too where the version of an
    /// earlier merge was made.
    #[test]
    fn a_merge_that_lacks_a_file_that_should_be_there_exits_not_0() {
        let publish = waits(true, vec![]);
        assert_eq!(exit(&Ok(publish.clone())), render::REFUSED);
        let text = written(publish.clone());
        assert_eq!(text.matches("no result").count(), 1, "{text}");
        let beside = Publish {
            components: vec![unchanged()],
            ..publish
        };
        assert_eq!(exit(&Ok(beside)), render::REFUSED);
    }

    /// A publish whose head was left out of the ledger warns of it after
    /// its answer and before its drive's line as text, and as JSON names
    /// it among the document's `warnings`; one whose writes left none out
    /// names no warning in either (store-heads: The host's machine key
    /// signs each head).
    #[test]
    fn a_heads_warning_is_written_after_the_answer_as_text_and_as_json() {
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Ok(nothing()),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![unchanged()],
            waiting: vec![],
        };
        let warning = "the head of timber_local is not in the ledger: the host's key SHA256:abc stands for no machine of the domain; an owner adds it with timber init --key <owner key>";
        let drive = weir_resident::store::DriveId::new("local").unwrap();
        let shown = |json_wanted: bool, warnings: &[String]| {
            let mut out = Vec::new();
            rendered(
                &mut out,
                json_wanted,
                &Ok(publish.clone()),
                Some(&drive),
                warnings,
            )
            .unwrap();
            String::from_utf8(out).unwrap()
        };
        let warned = [warning.to_string()];
        let text = shown(false, &warned);
        assert!(
            text.ends_with(&format!("warning: {warning}\ndrive local\n")),
            "{text}"
        );
        assert!(text.starts_with(&written(publish.clone())), "{text}");
        let value: serde_json::Value = serde_json::from_str(&shown(true, &warned)).unwrap();
        assert_eq!(value["warnings"], serde_json::json!([warning]));
        assert_eq!(value["drive"], "local");

        assert!(!shown(false, &[]).contains("warning:"));
        let quiet: serde_json::Value = serde_json::from_str(&shown(true, &[])).unwrap();
        assert_eq!(quiet.get("warnings"), None, "{quiet}");
    }

    #[test]
    fn the_text_names_each_versions_link_beneath_its_line() {
        let index = Digest::of(b"0.2.0's index");
        let link = timber_core::Attached {
            kind: timber_seams::ClaimKind::Link,
            signer: timber_seams::SignerId::new("main"),
            envelope: Digest::of(b"the link's envelope"),
            on: index.clone(),
        };
        let artifact = timber_core::PublishedArtifact {
            digest: Digest::of(b"lib's artifact"),
            bytes: Digest::of(b"lib's bytes"),
            ecosystem: timber_seams::Ecosystem::new("cargo"),
            name: timber_seams::EcosystemName::new("lib"),
            store_name: Name::new("artifact/cargo/lib@0.2.0"),
            output: timber_seams::OutputName::new("lib-pack"),
            build: timber_seams::BuildId::new("b7e1"),
            same_again: true,
            claims: vec![timber_core::Attached {
                kind: timber_seams::ClaimKind::Provenance,
                signer: timber_seams::SignerId::new("main"),
                envelope: Digest::of(b"the provenance's envelope"),
                on: Digest::of(b"lib's artifact"),
            }],
        };
        let published = Published::Version {
            component: ComponentName::new("lib"),
            version: timber_seams::Version::new("0.2.0"),
            tag: "lib-v0.2.0".into(),
            revision: Revision::new("4f2a9c1"),
            branch: Branch::new("main"),
            index: index.clone(),
            link: link.clone(),
            artifacts: vec![artifact.clone()],
            notes: None,
            store: Source::new(Seam::Store, "layout, /srv/timber"),
            caused: Said {
                own: Some(true),
                ..Said::default()
            },
        };
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Ok(nothing()),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![(ComponentName::new("lib"), Ok(published))],
            waiting: vec![],
        };
        let lines: Vec<String> = written(publish.clone())
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(
            lines[1..5],
            [
                format!("lib 0.2.0 (lib-v0.2.0) from 4f2a9c1: index {index}"),
                "  holds a change of its own".to_string(),
                format!("  link by main, envelope {}", link.envelope),
                format!(
                    "  cargo lib {}, named artifact/cargo/lib@0.2.0, from lib-pack by build b7e1",
                    artifact.digest
                ),
            ],
            "{lines:?}"
        );
        let json = answer_json(&Ok(publish));
        assert_eq!(
            json["value"]["components"][0]["value"]["link"],
            serde_json::to_value(&link).unwrap(),
            "{json}"
        );
        assert_eq!(
            json["value"]["components"][0]["value"]["link"]["kind"], "link",
            "{json}"
        );
    }

    fn beneath(said: &Said) -> String {
        let mut out = Vec::new();
        caused(&mut out, said).unwrap();
        String::from_utf8(out).unwrap()
    }

    /// `lint`'s `0.2.0` of `acme/tools` taken, and why it was not read.
    fn lint(unread: Option<SeamError>) -> Taken {
        Taken {
            takes: Takes {
                registry: "registry.example.com/acme".into(),
                repository: root("acme", "tools"),
                name: Name::new("lint:lint-v0.2.0"),
                index: Digest::of(b"lint 0.2.0's index"),
                after: Version::new("0.1.0"),
            },
            unread,
        }
    }

    #[test]
    fn the_text_says_what_a_version_took_and_whether_it_holds_a_change_of_its_own() {
        let mut said = Said {
            own: Some(false),
            takes: vec![lint(None)],
            ..Said::default()
        };
        assert_eq!(
            beneath(&said),
            "  holds no change of its own\n  took lint:lint-v0.2.0 of acme/tools\n"
        );
        said.own = Some(true);
        assert!(beneath(&said).starts_with("  holds a change of its own\n"));
        assert_eq!(
            beneath(&Said::default()),
            "  names no cause, so this version counts as new to every repository that uses it\n"
        );
    }

    #[test]
    fn the_text_says_why_a_version_taken_was_not_read_and_what_follows() {
        let store = Source::new(Seam::Store, "registry registry.example.com/acme");
        let not = SeamError::unreadable(&store, "lint", Some("connection refused".into()));
        let said = Said {
            own: Some(true),
            takes: vec![lint(Some(not))],
            ..Said::default()
        };
        assert_eq!(
            beneath(&said),
            "  holds a change of its own\n\
             \x20 took lint:lint-v0.2.0 of acme/tools, but what caused it is not known, \
             so this version counts as new to every repository that uses it:\n\
             \x20   the store (registry registry.example.com/acme) could not read lint\n\
             connection refused\n"
        );

        let origin = Source::history("origin");
        let not = |said: &str| SeamError::unreadable(&origin, "it", Some(said.into()));
        let said = Said {
            own: Some(true),
            unmerged: vec![Unmerged {
                revision: Revision::new("4f2a9c1"),
                why: not("unknown option"),
            }],
            unsaid: Some(Unsaid::Visibility(not("answered 503"))),
            ..Said::default()
        };
        let text = beneath(&said);
        for words in [
            "merge 4f2a9c1",
            "unknown option",
            "names no cause",
            "answered 503",
        ] {
            assert!(text.contains(words), "no {words} in {text}");
        }
        let many = beneath(&Said {
            own: Some(true),
            unsaid: Some(Unsaid::TooMany),
            ..Said::default()
        });
        assert!(many.contains("too many to name"), "{many}");
        assert!(!many.contains("32") && !many.contains("256"), "{many}");
    }

    #[test]
    fn the_text_names_the_policy_before_the_components() {
        let installation = |name: &str| PolicyInstallation {
            component: ComponentName::new("lib"),
            installation: InstallationName::new(name),
            channel: ChannelName::new("beta"),
            applied_by: None,
            machine: None,
            address: None,
            agents: timber_seams::AgentRules::default(),
        };
        let channel = |name: &str| PolicyChannel {
            component: ComponentName::new("lib"),
            channel: ChannelName::new(name),
            promotes_from: None,
            after: vec![],
            policy: None,
            require: vec![],
            approvers: vec![],
            followers_see: vec![],
        };
        let policy = DeclaredPolicy {
            installations: vec![installation("srv"), installation("web")],
            channels: vec![channel("beta"), channel("eu"), channel("stable")],
            ..nothing()
        };
        let publish = Publish {
            rooted: Some(Rooted::Recorded {
                root: root("acme", "site"),
            }),
            moved: None,
            policy: Ok(policy.clone()),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![unchanged()],
            waiting: vec![],
        };
        assert_eq!(
            written(publish.clone()),
            "recorded the root acme/site\n\
             policy at 4f2a9c1: 2 installations, 3 channels\n\
             lib unchanged since lib-v0.1.0\n"
        );
        let json = answer_json(&Ok(publish.clone()));
        assert_eq!(json["value"]["policy"], answer_json(&Ok(policy)), "{json}");
        assert_eq!(exit(&Ok(publish)), render::exit::<()>(&Ok(())));
    }

    // Requirement: An older policy is read without the keys that timber does
    // not know

    /// A publish under an older policy read without `aprovers` names it in
    /// its text and in its JSON; one of a clean policy says nothing of keys.
    #[test]
    fn unknown_key_answer_of_a_publish_names_the_key_or_says_nothing() {
        let publish = |unknown_keys| Publish {
            unknown_keys,
            ..under(Ok(declared_at(false)))
        };
        let named = publish(vec![timber_seams::UnknownKey {
            revision: Revision::new("4f2a9c1"),
            table: Some("[channels.stable]".into()),
            key: "aprovers".into(),
            instead: Some("approvers".into()),
        }]);
        let clean = publish(vec![]);
        assert_eq!(
            written(named.clone()),
            format!(
                "{}left out of the policy at 4f2a9c1: [channels.stable] aprovers, which timber \
                 does not know (approvers is the closest)\n",
                written(clean.clone())
            )
        );
        assert_eq!(exit(&Ok(named.clone())), render::OK);
        assert_eq!(
            answer_json(&Ok(named))["value"]["unknown_keys"],
            serde_json::json!([{
                "revision": "4f2a9c1",
                "table": "[channels.stable]",
                "key": "aprovers",
                "instead": "approvers",
            }])
        );
        let json = answer_json(&Ok(clean));
        assert_eq!(json["value"].get("unknown_keys"), None, "{json}");
    }

    #[test]
    fn a_policy_that_cannot_be_read_prints_its_words_and_exits_unreadable() {
        let unreadable = SeamError::unreadable(
            &Source::new(Seam::Policy, "file"),
            "the installations",
            Some("bad table".into()),
        );
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Err(unreadable.clone()),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![unchanged()],
            waiting: vec![],
        };
        let text = written(publish.clone());
        let mut beneath = Vec::new();
        render::not(&mut beneath, "  ", &unreadable).unwrap();
        assert_eq!(
            text,
            format!(
                "policy:\n{}lib unchanged since lib-v0.1.0\n",
                String::from_utf8(beneath).unwrap()
            )
        );
        assert!(text.contains("bad table"), "{text}");
        assert_eq!(exit(&Ok(publish)), render::code(&unreadable));
    }

    /// A policy the drive store refuses prints the store's reason in text and
    /// in JSON, and exits 1 though each component was published
    /// (absent-refused-and-unreadable-are-three-answers).
    #[test]
    fn a_policy_refused_prints_its_reason_and_exits_1() {
        let refused = SeamError::refused(
            &Source::new(Seam::DriveStore, "drive"),
            timber_seams::Why::Said,
            Some("the store takes no policy now".into()),
        );
        let publish = Publish {
            rooted: None,
            moved: None,
            policy: Err(refused),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![unchanged()],
            waiting: vec![],
        };
        let text = written(publish.clone());
        for named in [
            "the store takes no policy now",
            "\nlib unchanged since lib-v0.1.0\n",
        ] {
            assert!(text.contains(named), "{named} is not in {text}");
        }
        let json = answer_json(&Ok(publish.clone()));
        let policy = &json["value"]["policy"];
        assert_eq!(policy["error"]["kind"], "refused", "{json}");
        assert_eq!(policy["error"]["why"], "said", "{json}");
        assert_eq!(exit(&Ok(publish)), 1);
    }

    #[test]
    fn the_text_says_the_history_carried() {
        let (head, index) = (Digest::of(b"the head"), Digest::of(b"v1.2.0's index"));
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        let stable = ChannelId::new(None, ChannelName::new("stable"));
        let text = printed(Rooted::Carried(Carried {
            from: root("acme", "app"),
            to: root("acme", "site"),
            mark: Marked::Made,
            versions: vec![
                CarriedVersion {
                    name: Name::new("v1.0.0"),
                    carried: VersionCarried::NotHeld,
                },
                CarriedVersion {
                    name: Name::new("v1.1.0"),
                    carried: VersionCarried::HeldAlready,
                },
                CarriedVersion {
                    name: Name::new("v1.2.0"),
                    carried: VersionCarried::Copied,
                },
            ],
            channels: vec![
                CarriedChannel {
                    channel: beta,
                    head: head.clone(),
                    index: index.clone(),
                    name: ChannelCarried::Made,
                },
                CarriedChannel {
                    channel: stable,
                    head: head.clone(),
                    index: index.clone(),
                    name: ChannelCarried::HeldAlready,
                },
            ],
        }));
        assert_eq!(
            text,
            format!(
                "carried acme/app's history to acme/site: 2 versions, 2 channels\n\
                 \x20 v1.0.0 passed over: acme/app does not hold it\n\
                 \x20 beta made at {index}, its head {head}\n\
                 policy at 4f2a9c1: 0 installations, 0 channels\n\
                 no component was touched since its last release\n"
            )
        );
    }

    /// A publish carries two entries, and one is not held in the store
    /// left: the text names both stores, two entries carried, and the
    /// build identity the store left did not hold, before the policy; and
    /// the JSON carries the move as `moved`.
    #[test]
    fn publish_text_names_the_cache_it_carried() {
        let from = Source::new(Seam::Store, "registry ghcr.io/acme");
        let to = Source::new(Seam::Store, "registry registry.timber.dev/acme");
        let carried = |what: &[u8]| MovedEntry::Carried {
            digest: Digest::of(what),
        };
        let publish = Publish {
            rooted: None,
            moved: Some(Moved {
                from,
                to,
                entries: vec![
                    (
                        timber_seams::BuildId::new("lib-docs@4f2a9c1"),
                        carried(b"docs"),
                    ),
                    (
                        timber_seams::BuildId::new("lib-pack@4f2a9c1"),
                        carried(b"pack"),
                    ),
                    (
                        timber_seams::BuildId::new("site@4f2a9c1"),
                        MovedEntry::NotHeld,
                    ),
                ],
            }),
            policy: Ok(nothing()),
            declarations: Ok(declared_at(false)),
            unknown_keys: vec![],
            components: vec![unchanged()],
            waiting: vec![],
        };
        assert_eq!(
            written(publish.clone()),
            "carried the cache from registry ghcr.io/acme to registry registry.timber.dev/acme: \
             2 carried, 0 held already\n\
             \x20 site@4f2a9c1 not held in registry ghcr.io/acme\n\
             policy at 4f2a9c1: 0 installations, 0 channels\n\
             lib unchanged since lib-v0.1.0\n"
        );
        let json = answer_json(&Ok(publish));
        assert_eq!(
            json["value"]["moved"]["entries"][2],
            serde_json::json!({ "build": "site@4f2a9c1", "entry": "not_held" }),
            "{json}"
        );
    }

    #[test]
    fn the_declarations_of_a_judging_revision_are_named_after_the_policy() {
        let publish = under(Ok(declared_at(true)));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        declarations at 1b2c3d4, whose gate judged 4f2a9c1
        lib unchanged since lib-v0.1.0
        ");
        let json = answer_json(&Ok(publish.clone()));
        assert_eq!(
            json["value"]["declarations"],
            serde_json::json!({
                "answer": "ok",
                "value": { "revision": "1b2c3d4", "named": true, "components": ["lib"] },
            }),
            "{json}"
        );
        assert_eq!(exit(&Ok(publish)), 0);
    }

    #[test]
    fn a_judging_revision_that_declares_no_component_is_named_with_its_file_and_exits_0() {
        let publish = under(Ok(DeclaredAt {
            declares: Declares::Lacks(".config/timber.toml".into()),
            ..declared_at(true)
        }));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        1b2c3d4 holds no .config/timber.toml: no component declared
        ");
        let json = answer_json(&Ok(publish.clone()));
        assert_eq!(
            json["value"]["declarations"]["value"],
            serde_json::json!({
                "revision": "1b2c3d4",
                "named": true,
                "lacks": ".config/timber.toml",
            }),
            "{json}"
        );
        assert_eq!(json["value"]["components"], serde_json::json!([]));
        assert_eq!(exit(&Ok(publish)), 0);
    }

    #[test]
    fn a_landing_that_names_no_judging_revision_prints_no_line_of_its_declarations() {
        let publish = under(Ok(declared_at(false)));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        lib unchanged since lib-v0.1.0
        ");
        let json = answer_json(&Ok(publish));
        assert_eq!(
            json["value"]["declarations"]["value"],
            serde_json::json!({ "revision": "4f2a9c1", "named": false, "components": ["lib"] }),
            "{json}"
        );
    }

    #[test]
    fn declarations_that_cannot_be_read_print_their_words_and_exit_unreadable() {
        let unreadable = SeamError::unreadable(
            &Source::new(Seam::Policy, "file"),
            "the declarations at 1b2c3d4",
            Some("bad file".into()),
        );
        let publish = under(Err(unreadable.clone()));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        declarations:
          the policy (file) could not read the declarations at 1b2c3d4
        bad file
        ");
        assert_eq!(exit(&Ok(publish)), render::code(&unreadable));
    }

    #[test]
    fn declarations_refused_print_both_components_and_exit_refused() {
        let refused = SeamError::refused(
            &Source::new(Seam::Policy, "file"),
            timber_seams::Why::DeclaredTwice {
                first: ComponentName::new("lib"),
                second: ComponentName::new("web"),
                what: "prefix `v`".into(),
            },
            None,
        );
        let publish = under(Err(refused.clone()));
        insta::assert_snapshot!(written(publish.clone()), @r"
        policy at 4f2a9c1: 0 installations, 0 channels
        declarations:
          the policy (file) refused: the components lib and web declare one prefix `v`
        ");
        assert_eq!(exit(&Ok(publish)), render::code(&refused));
    }

    // Requirement: A publish with no revision then makes the policy's moves;
    // The moves of a publish are made beside its answer

    use clap::Parser as _;
    use timber_fakes::{Fault, PolicyOp, Times};
    use timber_seams::{
        Approvers, AskedOf, Audience, ClaimKind, CodeBuild, DriveStore, NamedSigner,
        ReleaseBinding, Required, RequiredClaim, StartedBy,
    };

    use crate::commands::command_line::Host;
    use crate::profiles::drive_store::drive::alone::Alone;
    use crate::profiles::drive_store::drive::live::{Keeping, Reading};
    use crate::profiles::drive_store::drive::open;
    use crate::Cli;

    fn listed(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: format!("{id}'s key"),
            kinds: kinds.to_vec(),
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }

    /// A host whose repository's `beta` follows each publish, promoted by the
    /// host itself, and requires a claim of each kind of `requires` by
    /// `desk`.
    fn following(requires: &[ClaimKind]) -> Host {
        let host = Host::new();
        let main = Branch::new("main");
        let signer = SignerId::new("host");
        host.fakes.signer.in_run(&signer, Some(&main));
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        let promoter = listed("host", &[ClaimKind::Provenance, ClaimKind::Promotion]);
        let claims = requires.iter().map(|kind| RequiredClaim {
            kind: *kind,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![listed("desk", &[*kind])],
            asked_of: AskedOf::Built,
        });
        let required = Required::Channel {
            claims: claims.collect(),
            promotes_from: None,
            promoted_by: vec![promoter.clone()],
            approvers: Approvers::NoneNamed(vec![promoter]),
        };
        let audience = Audience::Channel(beta.clone());
        host.fakes.policy.require(audience, required);
        host.fakes.policy.auto(&beta, false);
        host
    }

    /// `drive_store` holds no publish, which it answers as absent.
    fn nothing_recorded(drive_store: &dyn DriveStore) {
        let held = drive_store.published(None);
        assert!(matches!(held, Err(SeamError::Absent(_))), "{held:?}");
    }

    fn document(printed: &str) -> serde_json::Value {
        serde_json::from_str(printed).unwrap_or_else(|e| panic!("{e}: {printed}"))
    }

    #[test]
    fn branch_published_is_one_document_of_the_publish_and_of_each_move() {
        let host = following(&[]);
        let (code, printed) = host.run(&["publish", "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let printed = document(&printed);
        let of_publish = &printed["publish"]["value"]["components"][0]["value"];
        assert_eq!(of_publish["version"], "0.1.0", "{printed}");
        assert_eq!(of_publish["revision"], host.head.as_str(), "{printed}");
        let [version, reports] = printed["follow"].as_array().unwrap().as_slice() else {
            panic!("not two moves: {printed}")
        };
        assert_eq!(version["version"], "0.1.0", "{printed}");
        assert_eq!(version["component"], "repository", "{printed}");
        let beta = &version["value"]["channels"][0];
        assert_eq!(beta["value"]["promoted"], "moved", "{printed}");
        assert_eq!(reports.get("version"), None, "{printed}");
        assert_eq!(reports["answer"], "ok", "{printed}");
        assert_eq!(printed["drive"], "local", "{printed}");
        assert_eq!(printed.get("value"), None, "{printed}");
    }

    /// A project's first publish, recorded in timber's own store of a drive,
    /// which holds nothing yet and answers absent for it; the next start finds
    /// that publish there.
    #[test]
    fn branch_published_first_in_a_drives_store_that_holds_no_publish() {
        let host = following(&[]);
        let state = tempfile::TempDir::new().unwrap();
        let opened = || {
            let repository = RepositoryName {
                owner: "acme".into(),
                name: "app".into(),
            };
            let drive = open::local();
            let reading = Reading::new(state.path(), &drive, false);
            let keeping = Keeping::new(&repository, &[]);
            Alone::open(state.path(), &drive, None, keeping, reading).unwrap()
        };
        nothing_recorded(&opened());

        for promoted in ["moved", "there"] {
            let (code, printed) = host.run_recording_in(Box::new(opened()), &["publish", "--json"]);
            assert_eq!(code, render::OK, "{printed}");
            let printed = document(&printed);
            let of_publish = &printed["publish"]["value"]["components"][0]["value"];
            assert_eq!(of_publish["version"], "0.1.0", "{printed}");
            let beta = &printed["follow"][0]["value"]["channels"][0];
            assert_eq!(beta["value"]["promoted"], promoted, "{printed}");

            let held = opened().published(None).unwrap();
            let [first] = held.as_slice() else {
                panic!("not one publish: {held:?}")
            };
            assert_eq!(first.version.as_str(), "0.1.0");
        }
        nothing_recorded(&host.fakes.drive_store);
    }

    #[test]
    fn branch_published_as_text_prints_the_publish_and_then_each_move() {
        let (code, printed) = following(&[]).run(&["publish"]);
        assert_eq!(code, render::OK, "{printed}");
        let at = |words: &str| {
            let found = printed.find(words);
            found.unwrap_or_else(|| panic!("{words:?} is not in {printed}"))
        };
        let order = [
            at("repository 0.1.0 (v0.1.0) from "),
            at("  beta moved "),
            at("the reports of repository:\n"),
            at("drive local\n"),
        ];
        assert!(order.is_sorted(), "{printed}");
    }

    /// The publish is made and its channel is refused a claim that it wants:
    /// the command's exit is the refusal's.
    #[test]
    fn branch_exit_is_the_worst_of_the_publish_and_its_moves() {
        let host = following(&[ClaimKind::Review]);
        let (code, printed) = host.run(&["publish", "--json"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        let printed = document(&printed);
        assert_eq!(printed["publish"]["answer"], "ok", "{printed}");
        let beta = &printed["follow"][0]["value"]["channels"][0];
        assert_eq!(beta["error"]["kind"], "refused", "{printed}");
    }

    #[test]
    fn branch_whose_landing_does_not_answer_is_unreadable_and_nothing_is_published() {
        let host = following(&[]);
        host.fakes.landing.unreachable("Operation timed out");
        for (args, words) in [
            (&["publish"][..], "Operation timed out"),
            (&["publish", "--json"], "\"follow\": []"),
        ] {
            let (code, printed) = host.run(args);
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert!(printed.contains(words), "{printed}");
        }
        nothing_recorded(&host.fakes.drive_store);
    }

    // Requirement: A publish that can't know the newest landing moves nothing

    /// A landing bound to no remote can't see what landed at the branch's: a
    /// publish of the branch is refused naming the remote and the line to
    /// write, and a revision named is published, since that moves nothing.
    #[test]
    fn branch_of_a_remote_that_the_landing_does_not_read_is_refused_and_moves_nothing() {
        let host = following(&[]);
        host.follows_origin();
        let (code, printed) = host.run_reading_no_remote(&["publish"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        for words in ["[landing]", "a newer one at origin", "remote = \"origin\""] {
            assert!(printed.contains(words), "{words} is not in {printed}");
        }
        nothing_recorded(&host.fakes.drive_store);
        let (code, printed) = host.run_reading_no_remote(&["publish", "HEAD"]);
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(tags_at_the_shared_history(&host), ["v0.1.0"]);
    }

    /// The tags that the history beside `host`'s checkout holds.
    fn tags_at_the_shared_history(host: &Host) -> Vec<String> {
        let shared = git2::Repository::open(host.root().join("shared.git")).unwrap();
        let names = shared.tag_names(None).unwrap();
        let names = names.iter().map(|name| name.unwrap().unwrap().to_string());
        names.collect()
    }

    // Requirement: A publish needs a remote for its tag

    /// With no remote named anywhere no other clone would see the tag, so
    /// nothing is made and the words say what to write. Once the landing names
    /// the remote, the same landing's tag goes there.
    #[test]
    fn branch_with_no_remote_named_is_refused_before_anything_is_made() {
        let host = following(&[]);
        for args in [
            &["publish"][..],
            &["publish", "HEAD"],
            &["publish", "--json"],
            &["publish", "HEAD", "--json"],
        ] {
            let (code, printed) = host.run_reading_no_remote(args);
            assert_eq!(code, render::REFUSED, "{args:?}: {printed}");
            for words in [
                "[landing]",
                "branch.main.remote",
                "would stay in this clone",
            ] {
                assert!(
                    printed.contains(words),
                    "{args:?}: {words} is not in {printed}"
                );
            }
        }
        nothing_recorded(&host.fakes.drive_store);
        assert!(host.fakes.store.calls().is_empty(), "the store was asked");
        let own = git2::Repository::open(&host.repo).unwrap();
        assert_eq!(own.tag_names(None).unwrap().len(), 0);

        let (code, printed) = host.run(&["publish"]);
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(tags_at_the_shared_history(&host), ["v0.1.0"]);
    }

    /// A repository with no remote is refused before anything is made, also
    /// where `[landing]` names a remote that it does not have.
    #[test]
    fn branch_of_a_repository_with_no_remote_is_refused_with_the_lines_to_write() {
        for args in [
            &["publish"][..],
            &["publish", "HEAD"],
            &["publish", "--json"],
        ] {
            let host = following(&[]);
            let own = git2::Repository::open(&host.repo).unwrap();
            own.remote_delete("origin").unwrap();
            for (code, printed) in [host.run(args), host.run_reading_no_remote(args)] {
                assert_eq!(code, render::REFUSED, "{args:?}: {printed}");
                for words in [
                    "This repository has no remote",
                    "git remote add origin <host>:<owner>/<name>.git",
                    "git push -u origin main",
                ] {
                    assert!(printed.contains(words), "{args:?}: {printed}");
                }
                assert!(!printed.contains("[landing]"), "{args:?}: {printed}");
            }
            nothing_recorded(&host.fakes.drive_store);
            assert!(host.fakes.store.calls().is_empty(), "the store was asked");
            assert_eq!(own.tag_names(None).unwrap().len(), 0);
        }
    }

    /// `timber publish` refused in `host`'s repository, which has no remote or
    /// not the one named: each line that it gives to run.
    fn lines_of(host: &Host, landing: Option<&str>) -> Vec<String> {
        let (code, printed) = host.run_reading(landing, &["publish"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        nothing_recorded(&host.fakes.drive_store);
        let lines = printed.lines().filter_map(|line| line.strip_prefix("  "));
        let lines = lines.map(|line| line.trim_start().to_string());
        lines.filter(|line| line.starts_with("git ")).collect()
    }

    /// The one branch is `master`: its commits get the name that the publish
    /// reads, and with no commit yet the first one comes before.
    #[test]
    fn branch_that_the_repository_lacks_is_made_by_the_lines_to_write() {
        let host = following(&[]);
        let own = git2::Repository::open(&host.repo).unwrap();
        own.remote_delete("origin").unwrap();
        let mut main = own.find_branch("main", git2::BranchType::Local).unwrap();
        main.rename("master", false).unwrap();
        let rest = [
            "git branch main",
            "git remote add origin <host>:<owner>/<name>.git",
            "git push -u origin main",
        ];
        assert_eq!(lines_of(&host, None), rest);

        own.set_head("refs/heads/trunk").unwrap();
        let first = "git commit --allow-empty -m \"chore: the repository\"";
        assert_eq!(lines_of(&host, None), [&[first], &rest[..]].concat());
        own.set_head("refs/heads/main").unwrap();
        assert_eq!(lines_of(&host, None), [&[first], &rest[1..]].concat());
    }

    /// git takes no address for a remote's name, and no answer prints a
    /// password or a token.
    #[test]
    fn branch_whose_landing_gives_an_address_adds_it_as_origin() {
        let host = following(&[]);
        let own = git2::Repository::open(&host.repo).unwrap();
        own.remote_delete("origin").unwrap();
        let hidden = Some("<the address that [landing] names>");
        for (address, shown) in [
            ("https://example.com/sites/shop.git", None),
            ("ssh://git@example.com/sites/shop.git", None),
            ("studio:sites/shop.git", None),
            ("https://me:s3cret@example.com/sites/shop.git", hidden),
            ("https://s3cret@example.com/sites/shop.git", hidden),
            ("https://me:ab/s3cret@example.com/sites/shop.git", hidden),
            ("https://me:ab#s3cret@example.com/sites/shop.git", hidden),
            ("https://me:ab?s3cret@example.com/sites/shop.git", hidden),
            ("https://example.com/sites/shop.git#s3cret", hidden),
        ] {
            let shown = shown.unwrap_or(address);
            let lines = [
                format!("git remote add origin {shown}"),
                "git push -u origin main".into(),
            ];
            assert_eq!(lines_of(&host, Some(address)), lines);
            for args in [&["publish"][..], &["publish", "--json"]] {
                let (_, printed) = host.run_reading(Some(address), args);
                assert!(!printed.contains("s3cret"), "{args:?}: {printed}");
            }
        }
    }

    #[test]
    fn branch_whose_landing_names_a_remote_that_the_repository_lacks_says_what_to_write() {
        let host = following(&[]);
        let line = "git remote add upstream <host>:<owner>/<name>.git";
        assert_eq!(lines_of(&host, Some("upstream")), [line]);
        let (_, printed) = host.run_reading(Some("upstream"), &["publish"]);
        for words in ["[landing]", "remote upstream", "one that it has (origin)"] {
            assert!(printed.contains(words), "{words} is not in {printed}");
        }
        assert!(host.fakes.store.calls().is_empty(), "the store was asked");
    }

    /// The landing's remote counts over the one that git names for the branch.
    #[test]
    fn branch_whose_landing_and_git_name_two_remotes_claims_at_the_landings() {
        let host = following(&[]);
        let repo = git2::Repository::open(&host.repo).unwrap();
        let fork = host.root().join("fork.git");
        git2::Repository::init_bare(&fork).unwrap();
        repo.remote("fork", fork.to_str().unwrap()).unwrap();
        let mut config = repo.config().unwrap();
        config.set_str("branch.main.remote", "fork").unwrap();
        let (code, printed) = host.run(&["publish"]);
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(tags_at_the_shared_history(&host), ["v0.1.0"]);
        let fork = git2::Repository::open(&fork).unwrap();
        assert_eq!(fork.tag_names(None).unwrap().len(), 0);
    }

    /// With a revision, the answer has the one form of a publish and no
    /// channel is moved.
    #[test]
    fn branch_is_not_followed_where_a_revision_is_named() {
        let host = following(&[]);
        let (code, printed) = host.run(&["publish", "HEAD", "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let printed = document(&printed);
        assert_eq!(printed["answer"], "ok", "{printed}");
        assert_eq!(printed.get("follow"), None, "{printed}");
        let beta = ChannelId::new(None, ChannelName::new("beta"));
        let moved = host.fakes.drive_store.chain(&beta);
        assert!(moved.map_or(true, |chain| chain.claims.is_empty()));
    }

    // Requirement: Publish takes its drive and its branch from a file

    /// `held` written beside `host`'s repository; the file's path.
    fn params_file(host: &Host, held: &str) -> String {
        let file = host.root().join("p.json");
        std::fs::write(&file, held).unwrap();
        file.display().to_string()
    }

    /// `args` as the command line parses them.
    fn parsed(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
    }

    #[test]
    fn params_publish_the_branch_into_the_drive_and_move_its_channels() {
        let host = following(&[]);
        let file = params_file(&host, r#"{"drive": "d1", "branch": "main"}"#);
        let (code, printed) = host.run(&["publish", "--params", &file, "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let printed = document(&printed);
        let of_publish = &printed["publish"]["value"]["components"][0]["value"];
        assert_eq!(of_publish["version"], "0.1.0", "{printed}");
        assert_eq!(of_publish["branch"], "main", "{printed}");
        let beta = &printed["follow"][0]["value"]["channels"][0];
        assert_eq!(beta["value"]["promoted"], "moved", "{printed}");
        assert_eq!(printed["drive"], "d1", "{printed}");
    }

    /// The file's drive is the one whose store is opened, whatever drive the
    /// environment names and whichever keeps the repository, and the line that
    /// says which drive it is names the file.
    #[test]
    fn params_name_the_drive_over_the_environments() {
        let host = following(&[]);
        let file = params_file(&host, r#"{"drive": "d1", "branch": "main"}"#);
        let mut cli = parsed(&["publish", "--params", &file]).unwrap();
        cli.take_params(&host.repo).unwrap();
        assert_eq!(cli.command.drive(), Some("d1"));
        let config = host.root().join("config");
        std::fs::create_dir_all(config.join("flume")).unwrap();
        let kept = "format = \"weir-host-drives/1\"\ndefault_drive = \"d3\"\n\n\
                    [[drives]]\nid = \"d1\"\n\n[[drives]]\nid = \"d3\"\n";
        std::fs::write(config.join("flume/host.toml"), kept).unwrap();
        let config = config.display().to_string();
        for variable in ["d2", ""] {
            let set = [("TIMBER_DRIVE", variable), ("XDG_CONFIG_HOME", &config)];
            let taken = crate::profiles::run::under_env(&set, || {
                crate::bindings::command_drive(&host.repo, cli.command.drive())
            })
            .unwrap();
            assert_eq!(taken.id.as_str(), "d1");
            assert_eq!(
                taken.line_naming(cli.command.drive_named_by()),
                "drive d1, which the file of --params names"
            );
        }
        let typed = parsed(&["publish", "--drive", "d1"]).unwrap();
        assert_eq!(typed.command.drive_named_by(), "--drive");
    }

    /// A launch's publish that can't know the newest landing says so and
    /// publishes nothing, as one with its arguments typed.
    #[test]
    fn params_of_a_branch_whose_newest_landing_is_not_known_publish_nothing() {
        let host = following(&[]);
        host.follows_origin();
        let file = params_file(&host, r#"{"drive": "d1", "branch": "main"}"#);
        let (code, printed) = host.run_reading_no_remote(&["publish", "--params", &file]);
        assert_eq!(code, render::REFUSED, "{printed}");
        for words in ["[landing]", "a newer one at origin", "drive d1"] {
            assert!(printed.contains(words), "{words} is not in {printed}");
        }
        nothing_recorded(&host.fakes.drive_store);
    }

    #[test]
    fn params_beside_another_argument_are_refused_naming_both() {
        for (beside, named) in [
            (&["HEAD"][..], "REVISION"),
            (&["--branch", "main"], "--branch"),
            (&["--component", "site"], "--component"),
            (&["--drive", "d1"], "--drive"),
        ] {
            let args = [&["publish", "--params", "p.json"][..], beside].concat();
            let refused = parsed(&args).expect_err("both were taken");
            assert_eq!(refused.exit_code(), 2, "{args:?}: {refused}");
            let words = refused.to_string();
            for named in ["--params", named] {
                assert!(words.contains(named), "no {named} in {words}");
            }
        }
    }

    /// A file that is missing or wrong is the answer, with nothing opened,
    /// asked, signed or recorded.
    #[test]
    fn params_that_cannot_be_read_answer_for_the_publish_and_ask_nothing() {
        let host = following(&[]);
        let missing = host.root().join("none.json").display().to_string();
        let held = r#"{"drive": "d1", "branch": "main", "revision": "HEAD"}"#;
        let wrong = params_file(&host, held);
        for (file, named) in [(&missing, "No such file"), (&wrong, "revision")] {
            let args = ["publish", "--params", file];
            let (code, printed) = host.run(&args);
            assert_eq!(code, render::UNREADABLE, "{printed}");
            for named in [file, named, "drive, branch"] {
                assert!(printed.contains(named), "no {named} in {printed}");
            }

            let (code, printed) = host.run(&[&args[..], &["--json"]].concat());
            assert_eq!(code, render::UNREADABLE, "{printed}");
            let error = document(&printed)["publish"]["error"].to_string();
            for named in [file, named] {
                assert!(error.contains(named), "no {named} in {printed}");
            }

            let bound = parsed(&args).unwrap().bound(&host.repo);
            assert!(matches!(bound, Err(SeamError::Unreadable(_))));
        }
        assert!(host.fakes.store.calls().is_empty(), "the store was asked");
        assert!(host.fakes.signer.calls().is_empty(), "a signer was asked");
        nothing_recorded(&host.fakes.drive_store);
    }

    // Requirement: timber starts no build in AWS, and does not take its place

    fn started_by(publish: Option<StartedBy>) -> ReleaseBinding {
        ReleaseBinding {
            publish,
            codebuild: Some(CodeBuild {
                project: "acme-pool-release".into(),
                region: "us-west-2".into(),
            }),
        }
    }

    fn in_a_build() -> ReleaseBinding {
        started_by(Some(StartedBy::Ci("codebuild".into())))
    }

    /// `args` refused for the build in AWS, with nothing asked or made.
    fn refused_for_the_build(host: &Host, args: &[&str]) {
        let (code, printed) = host.run(args);
        assert_eq!(code, render::REFUSED, "{args:?}: {printed}");
        for named in [
            "[publish] in .config/timber.toml",
            "acme-pool-release",
            "us-west-2",
            "starts no build in AWS",
        ] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        assert!(host.fakes.store.calls().is_empty(), "the store was asked");
        assert!(host.fakes.signer.calls().is_empty(), "a signer was asked");
        nothing_recorded(&host.fakes.drive_store);
        assert_eq!(host.fakes.drive_store.refusals_recorded(), []);
        let tags = git2::Repository::open(&host.repo).unwrap().tag_names(None);
        assert_eq!(tags.unwrap().len(), 0);
    }

    #[test]
    fn codebuild_named_for_a_publish_refuses_it_before_anything_is_asked() {
        for args in [&["publish"][..], &["publish", "HEAD"]] {
            let host = following(&[]);
            host.fakes.policy.releases_at(&host.head, in_a_build());
            refused_for_the_build(&host, args);
        }
    }

    /// The checkout's `main` holds a commit that has not landed.
    #[test]
    fn codebuild_landed_beneath_an_unlanded_head_refuses_the_publish() {
        let host = following(&[]);
        host.fakes.policy.releases_at(&host.head, in_a_build());
        assert_ne!(host.commit_all("feat: not pushed"), host.head);
        refused_for_the_build(&host, &["publish", host.head.as_str()]);
        refused_for_the_build(&host, &["publish"]);
    }

    #[test]
    fn codebuild_landed_refuses_the_publish_in_a_checkout_with_no_such_branch() {
        let host = following(&[]);
        host.fakes.policy.releases_at(&host.head, in_a_build());
        let repo = git2::Repository::open(&host.repo).unwrap();
        let head = git2::Oid::from_str(host.head.as_str()).unwrap();
        repo.set_head_detached(head).unwrap();
        let main = repo.find_branch("main", git2::BranchType::Local);
        main.unwrap().delete().unwrap();
        refused_for_the_build(&host, &["publish", host.head.as_str()]);
        refused_for_the_build(&host, &["publish"]);
    }

    /// `host`'s `main` left at its first commit, behind a second that landed.
    fn behind(host: &Host) -> Revision {
        let newest = host.commit_all("feat: landed elsewhere");
        host.fakes.landing.land(&Branch::new("main"), &newest);
        let repo = git2::Repository::open(&host.repo).unwrap();
        let first = git2::Oid::from_str(host.head.as_str()).unwrap();
        repo.reference("refs/heads/main", first, true, "behind")
            .unwrap();
        newest
    }

    /// The newest landing's `[publish]` counts, and not the older one that the
    /// checkout's `main` holds.
    #[test]
    fn codebuild_of_the_newest_landing_counts_where_the_checkout_is_behind() {
        let host = following(&[]);
        let newest = behind(&host);
        host.fakes.policy.releases_at(&newest, in_a_build());
        refused_for_the_build(&host, &["publish"]);
        refused_for_the_build(&host, &["publish", host.head.as_str()]);

        let host = following(&[]);
        behind(&host);
        host.fakes.policy.releases_at(&host.head, in_a_build());
        let (_, printed) = host.run(&["publish", host.head.as_str()]);
        assert!(!printed.contains("AWS"), "{printed}");
    }

    /// The newest landing can't be asked for, so the revision named is judged.
    #[test]
    fn codebuild_at_the_named_revision_counts_where_the_newest_is_not_read() {
        let host = following(&[]);
        host.fakes.policy.releases_at(&host.head, in_a_build());
        host.commit_all("feat: not pushed");
        let fault = Fault::Unreadable("Operation timed out".into());
        let newest = timber_fakes::LandingOp::Newest;
        host.fakes.landing.fault(newest, fault, Times::Once);
        refused_for_the_build(&host, &["publish", host.head.as_str()]);
    }

    #[test]
    fn codebuild_not_named_for_a_publish_leaves_it_to_the_computer() {
        for publish in [
            Some(StartedBy::Ci("github-actions".into())),
            Some(StartedBy::Kind("timber/publish".into())),
            Some(StartedBy::Schedule("launchd".into())),
            None,
        ] {
            let host = following(&[]);
            let binding = started_by(publish.clone());
            host.fakes.policy.releases_at(&host.head, binding);
            let (code, printed) = host.run(&["publish"]);
            assert_eq!(code, render::OK, "{publish:?}: {printed}");
            assert!(printed.contains("0.1.0"), "{publish:?}: {printed}");
        }
    }

    /// What can't be read here is the core's to answer, which answers each
    /// part of the policy that it reads.
    #[test]
    fn codebuild_that_cannot_be_read_is_left_to_the_core() {
        let host = following(&[]);
        host.fakes.policy.releases_at(&host.head, in_a_build());
        for op in [PolicyOp::Release, PolicyOp::Declarations] {
            let fault = Fault::Unreadable("the object is missing".into());
            host.fakes.policy.fault(op, fault, Times::Once);
        }
        let (code, printed) = host.run(&["publish", "HEAD"]);
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(printed.contains("the object is missing"), "{printed}");
        assert!(!printed.contains("AWS"), "{printed}");
    }
}
