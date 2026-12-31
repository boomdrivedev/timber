//! The `timber` command line, timber's first surface, whole but for the
//! name of its build, which the program hands [`main`].
//! `timber publish`, `timber verify`, `timber status`, `timber
//! sync`, `timber push`, `timber rebuild`, `timber promote`, `timber
//! apply` and `timber policy` each turn their arguments into one question
//! to the one core and render its answer, as text for a person or, with `--json`, as the answer itself
//! for a program; none reads a seam, the record or the history itself, or
//! computes a version, a digest, a signer or a channel of its own
//! (every-surface-renders-the-one-cores-answer). Absent, refused and
//! unreadable are three answers with three exit codes, and a refusal
//! prints the source's own words beside timber's
//! (absent-refused-and-unreadable-are-three-answers).
//!
//! `publish`, `verify`, `sync`, `push`, `rebuild` and `promote` are bound
//! by the host's bindings file (the-host-binds-its-seams-in-one-file) and
//! the repository's policy file ([`bindings`]): on a host with no
//! bindings file they answer absent naming it, and a broken one
//! unreadable, each in its own form and with its own exit. `status` is
//! bound to the landing, the policy, the drive store and the store, opened and
//! never made, a store that cannot be opened answering every operation
//! with the opening's words, and every signer verify-only, reaching no
//! service; on a host with no bindings file, to the givens
//! (a-host-with-no-bindings-file-is-bound-to-the-givens); a binding it
//! cannot make is its channels' answer, and the host's record answers
//! beside it
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
//! `policy` is bound to the landing, the policy and the drive store, with no
//! store and no signer, and a binding it cannot make is its answer.
//! `apply` is bound to the landing, the policy and the drive store, signing
//! its report as the host's signer, with the store opened and never made
//! and every target profile built beside it, and a binding it cannot make
//! is its answer; it alone reads credentials, through [`credentials`].
//! `init` is bound to the landing, the policy and the targets, with no
//! store opened. `timber check` is bound to nothing: it reads the
//! checkout's policy before a merge, and refuses what an apply of it would
//! (a-plugins-check-is-a-program-that-its-project-pins-and-runs). `timber
//! serve` is the host's one serving process,
//! timber's second surface: it binds nothing itself, and answers each
//! request from the one core over the binding of the checkout that named
//! the repository (one-serving-process-answers-a-host).

use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use timber_core::History;
use timber_seams::{
    printable, NamedSigner, Seam, SeamError, SeamResult, Seams, SharedHistory, SignerId, Source,
    TreeMerge,
};

use crate::profiles::setup::unseen::Unseen;

pub mod bindings;
mod clock;
pub mod commands;
pub mod credentials;
pub mod profiles;
pub mod render;
pub mod version;
mod visibility;

pub use version::Build;

/// Build once, sign everything, promote with proof, in your own account.
#[derive(Debug, Parser)]
#[command(name = "timber", about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Offer a landed revision's artifacts as a version of each component
    /// it publishes, each with its provenance, the index last.
    Publish(commands::publish::PublishArgs),
    /// Tell which signer the policy names made each attestation on a
    /// version, and whether each counts; or, with --export, check a
    /// drive's export under the trusted root --trust gives alone; or,
    /// with --proof, check the proof that a deploy was handed, with your
    /// own policy file alone.
    Verify(commands::verify::VerifyArgs),
    /// Where each channel is and the promotions that put it there, from
    /// the drive store, beside the versions this host published, from its own
    /// record.
    Status(commands::status::StatusArgs),
    /// Compare a version with the checks that a channel requires, and ask
    /// the merge queue to run each one that is missing. It asks for no check
    /// that failed, since a later pass at the same commit does not count, and
    /// waits for none: run it again to see how they stand. timber never runs
    /// it by itself, and in a CI job it asks for nothing.
    Qualify(commands::qualify::QualifyArgs),
    /// Render the cache entries a landed revision's passing verdicts name
    /// into this checkout, where its tools read them, and each layout of
    /// the versions its lockfiles pin that the policy admits.
    Sync(commands::sync::SyncArgs),
    /// Write the cache entries of a landing's passing builds to the store,
    /// from what its build left on this host, after the landing; with
    /// --left, those this checkout's run left with a pass, before it; with
    /// an absolute path, those of a run of the merge queue, one for each
    /// file of that folder.
    Push(commands::push::PushArgs),
    /// Rebuild this host's record of the versions it published from the
    /// store and git.
    Rebuild(commands::rebuild::RebuildArgs),
    /// Move a channel to a version of its component, judged under the
    /// channel's policy and held in the promotion chain before the store follows,
    /// or back to the version it moved from.
    Promote(commands::promote::PromoteArgs),
    /// The policy's move, which a host that signs as one of the channel's
    /// promoters, a computer or a workflow, runs after a publish: each
    /// channel that follows each publish moved to the version given, or,
    /// with none, each channel an `after` makes moved to what its
    /// installations last reported and each auto channel bound to another
    /// moved to the newest version its bound channel held whose
    /// requirements hold, each signed by the host's signer as one of its
    /// promoters. A channel wanting a requirement that may yet hold waits,
    /// recording nothing.
    Follow(commands::follow::FollowArgs),
    /// Converge one installation on its channel's head, the claims the
    /// channel's policy requires of it judged before its target is handed
    /// the version.
    Apply(commands::apply::ApplyArgs),
    /// The checkout's own `.config/timber.toml` read before a merge, and
    /// each part of it refused that an apply would refuse, offline and
    /// with no key. Beside it are read `.config/sluice.toml` and, of the
    /// workflows, `timber.yml`, `sluice.yml` and each that a signer of the
    /// policy names; with --strict-workflows, every workflow.
    Check(commands::check::CheckArgs),
    /// The policy in force at the branch's landed head: what acceptance
    /// and a layout require, how long cache entries are kept, each trust
    /// domain it pins, and every channel, the givens among them, with how
    /// each moves, its claims and its promoters.
    Policy(commands::policy::PolicyArgs),
    /// Remove each cache entry pushed longer ago than the keeping time
    /// the policy gives at a landed revision, thirty days unless it says
    /// otherwise.
    Prune(commands::prune::PruneArgs),
    /// Set up what each installation's deploy reads its keys by, from the
    /// policy at the branch's landed head, whose `[secrets]` says where the
    /// keys are and what opens them: each key its place lacks, asked for
    /// hidden, and the place's sign-in and address where the deploy runs,
    /// on GitHub or this machine. It does only what is missing, and makes
    /// no place that holds keys. With `--key`, and no cloud, `init` makes
    /// the host's local trust domain instead, its first entry the owner's
    /// key that `--key` names, a security key or a plain SSH key, registers
    /// the owner's second key, and prints the `[roots]` table that pins the domain. `init actions`
    /// writes `.github/workflows/timber.yml` from the policy in this
    /// checkout, one job whose one step is timber's action, run on the
    /// pushes of the branch that `--branch` names.
    Init(commands::init::InitArgs),
    /// Every key of every principal of the host's local trust domain, the
    /// owner's and each machine's, each with the entry that registered it
    /// and any that revoked it, and the warning while fewer than two keys
    /// sign as an owner. `keys signing` says which key signs for you on this
    /// computer.
    Keys(commands::keys::KeysArgs),
    /// The host's trust domain's ledger: `stores`, each store whose signed
    /// head it holds and counts, with its newest head, and each head that
    /// counts for nothing with why; `entries`, every entry of it, whole, for
    /// a tool that checks them itself; `head`, the head of another tool's
    /// store signed and taken into it.
    Ledger(commands::ledger::LedgerArgs),
    /// The host's one serving process: every repository a checkout named,
    /// each as a page and as JSON, at the core's address, until idle or for
    /// as long as the host's service manager keeps it.
    Serve(commands::serve::ServeArgs),
}

impl Cli {
    /// What the command's file of `--params` gives, taken into its arguments;
    /// a relative path is of `at`. Nothing for a command given none.
    pub fn take_params(&mut self, at: &Path) -> SeamResult<()> {
        match &mut self.command {
            Command::Publish(args) => args.take_params(at),
            Command::Apply(args) => args.take_params(at),
            _ => Ok(()),
        }
    }

    /// The binding the command is made in the repository at `at`, once its
    /// file of `--params` is taken, so that the drive whose store is opened is
    /// the file's. A file that can't be read answers in place of the binding,
    /// with nothing opened.
    pub fn bound(&mut self, at: &Path) -> SeamResult<Binding> {
        self.take_params(at)?;
        self.command.binding(at)
    }
}

impl Command {
    /// The drive the command names with `--drive`, where it takes one
    /// (timber-takes-the-named-drive-else-its-repositorys-else-the-default).
    pub fn drive(&self) -> Option<&str> {
        match self {
            Command::Publish(args) => args.drive.as_deref(),
            Command::Promote(args) => args.drive.as_deref(),
            Command::Follow(args) => args.drive.as_deref(),
            Command::Apply(args) => args.drive.as_deref(),
            Command::Rebuild(args) => args.drive.as_deref(),
            Command::Status(args) => args.drive.as_deref(),
            Command::Qualify(args) => args.drive.as_deref(),
            Command::Policy(args) => args.drive.as_deref(),
            Command::Init(args) => args.drive(),
            _ => None,
        }
    }

    /// What names the drive of [`Command::drive`]: `--drive`, or the file of
    /// `--params` where the command was given one.
    fn drive_named_by(&self) -> &'static str {
        let params = match self {
            Command::Publish(args) => &args.params,
            Command::Apply(args) => &args.params,
            _ => &None,
        };
        if params.is_some() {
            "the file of --params"
        } else {
            "--drive"
        }
    }

    /// The binding the command is made in the repository at `at`, from
    /// the host's bindings file, its drive store the store of the drive it
    /// takes ([`bindings::command_drive`]): none for serve, which
    /// binds each request's checkout itself, and none for check, which
    /// asks nothing a host binds.
    pub fn binding(&self, at: &Path) -> SeamResult<Binding> {
        use bindings::For;
        let drive = self.drive();
        let command = match self {
            // An export is checked under what the command is given
            // alone, so it binds nothing and reads no bindings file
            // (a-bundle-is-verified-under-a-given-root-with-no-service).
            Command::Verify(args) if args.export.is_some() => {
                return Err(SeamError::absent(
                    &Source::new(Seam::Host, "bindings"),
                    "binding, since verify of an export binds nothing it is not given",
                ))
            }
            // So is a proof, which is checked on a host with nothing of
            // timber's.
            Command::Verify(args) if args.proof.is_some() => {
                return Err(SeamError::absent(
                    &Source::new(Seam::Host, "bindings"),
                    "binding, since verify of a proof binds nothing it is not given",
                ))
            }
            Command::Publish(_) => For::Publish,
            Command::Verify(_) => For::Verify,
            Command::Sync(_) => For::Sync,
            Command::Push(args) if args.folder().is_some() => For::Folder,
            Command::Push(args) if args.left => For::Left,
            Command::Push(_) => For::Push,
            Command::Rebuild(_) => For::Rebuild,
            Command::Promote(_) => For::Promote,
            Command::Follow(_) => For::Follow,
            Command::Apply(_) => For::Apply,
            Command::Status(_) => For::Status,
            Command::Qualify(_) => For::Qualify,
            Command::Policy(_) => For::Policy,
            Command::Prune(_) => For::Prune,
            Command::Serve(_) => {
                return Err(SeamError::absent(
                    &Source::new(Seam::Host, "bindings"),
                    "binding, since serve binds each request's checkout itself",
                ))
            }
            Command::Init(args) if !args.makes_domain() => For::Init,
            // Init given a key makes the trust domain: it reads no
            // repository and takes no drive, and binds the domain's
            // ledger, ledger_local, itself.
            Command::Init(_) => {
                return Err(SeamError::absent(
                    &Source::new(Seam::Host, "bindings"),
                    "binding, since init binds the trust domain's ledger itself and no repository",
                ))
            }
            // The check reads the checkout's policy alone, on a host that
            // binds nothing as on any other
            // (a-plugins-check-is-a-program-that-its-project-pins-and-runs).
            Command::Check(_) => {
                return Err(SeamError::absent(
                    &Source::new(Seam::Host, "bindings"),
                    "binding, since check reads the checkout's policy alone",
                ))
            }
            // Keys takes no drive, as init: it binds the trust domain's
            // ledger, ledger_local, itself, and a revocation reads the
            // repository's policy with no binding.
            Command::Keys(_) => {
                return Err(SeamError::absent(
                    &Source::new(Seam::Host, "bindings"),
                    "binding, since keys binds the trust domain's ledger itself and no repository",
                ))
            }
            // Ledger reads no repository and takes no drive: it opens the
            // trust domain's ledger itself.
            Command::Ledger(_) => return Err(SeamError::absent(
                &Source::new(Seam::Host, "bindings"),
                "binding, since ledger reads the trust domain's ledger itself and no repository",
            )),
        };
        bindings::load(at, command, drive, self.drive_named_by())
    }
}

/// What a host binds (the-host-binds-its-seams-in-one-file): the seams;
/// the store as the host's bindings name it, which the host's record
/// keeps of each version; the identity of the party running timber,
/// which signs what it observed
/// (timber-signs-only-what-its-own-party-observed), `None` on a host
/// that binds no key and only verifies; and the signers the host trusts for reading, its own signer for a sync and
/// those `[trust]` names, through whom a consumer reads every claim its
/// policy file names no signer for.
pub struct Binding {
    pub seams: Seams,
    /// The drive whose store the drive store is: the one the command names,
    /// or, for a page, the one its repository's entry names
    /// (timber-takes-the-named-drive-else-its-repositorys-else-the-default).
    pub drive: weir_resident::store::DriveId,
    /// timber's state folder, whose serving process status asks whether it
    /// has the core's address; none in a test over fakes.
    pub state: Option<std::path::PathBuf>,
    pub store: Source,
    pub signer: Option<SignerId>,
    pub trust: Vec<NamedSigner>,
    /// The upstream of each ecosystem the host's `[cache.<ecosystem>]`
    /// binds, carried to sync, the serving process's miss among it, and
    /// empty for every other command; a fetch through one is signed by
    /// `signer` alone, none where the file names no `[signing]`
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    pub upstreams: std::collections::BTreeMap<timber_seams::Ecosystem, timber_seams::Upstream>,
    /// The remote that the landing reads, whose history each clone of the
    /// repository shares; none where it reads the checkout's own branches
    /// alone, so what landed at a remote of theirs is not known here.
    pub landing_remote: Option<String>,
    /// The profile that the bindings file's `[landing]` names; none where the
    /// file has no such table, and the landing is the one given.
    pub landing_profile: Option<String>,
    /// How a history reaches the shared history its remotes hold: with
    /// the git command, as [`bindings::bind`] binds it
    /// (timber-keeps-no-credential).
    pub shared: Arc<dyn SharedHistory>,
    /// How a history merges two of its revisions: with the git command,
    /// as [`bindings::bind`] binds it
    /// (each-version-carries-the-path-of-what-caused-it).
    pub merges: Arc<dyn TreeMerge>,
}

impl Binding {
    /// The history of the repository at `at`, its remotes reached and its
    /// revisions merged as this binding does, the remote that its landing
    /// reads the one that its branches share.
    pub fn history(&self, at: &Path) -> SeamResult<History> {
        let history = History::reaching(at, self.shared.clone(), self.merges.clone())?;
        Ok(history.landing_at(self.landing_remote.clone()))
    }

    /// The words of each store's head the binding's act left out of the
    /// trust domain's ledger, and of what a check could not see, in order
    /// (each-store-writes-its-signed-head-into-the-ledger).
    pub fn head_warnings(&self) -> Vec<String> {
        self.seams.heads.warnings()
    }
}

/// The history of the repository at `at`, its remotes reached as
/// `binding` reaches them, or with the git command where it bound
/// nothing.
pub(crate) fn history_of(binding: &SeamResult<Binding>, at: &Path) -> SeamResult<History> {
    match binding {
        Ok(binding) => binding.history(at),
        Err(_) => History::open(at),
    }
}

/// Runs the command that the process's arguments name, for the program that
/// `build` names, over the host's bindings file
/// (the-host-binds-its-seams-in-one-file), and ends the process with its
/// exit code: publish, verify, sync, push, rebuild, promote, apply, status,
/// qualify, policy and prune are bound by it, only publish and push making
/// the layout it names, `push --left` needing no `[landing]`, status,
/// qualify and policy bound on a host with none to what they ask (a-read-of-what-timber-holds-reaches-no-signer-and-no-target,
/// a-host-pushes-only-the-cache-entries-of-its-own-tasks), prune to the
/// landing, the policy and the store's cache alone
/// (prune-removes-each-cache-entry-once-its-keeping-time-has-passed), and
/// apply with every target profile built beside its store, each drive store
/// the store of the drive the command names; serve binds nothing itself,
/// and each request the checkout that named its repository; check binds
/// nothing, reading the checkout's policy alone; and verify of
/// a drive's export binds nothing, checking it under the trusted root it
/// is given alone.
///
/// Three things come before the command line is read, while this process
/// has one thread and has run no program: the helper that holds a
/// credential's file in memory for another timber, where this process is
/// one; the read of an apply's credentials, where it is that one; and, in
/// a job, each sign-in of the installation's place taken out of this
/// process's variables (timber-keeps-no-credential).
pub fn main(build: Build) -> ! {
    if let Some(code) = file_lease::maybe_run_helper().or_else(credentials::reader::maybe_read) {
        std::process::exit(code);
    }
    credentials::job::take_sign_ins();
    // clap keeps a version's words for the length of the process.
    let words: &'static str = Box::leak(version::name(build).line().into_boxed_str());
    let matches = Cli::command().version(words).get_matches();
    let mut cli = Cli::from_arg_matches(&matches).unwrap_or_else(|refused| refused.exit());
    let at = std::env::current_dir().expect("a working directory");
    // The binding is made and the policy read before the first question, so
    // the terminal is hushed before either. The process ends with no drop, so
    // this one is dropped by hand.
    let unseen = match &cli.command {
        Command::Init(args) if args.asks_hidden() => Some(Unseen::begin()),
        _ => None,
    };
    if let Some(Err(e)) = &unseen {
        let _ = writeln!(
            std::io::stderr(),
            "the terminal still shows what is typed, so paste nothing before a question: {e}"
        );
    }
    let binding = cli.bound(&at);
    let mut out = std::io::stdout().lock();
    let code = run(&cli, &binding, &at, &mut out);
    let _ = out.flush();
    if let Ok(binding) = &binding {
        let passed_over = binding.seams.landing.passed_over();
        let _ = tell_passed_over(&passed_over, &mut std::io::stderr().lock());
    }
    drop(unseen);
    std::process::exit(code);
}

/// `cli` asked in the repository at `at`, over the binding the host's
/// file made or why it made none, its answer written to `out`; answers
/// the exit code.
pub fn run(cli: &Cli, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    match &cli.command {
        Command::Publish(args) => commands::publish::run(args, binding, at, out),
        Command::Verify(args) => commands::verify::run(args, binding, at, out),
        Command::Status(args) => commands::status::run(args, binding, at, out),
        Command::Qualify(args) => commands::qualify::run(args, binding, at, out),
        Command::Sync(args) => commands::sync::run(args, binding, at, out),
        Command::Push(args) => commands::push::run(args, binding, at, out),
        Command::Rebuild(args) => commands::rebuild::run(args, binding, at, out),
        Command::Promote(args) => commands::promote::run(args, binding, at, out),
        Command::Follow(args) => commands::follow::run(args, binding, at, out),
        Command::Apply(args) => commands::apply::run(args, binding, at, out),
        Command::Check(args) => commands::check::run(args, at, out),
        Command::Policy(args) => commands::policy::run(args, binding, at, out),
        Command::Prune(args) => commands::prune::run(args, binding, at, out),
        Command::Serve(args) => commands::serve::run(args, out),
        Command::Init(args) => commands::init::run(args, binding, at, out),
        Command::Keys(args) => commands::keys::run(args, at, out),
        Command::Ledger(args) => commands::ledger::run(args, out),
    }
}

/// Each signed record that the landing could not read, a line for each, beside
/// the answer and never in it, so an answer in JSON stays one document. The
/// record's name and what it holds are from outside, so the line is
/// [`printable`].
fn tell_passed_over(records: &[SeamError], err: &mut dyn Write) -> std::io::Result<()> {
    for record in records {
        writeln!(
            err,
            "a signed record could not be read, and counts for nothing: {}",
            printable(&record.to_string())
        )?;
    }
    Ok(())
}

/// What publish and promote answer where the host binds no signer,
/// before anything is read: each signs what it makes, and no identity is
/// at hand.
pub(crate) fn unsigned() -> SeamError {
    SeamError::absent(
        &Source::new(Seam::Host, "bindings"),
        "binding of the signer, [signing] in the bindings file",
    )
}

#[cfg(test)]
mod passed_over {
    use super::*;

    #[test]
    fn each_record_passed_over_is_told_on_its_own_line() {
        let source = Source::new(Seam::Landing, "sluice");
        let record = |path: &str| SeamError::unreadable(&source, path, Some("no envelope".into()));
        let mut err = Vec::new();
        tell_passed_over(&[record("box:a.json"), record("box:b.json")], &mut err).unwrap();
        let said = String::from_utf8(err).unwrap();
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), 2, "{said}");
        assert!(lines[0].contains("box:a.json") && lines[0].contains("no envelope"));
        assert!(lines[1].contains("box:b.json"), "{said}");
    }

    /// A record's name and words from outside end no line and begin none.
    #[test]
    fn a_record_whose_name_breaks_a_line_is_told_on_one() {
        let source = Source::new(Seam::Landing, "sluice");
        let record = SeamError::unreadable(&source, "a\n::error::b", Some("c\r::d\n".into()));
        let mut err = Vec::new();
        tell_passed_over(&[record], &mut err).unwrap();
        let said = String::from_utf8(err).unwrap();
        assert_eq!(said.matches(['\n', '\r']).count(), 1, "{said:?}");
        let begins = |line: &str| line.trim_start().starts_with("::");
        assert!(!said.lines().any(begins), "{said:?}");
    }
}
