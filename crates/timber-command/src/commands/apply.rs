//! `timber apply <installation>`: one installation converged on its
//! channel's head, the claims the channel's policy requires of the head's
//! index judged before its target is handed the version, and the report
//! of what the host observed it run after signed as the host and attached
//! beside the index (timber-signs-only-what-its-own-party-observed,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-reconciler-verifies-before-every-apply). It is bound as status is,
//! with the host's signer to sign that report, the store opened and never
//! made and every target profile built beside it, the repository's
//! installations picking among them
//! (the-host-binds-its-seams-in-one-file); timber keeps no credential
//! that reaches a target (timber-keeps-no-credential).
//!
//! An apply moves no channel: a channel an `after` makes moves only at
//! `timber follow`, the policy's move
//! (an-after-channel-moves-only-to-what-every-environment-last-reported,
//! the-core-starts-nothing-after-an-offer-or-a-landing). It tells each
//! integration that names the installation's deploys that the deploy started
//! and how it ended, and prints one line on standard error for each state
//! that a tool never took and for each tool told nothing. Its answer and its
//! exit are those of an apply that no tool is told of
//! (a-forges-entry-of-a-deploy-decides-nothing): the exit is the worst of the
//! apply's and the report's (absent-refused-and-unreadable-are-three-answers).
//!
//! An installation that the policy binds to a build in AWS is refused before
//! any of it ([`in_aws`]).
//!
//! At a terminal a person sees what the apply changes before it puts the
//! version live, and is asked ([`question`]). `--yes` skips the question
//! alone. With `--json`, in a job or with no terminal it asks and shows
//! nothing. The target's own program asks only where a person is there and
//! the run carries no yes ([`may_ask`]).
//!
//! Where the landing's remote does not answer, the policy is known only as
//! last read. A person at the terminal is told so and may type their yes to
//! it, and the answer warns of the same, a refusal and an absence too, since a
//! newer landing may hold what this one lacks; every other apply is unreadable,
//! `--yes` among them.
//!
//! An installation that follows a channel pattern, applied by the default
//! branch, is applied once for each open bolt that has a version, each answered
//! on its own and put out from a checkout of its version's revision
//! ([`worktree`](crate::profiles::worktree)), and an apply that finds none says so and is
//! no success ([`previews`]; each-bolt-moves-an-alpha-channel-of-its-own).
//!
//! Each apply runs under a start that counts by timber's rule of when, and the
//! core records the begin and the end of its run ([`timber_core::runs`],
//! each-run-of-an-apply-records-its-begin-and-its-end-under-its-start). A host
//! writes the start that the rule makes, and `--again` first a person's ask for
//! one more. `--start` names a start that something else wrote, as the cloud's
//! dispatch of a CI job does. A job that names none applies nothing, since the
//! cloud starts each apply of a job. An apply that applies nothing says why, and
//! its exit says whether the channel's version is there: 0 where it is, or where
//! another run or start is at work on it, or the channel names none; 1 where a
//! person has to ask for it; 3 while the next try waits; 4 where the policy does
//! not declare the installation or a job has no start. A run on a host ends itself one hour after its begin
//! ([`hour`]).
//!
//! A job's copy of the store goes with the job, so a job hands its run's end over
//! until 50 minutes after the run's begin, and says once a minute on standard error
//! what it waits for. GitHub ends the job 60 minutes after its own start, so timber
//! stops before that and can say why. Where the end is not recorded then, the job says what was
//! deployed and exits 5, whatever the apply's answer is
//! (a-ci-jobs-command-answers-after-its-writes-reach-the-cloud).
//!
//! `--params` gives the drive, the component, the installation and the start
//! from a file, as a kind's launch carries them ([`params`]). It is no yes to
//! timber's own question, and the target's program asks nothing under it.

use std::cell::{Cell, RefCell};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::Args;
use serde_json::{json, Value};
use timber_core::release::AsOf;
use timber_core::runs::{self, Goes, RanUnder, Reached, Went};
use timber_core::{
    answer_json, previews, Answered, Applied, ApplyAsk, ApplyShown, History, PreviewOf, Previews,
    Yes,
};
use timber_seams::{
    printable, ActId, Asker, Branch, ComponentName, InstallationName, Revision, Seam, SeamError,
    SeamResult, Seams, Source, Why,
};

use crate::commands::{in_aws, now, params};
use crate::profiles::run::hour;
use crate::profiles::worktree::{RunsHere, Worktree};
use crate::{render, unsigned, Binding};

mod question;

use question::Typed;

#[derive(Clone, Debug, Args)]
pub struct ApplyArgs {
    /// The installation to converge, as the policy file declares it; needed
    /// unless the file of `--params` names it.
    #[arg(required_unless_present = "params")]
    pub installation: Option<String>,
    /// The component the installation is of; needed only where more than
    /// one is declared.
    #[arg(long)]
    pub component: Option<String>,
    /// The branch whose installation to apply: every one is the default
    /// branch's, but a bolt's own preview. By the default branch, an
    /// installation that follows a pattern is applied for each open bolt.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else the one that keeps
    /// this repository, else this computer's default drive.
    #[arg(long)]
    pub drive: Option<String>,
    /// Read the arguments from this file, one JSON object with the keys
    /// `drive`, `component`, `installation` and `start`, each a string, the
    /// start as `--start` takes it. No other argument but `--yes` and
    /// `--json` stands beside it.
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = ["installation", "component", "branch", "drive", "start", "again"]
    )]
    pub params: Option<PathBuf>,
    /// Apply under the start of this id, which timber's store holds, and
    /// write none: the start that the cloud's dispatch gives a CI job. With no
    /// start, a host writes the one that is due, and a CI job applies nothing.
    #[arg(long, value_name = "ID")]
    pub start: Option<ActId>,
    /// Ask for the installation's newest deploy once more, also where it
    /// converged and the target lost it since, and apply at once the version that
    /// its channel names now. A person asks this at a computer,
    /// so a CI job is refused.
    #[arg(long, conflicts_with = "start")]
    pub again: bool,
    /// Put the version live without the question that a terminal is asked,
    /// after the same lines. A script that runs at a terminal gives it.
    #[arg(long)]
    pub yes: bool,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

impl ApplyArgs {
    /// What the file of `--params` gives, taken in place of the arguments; a
    /// relative path is of `at`.
    pub(crate) fn take_params(&mut self, at: &Path) -> SeamResult<()> {
        if let Some(file) = &self.params {
            let keys = ["drive", "component", "installation", "start"];
            let [drive, component, installation, start] =
                params::read(&at.join(file), "timber apply", keys)?;
            self.drive = Some(drive);
            self.component = Some(component);
            self.installation = Some(installation);
            self.start = Some(ActId::parse(&start).map_err(|why| {
                SeamError::unreadable(
                    &Source::new(Seam::Host, "parameters"),
                    file.display().to_string(),
                    Some(format!("start: {why}")),
                )
            })?);
        }
        Ok(())
    }

    /// The installation that the command line or its file names.
    fn installation(&self) -> InstallationName {
        let named = self.installation.as_deref();
        InstallationName::new(named.expect("the parser asks for one or for a file, which is taken"))
    }
}

pub fn run(args: &ApplyArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    let mut typed = question::typed;
    let person = question::person_there().then_some(&mut typed as &mut Typed<'_>);
    run_before(args, binding, at, out, person)
}

/// Whether the target's own program may ask too, `there` being whether a person
/// is ([`question::person_there`]): a run that carries its yes, by `--yes` or as a
/// start that a launch's file gives, asks nobody.
fn may_ask(args: &ApplyArgs, there: bool) -> bool {
    there && !args.yes && args.params.is_none()
}

/// Whether timber runs in a CI job, where the cloud starts each apply.
#[cfg(not(test))]
fn in_job() -> bool {
    crate::profiles::setup::kept::in_a_job(&|name| std::env::var_os(name))
}

/// Whether a unit test runs in a CI job: only inside [`tests::in_a_job`], so
/// none answers by where it was started.
#[cfg(test)]
fn in_job() -> bool {
    tests::JOB.get()
}

/// What a wait goes by: a clock, a sleep, and where a person reads meanwhile.
#[derive(Clone, Copy)]
struct Ticks {
    clock: hour::Clock,
    sleep: fn(Duration),
    say: fn(&str),
}

/// This computer's own, which says on standard error.
#[cfg(not(test))]
fn ticks() -> Ticks {
    Ticks {
        clock: hour::since_boot,
        sleep: std::thread::sleep,
        say: |words| eprintln!("timber: {}", printable(words)),
    }
}

/// A unit test's, whose clock its sleeps alone move.
#[cfg(test)]
fn ticks() -> Ticks {
    tests::TICKS
}

/// How often a job says what it waits for.
const SAID_EVERY: Duration = Duration::from_secs(60);

/// How long after its run's begin a job stops waiting for the cloud to take the
/// run's end. GitHub ends a job 60 minutes after the job's own start, which is
/// before the begin, and timber says before that why the job fails.
const WAITS_UNTIL: Duration = Duration::from_secs(50 * 60);

/// How long a job tries to write its run's end however late the deploy ended, as
/// long as any computer waits for the cloud.
const TRIES_FOR: Duration = Duration::from_secs(30);

/// `time` as a person reads it.
fn lasted(time: Duration) -> String {
    match time.as_secs() {
        1 => "1 second".into(),
        seconds @ ..120 => format!("{seconds} seconds"),
        seconds => format!("{} minutes", seconds / 60),
    }
}

/// The pause before another look or try, after `before` of them: a second at
/// first, each twice as long as the one before, and 32 seconds at most.
fn pause(before: u32) -> Duration {
    Duration::from_secs(1 << before.min(5))
}

/// What a person is told once where the end of their run could not be written,
/// for `not`, and timber tries again: what the run `reached`, and what Ctrl-C
/// leaves.
fn not_recorded_yet(reached: &Reached, not: &SeamError) -> String {
    let done = match reached {
        Reached::Live(live) => format!("{live} is live"),
        _ => "the deploy is over".into(),
    };
    format!(
        "{done}, and only the record of its end is open. timber tries to write it until one hour \
         after the run's begin. Ctrl-C leaves the record open and changes nothing else: timber \
         then starts no deploy of the installation until that hour is over. {not}"
    )
}

/// What a job's run did, as its log says it where the run's end is not recorded.
fn deployed(reached: &Reached) -> String {
    match reached {
        Reached::Live(version) => {
            format!("{version} was deployed, and the installation may show it already.")
        }
        Reached::Taken(version) => format!(
            "{version} was deployed, and timber could not confirm that the installation runs it. \
             The installation may show it already."
        ),
        Reached::Handed(version) => format!(
            "The deploy of {version} began, and timber could not confirm how it ended. The \
             installation may show it already."
        ),
        Reached::Nothing => "Nothing was deployed.".into(),
    }
}

/// What a job says while it hands over its run's end: what the run `reached`, and
/// in the words `said` what it waits for.
fn hands_over(reached: &Reached, said: &str) -> String {
    format!(
        "{} timber's page does not know yet how the deploy ended. timber tries to hand over the \
         end of the run until 50 minutes after the run's begin, and for 30 seconds at least, and \
         this job fails if it can't. It waits for this: {said}",
        deployed(reached)
    )
}

/// What a job fails with where its run's end is not recorded: a job's copy of the
/// store goes with the job.
/// The command `again` asks for the deploy once more.
fn not_handed_over(reached: &Reached, tried: Duration, said: &str, again: &str) -> String {
    format!(
        "{} timber's page does not know how the deploy ended: the end of the run is not recorded, \
         and this job's copy of it goes with the job. timber tried for {} to hand it over: {}. \
         Look at what the installation shows. Then, once an hour passed since the run's begin, \
         run `{again}` at a computer: it asks for the deploy once more and records how it ends",
        deployed(reached),
        lasted(tried),
        said.trim_end_matches('.')
    )
}

/// [`not_handed_over`] of `went`, where this is a job and its run's end is not
/// recorded: none otherwise.
fn lost(went: &Went) -> Option<String> {
    let not = went.unrecorded.as_ref().map(ToString::to_string);
    let said = not.or_else(|| went.waiting.clone()).filter(|_| in_job())?;
    Some(not_handed_over(
        &went.reached,
        went.tried,
        &said,
        &went.again,
    ))
}

/// The computer that a run is made on, whose checkout is `at`.
struct Here<'a> {
    at: &'a Path,
    seams: &'a Seams,
    /// The revision of a bolt's version, which stands in a folder of its own
    /// whatever the target's adapter asks for; none for any other apply.
    bolts: Option<&'a Revision>,
    /// That folder, once a run made it, and the targets' runs there. They end
    /// before the folder goes.
    stands: RefCell<Option<(RunsHere<'a>, Worktree)>>,
    ticks: Ticks,
    /// When a job last said what it waits for, by the clock of `ticks`.
    said: Cell<Option<Duration>>,
    /// When a job first tried again to write its run's end, from the run's begin.
    tries: Cell<Option<Duration>>,
}

impl<'a> Here<'a> {
    fn of(at: &'a Path, seams: &'a Seams, bolts: Option<&'a Revision>) -> Here<'a> {
        Here {
            at,
            seams,
            bolts,
            stands: RefCell::new(None),
            ticks: ticks(),
            said: Cell::new(None),
            tries: Cell::new(None),
        }
    }

    /// Waits in a job for the record of its run's end, after `before` waits, and
    /// says `words` where a minute passed since the last: false once `until`, from
    /// the run's begin, or the run's hour is over.
    fn waits_until(&self, until: Duration, before: u32, words: impl FnOnce() -> String) -> bool {
        let left = until.min(hour::HOUR).saturating_sub(hour::passed());
        if left.is_zero() {
            return false;
        }
        let now = (self.ticks.clock)();
        let since = self.said.get().map(|said| now.saturating_sub(said));
        let next = match since.filter(|since| *since < SAID_EVERY) {
            Some(since) => SAID_EVERY - since,
            None => {
                (self.ticks.say)(&words());
                self.said.set(Some(now));
                SAID_EVERY
            }
        };
        (self.ticks.sleep)(pause(before).min(next).min(left));
        true
    }
}

impl runs::Host for Here<'_> {
    fn id(&self) -> SeamResult<ActId> {
        ActId::parse(&uuid::Uuid::now_v7().to_string()).map_err(|why| {
            SeamError::unreadable(&Source::new(Seam::Host, "clock"), "a new id", Some(why))
        })
    }

    fn now(&self) -> u64 {
        now()
    }

    fn waits(&self, waited: u32) -> bool {
        /// How long timber waits for the cloud, and between two looks. A
        /// healthy one takes an event in under a second.
        const LOOKS: u32 = 120;
        const LOOK: Duration = Duration::from_millis(250);
        (self.ticks.sleep)(LOOK);
        waited < LOOKS
    }

    fn tries_again(&self, tried: u32, reached: &Reached, not: &SeamError) -> bool {
        if in_job() {
            let first = self.tries.get().unwrap_or_else(hour::passed);
            self.tries.set(Some(first));
            let until = WAITS_UNTIL.max(first + TRIES_FOR);
            return self.waits_until(until, tried - 1, || hands_over(reached, &not.to_string()));
        }
        if hour::is_over() {
            return false;
        }
        if tried == 1 {
            (self.ticks.say)(&not_recorded_yet(reached, not));
        }
        (self.ticks.sleep)(pause(tried - 1));
        true
    }

    fn loses_its_copy(&self) -> bool {
        in_job()
    }

    fn waits_for_its_end(&self, waited: u32, reached: &Reached, said: &str) -> bool {
        self.waits_until(WAITS_UNTIL, waited, || hands_over(reached, said))
    }

    fn begins(&self) {
        hour::begins(self.ticks.clock);
    }

    fn stands(&self) -> SeamResult<()> {
        let mut stands = self.stands.borrow_mut();
        if let (Some(revision), None) = (self.bolts, &*stands) {
            // A bolt wrote the tree, whose attributes pick the filters that git
            // runs.
            let own = Worktree::of_a_bolt(self.at, revision)?;
            *stands = Some((own.runs_of(self.seams), own));
        }
        Ok(())
    }

    fn is_over(&self) -> bool {
        hour::is_over()
    }

    fn since_begin(&self) -> Duration {
        hour::passed()
    }

    fn version(&self) -> Option<String> {
        crate::version::ours().version
    }
}

/// [`run`] before the `person` at the terminal, where one is there, who
/// types there. An answer in JSON is for a program, so it shows and asks
/// nothing.
fn run_before(
    args: &ApplyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
    person: Option<&mut Typed<'_>>,
) -> i32 {
    if let Ok(Binding { seams, .. }) = binding {
        let asks = may_ask(args, person.is_some());
        seams.adapters.asks(asks);
        seams.targets.values().for_each(|target| target.asks(asks));
    }
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    let mut person = person.filter(|_| !args.json);
    let mut as_of = None;
    let by_its_file;
    let (args, unnamed) = match of_the_default_branch(args, binding) {
        Ok(None) => (args, None),
        Ok(Some(own)) => {
            by_its_file = own;
            (&by_its_file, None)
        }
        Err(not) => (args, Some(not)),
    };
    let went = if let Some(not) = unnamed {
        stopped(Err(not))
    } else if let Some(went) = held_off(args) {
        went
    } else {
        let told = (&mut as_of, person.as_deref_mut());
        let mut went =
            of_its_start(args, binding, at, out, told).unwrap_or_else(|not| stopped(Err(not)));
        // An installation that follows a pattern follows no one channel, so its
        // apply is of each open bolt's preview.
        match previews_of(args, binding, at, &went) {
            Some(Ok(previews)) => return each(args, binding, at, out, (person, &previews)),
            Some(Err(not)) => went = stopped(Err(not)),
            None => {}
        }
        went
    };
    let said = as_of.map(|as_of| as_of.lines(render::utc).to_vec());
    let warnings = [
        said.unwrap_or_default(),
        render::warnings_of(binding),
        went.warnings.clone(),
    ]
    .concat();
    let _ = if args.json {
        json(out, &went, args.start.as_ref(), drive, &warnings)
    } else {
        text(out, &went)
            .and_then(|()| render::warning_lines(out, &warnings))
            .and_then(|()| start_line(out, went.under.as_ref(), args.start.as_ref()))
            .and_then(|()| render::drive_line(out, drive))
    };
    says_lost(&went, binding);
    code(&went)
}

/// `args` by the repository's own default branch where a file of `--params` gives
/// them, since the file names no branch; none where they stand as they are. Another
/// answer is why nobody can say which branch that is.
fn of_the_default_branch(
    args: &ApplyArgs,
    binding: &SeamResult<Binding>,
) -> SeamResult<Option<ApplyArgs>> {
    let (Some(_), Ok(binding)) = (&args.params, binding) else {
        return Ok(None);
    };
    let branch = binding.seams.landing.default_branch()?;
    Ok(Some(ApplyArgs {
        branch: branch.to_string(),
        ..args.clone()
    }))
}

/// The apply that `args` name, or, where they give the start of one bolt's preview
/// and no branch, that one: a kind's launch carries no branch.
fn of_its_start(
    args: &ApplyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
    told: (&mut Option<AsOf>, Option<&mut Typed<'_>>),
) -> SeamResult<Went> {
    let preview = match (&args.start, binding) {
        (Some(start), Ok(binding)) if binding.signer.is_some() => runs::preview_started(
            &binding.seams,
            &binding.history(at)?,
            &asked(args, binding)?,
            start,
            &Here::of(at, &binding.seams, None),
        )?,
        _ => None,
    };
    match preview {
        Some(preview) => {
            let own = by_its_branch(args, &preview);
            went(&own, binding, at, out, told, preview.revision.as_ref())
        }
        None => went(args, binding, at, out, told, None),
    }
}

/// `args` for `preview` alone, by its own branch.
fn by_its_branch(args: &ApplyArgs, preview: &PreviewOf) -> ApplyArgs {
    ApplyArgs {
        branch: preview.branch.to_string(),
        ..args.clone()
    }
}

/// The previews that the apply of `args` is of, asked only where the apply
/// found no version for the installation, as one that follows a pattern does
/// not; none where its own answer stands ([`previews`]), as that of a start or
/// of a person's ask does.
fn previews_of(
    args: &ApplyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    went: &Went,
) -> Option<SeamResult<Previews>> {
    let (Err(SeamError::Absent(_)), None, Ok(binding)) = (&went.answer, &went.under, binding)
    else {
        return None;
    };
    if args.start.is_some() || args.again {
        return None;
    }
    previews(
        &binding.seams,
        &binding.history(at).ok()?,
        &Branch::new(&args.branch),
        args.component.as_ref().map(ComponentName::new).as_ref(),
        &args.installation(),
    )
}

/// The apply of each of `previews`, by its own branch, under a start of its own and
/// in a checkout at its version's revision, each answered on its own: one that is
/// refused, that fails or that the person declines stops no other, and a branch
/// whose name gives no channel is answered as refused after them. The exit is the
/// worst of them.
fn each(
    args: &ApplyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
    (mut person, previews): (Option<&mut Typed<'_>>, &Previews),
) -> i32 {
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    let mut codes = Vec::new();
    let mut channels = Vec::new();
    let mut warnings = render::warnings_of(binding);
    for preview in &previews.of {
        let (branch, channel) = (&preview.branch, &preview.channel);
        let one = by_its_branch(args, preview);
        let mut as_of = None;
        let told = (&mut as_of, person.as_deref_mut());
        // The one binding goes on, since a job's command holds its drive's store
        // for its own length and a second would wait for it.
        let went = went(&one, binding, at, out, told, preview.revision.as_ref())
            .unwrap_or_else(|not| stopped(Err(not)));
        codes.push(code(&went));
        for warning in &went.warnings {
            if !warnings.contains(warning) {
                warnings.push(warning.clone());
            }
        }
        if args.json {
            let mut value = value_of(&went, None);
            value["branch"] = branch.as_str().into();
            value["channel"] = channel.name.as_str().into();
            channels.push(value);
            continue;
        }
        let as_of = as_of.map(|as_of| as_of.lines(render::utc).to_vec());
        let _ = match &went.answer {
            Ok(_) => Ok(()),
            Err(_) => writeln!(out, "{} on {}:", args.installation(), channel.name),
        }
        .and_then(|()| text(out, &went))
        .and_then(|()| render::warning_lines(out, &as_of.unwrap_or_default()))
        .and_then(|()| start_line(out, went.under.as_ref(), None));
    }
    for (branch, not) in &previews.unnamed {
        let went = stopped(Err(not.clone()));
        codes.push(code(&went));
        if args.json {
            let mut value = value_of(&went, None);
            value["branch"] = branch.as_str().into();
            channels.push(value);
            continue;
        }
        let _ =
            writeln!(out, "{} of {branch}:", args.installation()).and_then(|()| text(out, &went));
    }
    let _ = if args.json {
        let value = json!({ "pattern": previews.pattern.name, "channels": channels });
        document(out, answer_json(&Ok(value)), drive, &warnings)
    } else {
        render::warning_lines(out, &warnings).and_then(|()| render::drive_line(out, drive))
    };
    render::worst(codes)
}

/// Says on standard error that the job's run has no recorded end. It is the last
/// line there, which timber's action shows as why the job failed, so each record
/// that the landing passed over is told before it, and [`crate::main`] tells none
/// after it.
fn says_lost(went: &Went, binding: &SeamResult<Binding>) {
    if let Some(words) = lost(went) {
        for line in crate::passed_over(binding) {
            (ticks().say)(&line);
        }
        (ticks().say)(&words);
    }
}

/// The exit of `went`: the worst of the apply's and its report's, a report that
/// the drive's store holds being an answer whatever became of its copy, and one of its
/// own where a job's run has no recorded end, so that the job fails.
fn code(went: &Went) -> i32 {
    if lost(went).is_some() {
        return render::NO_END;
    }
    match &went.answer {
        Ok(None) => render::OK,
        Ok(Some(Answered::Applied(applied))) => render::exit(&applied.report),
        Ok(Some(Answered::Declined(_))) => render::REFUSED,
        Err(not) => render::code(not),
    }
}

/// An apply that ended before any start of it, with `answer`.
fn stopped(answer: SeamResult<Option<Answered>>) -> Went {
    Went {
        under: None,
        nothing: None,
        answer,
        unrecorded: None,
        waiting: None,
        reached: Reached::Nothing,
        tried: Duration::ZERO,
        again: String::new(),
        warnings: Vec::new(),
    }
}

/// What a CI job is answered with no start: absent, with what to update, and
/// for a person's ask a refusal. The cloud starts each apply of a job, and a person
/// asks at a computer.
fn held_off(args: &ApplyArgs) -> Option<Went> {
    if !in_job() || args.start.is_some() || args.params.is_some() {
        return None;
    }
    if args.again {
        return Some(stopped(Err(SeamError::refused(
            &Source::new(Seam::Host, "CI job"),
            Why::Said,
            Some(
                "a CI job asks for no deploy: a person runs `timber apply --again` at a computer"
                    .into(),
            ),
        ))));
    }
    Some(stopped(Err(SeamError::absent(
        &Source::new(Seam::Host, "CI job"),
        "start of this job's apply: the cloud starts each apply of a CI job and names the start, \
         which timber's action hands on as `--start`. Update the action to its newest version, and \
         write the workflow again with `timber init actions --force`",
    ))))
}

/// The apply that `args` ask for, made under its start, the person at the
/// terminal shown what it changes and asked, or shown alone where `--yes` gave
/// their yes; and in `as_of` as of when the policy of the answer is known,
/// where the landing's remote does not answer. The version of the revision `bolts`,
/// where one is given, goes out from a folder of its own ([`Here`]).
fn went(
    args: &ApplyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
    (as_of, person): (&mut Option<AsOf>, Option<&mut Typed<'_>>),
    bolts: Option<&Revision>,
) -> SeamResult<Went> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let given = match person {
        Some(_) if !args.yes => Yes::Typed,
        _ => Yes::Given,
    };
    let goes = match &args.start {
        Some(start) => Goes::Under(start),
        None if args.again => Goes::Again,
        None => Goes::ByTheRule,
    };
    let judged = in_aws_is_refused(args, binding, &history, (given, as_of));
    let ask = asked(args, binding);
    match (judged, &args.start, &ask) {
        // The run under a given start meets it again, and records it.
        (Err(SeamError::Unreadable(_)), Some(_), _) => {}
        (Err(not), Some(start), Ok(ask)) => {
            let here = Here::of(at, &binding.seams, bolts);
            let went = runs::refused_under(&binding.seams, &history, ask, start, not, &here);
            hour::ends();
            return Ok(went);
        }
        (judged, ..) => judged?,
    }
    let ask = ask?;
    let mut again = false;
    let mut question;
    let person = match person {
        None => None,
        Some(typed) => {
            question = |shown: &ApplyShown| {
                let yes = question::asked(out, shown, again, args.yes, typed);
                again = true;
                yes
            };
            Some((
                given,
                as_of,
                &mut question as &mut timber_core::Question<'_>,
            ))
        }
    };
    let here = Here::of(at, &binding.seams, bolts);
    let went = runs::run(&binding.seams, &history, &ask, goes, person, &here);
    hour::ends();
    Ok(went)
}

/// The installation that `args` name refused where a build in AWS applies it,
/// `yes` and what a person is told of the policy as [`in_aws::apply`] takes
/// them.
fn in_aws_is_refused(
    args: &ApplyArgs,
    binding: &Binding,
    history: &History,
    told: (Yes, &mut Option<AsOf>),
) -> SeamResult<()> {
    in_aws::apply(
        binding,
        history,
        &Branch::new(&args.branch),
        args.component.as_ref().map(ComponentName::new).as_ref(),
        &args.installation(),
        told,
    )
}

/// What `args` ask of the core, as the host that `binding` names.
fn asked(args: &ApplyArgs, binding: &Binding) -> SeamResult<ApplyAsk> {
    let signer = binding.signer.clone().ok_or_else(unsigned)?;
    Ok(ApplyAsk {
        branch: Branch::new(&args.branch),
        component: args.component.as_ref().map(ComponentName::new),
        installation: args.installation(),
        signer,
        at: now(),
    })
}

/// The line of the start, with its run where one's begin was written, the
/// version and the try, or of the start that was `given` alone where the store
/// was not read as far as it; none with neither.
fn start_line(
    out: &mut dyn Write,
    under: Option<&RanUnder>,
    given: Option<&ActId>,
) -> io::Result<()> {
    match (under, given) {
        (Some(under), _) => {
            let run = under.run.as_ref();
            let run = run.map_or_else(String::new, |run| format!(", run {run}"));
            let version = printable(&under.version);
            let (start, try_) = (&under.start, under.try_);
            writeln!(out, "start {start}{run}: {version}, try {try_}")
        }
        (None, Some(start)) => writeln!(out, "start {start}"),
        (None, None) => Ok(()),
    }
}

/// The answer as one JSON document: [`value_of`] it, with the drive and the
/// `warnings`.
fn json(
    out: &mut dyn Write,
    went: &Went,
    given: Option<&ActId>,
    drive: Option<&weir_resident::store::DriveId>,
    warnings: &[String],
) -> io::Result<()> {
    document(out, value_of(went, given), drive, warnings)
}

/// `value` as the command's one JSON document, with the drive and the `warnings`.
fn document(
    out: &mut dyn Write,
    mut value: Value,
    drive: Option<&weir_resident::store::DriveId>,
    warnings: &[String],
) -> io::Result<()> {
    render::in_drive(&mut value, drive);
    render::with_warnings(&mut value, warnings);
    render::document(out, &value)
}

/// One apply in the core's one form, with why nothing was started as `nothing`, the
/// start and the run as `start` and `run`, the start that was `given` where the
/// store was not read as far as it, and why the run's end is not recorded as
/// `unrecorded`, or why it waits for the cloud as `waiting`.
fn value_of(went: &Went, given: Option<&ActId>) -> Value {
    let mut value = match &went.answer {
        Ok(Some(Answered::Applied(applied))) => answer_json(&Ok(applied)),
        // A person is asked by no apply that answers in JSON.
        Ok(_) => json!({ "answer": "ok" }),
        Err(not) => answer_json::<Applied>(&Err(not.clone())),
    };
    if let Some(why) = &went.nothing {
        value["nothing"] = why.as_str().into();
    }
    if let Some(start) = went.under.as_ref().map(|under| &under.start).or(given) {
        value["start"] = start.as_str().into();
    }
    if let Some(run) = went.under.as_ref().and_then(|under| under.run.as_ref()) {
        value["run"] = run.as_str().into();
    }
    if let Some(not) = &went.unrecorded {
        value["unrecorded"] = not.to_string().into();
    }
    if let Some(said) = &went.waiting {
        value["waiting"] = said.as_str().into();
    }
    value
}

/// The answer as a person reads it: on a line that begins with `nothing:` why
/// nothing was started, the apply's own answer, and why the run's end is not
/// recorded, where it is not. A job says that last on standard error ([`says_lost`]).
fn text(out: &mut dyn Write, went: &Went) -> io::Result<()> {
    if let Some(why) = &went.nothing {
        writeln!(out, "nothing: {}", printable(why))?;
    }
    match &went.answer {
        Ok(None) => {}
        Ok(Some(Answered::Applied(applied))) => applied_text(out, applied)?,
        Ok(Some(Answered::Declined(shown))) => {
            let version = question::name(&shown.version);
            writeln!(out, "{version} was not put live, and nothing changed")?;
        }
        Err(not) => render::not(out, "", not)?,
    }
    if lost(went).is_some() {
        return Ok(());
    }
    if let Some(said) = &went.waiting {
        let waits = "the end of the run waits on this computer for the cloud";
        writeln!(out, "{waits}: {}", printable(said))?;
    }
    match &went.unrecorded {
        None => Ok(()),
        Some(not) => {
            writeln!(out, "the end of the run is not recorded:")?;
            render::not(out, "  ", not)
        }
    }
}

/// One part of the answer under its label: its value, or its own answer
/// on the lines beneath with the source's words unchanged
/// (absent-refused-and-unreadable-are-three-answers).
fn part<T>(
    out: &mut dyn Write,
    label: &str,
    answer: &SeamResult<T>,
    shown: impl Fn(&T) -> String,
) -> io::Result<()> {
    match answer {
        Ok(value) => writeln!(out, "  {label}: {}", shown(value)),
        Err(not) => {
            writeln!(out, "  {label}:")?;
            render::not(out, "    ", not)
        }
    }
}

/// The installation, its component and channel, the version and index
/// its chain's head names and whether it was applied, and beneath it the
/// change of who signs the channel that waits, where one does
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it); then the head's
/// move, its asker's kind, the signer it was told by and, for a person's
/// move, the member that signer is, by their principal's id, and the
/// ledger's entry the move counts for good at; then what the
/// installation ran before, on one line where the target knows that nothing is
/// live there yet, and what the target's report says it runs
/// after, each its digest or its unread answer, and beneath it the report's
/// note, where it holds one; and the report claim's
/// digest, or the answer given in its place, and beneath it why the
/// version's store took no copy of it, where it took none, with the command that
/// makes the copy where the store refused none, and, where the
/// report counts for nothing, the signer the policy lets claim no report of
/// the installation, or the policy's answer where it cannot say
/// (a-report-signer-that-names-installations-counts-only-for-them).
fn applied_text(out: &mut dyn Write, applied: &Applied) -> io::Result<()> {
    let done = if applied.applied {
        "applied"
    } else {
        "running it already, nothing applied"
    };
    writeln!(
        out,
        "{} of {} follows {}: {} ({}) {done}",
        applied.installation, applied.component, applied.channel, applied.version, applied.index
    )?;
    if let Some(waits) = &applied.waits {
        render::waits(out, "  ", &applied.channel, waits)?;
    }
    render::left_out(out, "  ", &applied.unknown_keys)?;
    let kind = match applied.asker {
        Asker::Person => "a person's move",
        Asker::Ci => "the policy's move",
    };
    match &applied.member {
        Some(member) => writeln!(out, "  {kind} by {}, the member {member}", applied.signer)?,
        None => writeln!(out, "  {kind} by {}", applied.signer)?,
    }
    if let Some(stands) = &applied.stands {
        writeln!(out, "    {stands}")?;
    }
    match &applied.current {
        Err(SeamError::Absent(_)) => writeln!(out, "  before: nothing is live yet")?,
        current => part(out, "before", current, ToString::to_string)?,
    }
    part(out, "runs", &applied.running, |running| {
        format!("{}, converged {}", running.digest, running.converged_at)
    })?;
    if let Ok(Some(note)) = applied.running.as_ref().map(|running| &running.note) {
        writeln!(out, "    {note}")?;
    }
    part(out, "report", &applied.report, ToString::to_string)?;
    if let Some(not) = &applied.unattached {
        let why = match not {
            SeamError::Refused(_) => "was refused, and the drive's store holds it:",
            _ => "is not made, and the drive's store holds it:",
        };
        writeln!(out, "    its copy beside the version {why}")?;
        render::not(out, "      ", not)?;
        if !matches!(not, SeamError::Refused(_)) {
            writeln!(
                out,
                "    the copy is made only when {version} is applied again, which timber does \
                 not start by itself: while {} names {version}, run `timber apply {} --component {}` \
                 at a computer",
                applied.channel,
                applied.installation,
                applied.component,
                version = applied.version
            )?;
        }
    }
    match &applied.uncounted {
        None => {}
        Some(Ok(signer)) => writeln!(
            out,
            "    not counted: the policy lets {signer} claim no report of {} of {}",
            applied.installation, applied.component
        )?,
        Some(Err(not)) => {
            writeln!(out, "    whether it counts:")?;
            render::not(out, "      ", not)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;
    use std::rc::Rc;

    use clap::Parser;
    use tempfile::TempDir;
    use timber_fakes::{
        FakeSigner, FakeTarget, Fakes, Fault, SignerOp, TargetOp, Times, NO_MARKER,
    };
    use timber_seams::keys::{LedgerKeys, Standing};
    use timber_seams::{
        AgentRules, ApplyRecord, Approvers, Artifact, ArtifactMeta, AskedOf, Audience, ChannelId,
        ChannelName, Claim, ClaimKind, DeclaredInstallation, Digest, DriveStore, Ecosystem,
        EcosystemName, IndexMeta, Manifest, Moved, NamedSigner, Promotion, Required, RequiredClaim,
        Revision, Running, Satisfied, Seam, Signer, SignerId, Source, Store, TargetProfile,
        TargetTable, Version, FILE,
    };

    use super::*;
    use crate::commands::MOMENT;
    use crate::profiles::run::stand_in::{at_terminal, StandIn};
    use crate::profiles::run::{under_env, Call, Ran};
    use crate::profiles::target::adapter::cloudflare_workers::checks;
    use crate::{profiles, Cli};

    thread_local! {
        /// Whether this thread's test runs timber in a CI job.
        pub(super) static JOB: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// The time by this thread's test clock.
        static NOW: Cell<Duration> = const { Cell::new(Duration::ZERO) };
        /// What timber said meanwhile, each with the clock's time.
        static SAID: RefCell<Vec<(Duration, String)>> = const { RefCell::new(Vec::new()) };
        /// What happens as the clock passes each moment.
        static AT: RefCell<Vec<(Duration, Happens)>> = const { RefCell::new(Vec::new()) };
        /// What happens at each read of the clock.
        static READ: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
    }

    type Happens = Box<dyn FnOnce()>;

    /// A clock that the sleeps of this thread's test alone move.
    pub(super) const TICKS: Ticks = Ticks {
        clock: || {
            READ.with_borrow(|read| read.as_ref().map(|happens| happens()));
            NOW.get()
        },
        sleep: |pause| {
            NOW.set(NOW.get() + pause);
            let due = AT.with_borrow_mut(|at| {
                at.extract_if(.., |(at, _)| *at <= NOW.get())
                    .collect::<Vec<_>>()
            });
            for (_, happens) in due {
                happens();
            }
        },
        say: |words| SAID.with_borrow_mut(|said| said.push((NOW.get(), words.to_string()))),
    };

    /// What `f` answers with timber in a CI job, on this thread alone.
    fn in_a_job<T>(f: impl FnOnce() -> T) -> T {
        JOB.set(true);
        let answer = f();
        JOB.set(false);
        answer
    }

    /// The repository's one component.
    const COMPONENT: &str = "swancloud-srv";

    /// The policy file declaring it, its one output packed as a file.
    const POLICY: &str = "[[component]]\nname = \"swancloud-srv\"\noutputs = \
                          [\"swancloud-srv\"]\npaths = [\"machines/**\"]\nprefix = \
                          \"swancloud-srv-v\"\nprojections = { swancloud-srv = \"file\" }\n";

    /// What [`POLICY`] declares, as the fake policy answers it.
    fn declared() -> timber_seams::Declarations {
        let component = timber_seams::ComponentName::new(COMPONENT);
        let output = timber_seams::OutputName::new(COMPONENT);
        timber_seams::Declarations {
            components: vec![timber_seams::Component {
                name: component.clone(),
                outputs: vec![output.clone()],
                paths: vec!["machines/**".into()],
                prefix: "swancloud-srv-v".into(),
            }],
            projections: BTreeMap::from([(
                component,
                BTreeMap::from([(output, timber_seams::Ecosystem::new("file"))]),
            )]),
            ..timber_seams::Declarations::one_component()
        }
    }

    /// The builder, whose provenance of each artifact every channel here
    /// requires.
    const BUILDER: &str = "builder";

    /// The host, which signed the promotions, among every channel's
    /// promoters here.
    const HOST: &str = "host";

    /// When the fake target's apply converges.
    const CONVERGED: &str = "2026-11-05T09:00:00Z";

    /// A repository at `repo` on `main` with [`POLICY`] committed by the
    /// fixed author at the moment the commands ask, made in the test's own
    /// process; its head.
    fn landed(repo: &Path) -> Revision {
        let git = git2::Repository::init_opts(
            repo,
            git2::RepositoryInitOptions::new().initial_head("main"),
        )
        .unwrap();
        fs::create_dir_all(repo.join(".config")).unwrap();
        fs::write(repo.join(".config/timber.toml"), POLICY).unwrap();
        let mut index = git.index().unwrap();
        index.add_path(Path::new(".config/timber.toml")).unwrap();
        index.write().unwrap();
        let tree = git.find_tree(index.write_tree().unwrap()).unwrap();
        let at = git2::Time::new(i64::try_from(MOMENT).unwrap(), 0);
        let author = git2::Signature::new("A. Uthor", "author@example.com", &at).unwrap();
        let head = git
            .commit(
                Some("HEAD"),
                &author,
                &author,
                "feat: the machine\n",
                &tree,
                &[],
            )
            .unwrap();
        Revision::new(head.to_string())
    }

    fn of(channel: &str) -> ChannelId {
        ChannelId::new(
            Some(ComponentName::new(COMPONENT)),
            ChannelName::new(channel),
        )
    }

    fn named(id: &str, kinds: &[ClaimKind]) -> NamedSigner {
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

    /// `chuck`, the member `sha256:7c2f…` under `acme`, who signs a person's
    /// move on their own device.
    const CHUCK: &str = "chuck";

    /// `chuck` as the member that acme's ledger holds a key for.
    fn member() -> timber_seams::Member {
        timber_fakes::person(
            "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f",
        )
    }

    /// The root `acme`, as a policy over the fakes holds it.
    fn acme() -> timber_seams::Root {
        timber_seams::Root {
            name: "acme".into(),
            domain: Digest::of(b"acme's first entry"),
        }
    }

    /// A channel's policy requiring a claim of each `(kind, signer)`,
    /// promoted by the host and the builder, main's CI job, which builds
    /// each version in a run on `main`, and moved by a person through
    /// `chuck`, the one member it lets claim a promotion.
    fn requiring(claims: &[(ClaimKind, &str)]) -> Required {
        Required::Channel {
            claims: claims
                .iter()
                .map(|(kind, signer)| RequiredClaim {
                    kind: *kind,
                    check: None,
                    installation: None,
                    suite: None,
                    soak_time: None,
                    signers: vec![named(signer, &[*kind])],
                    asked_of: AskedOf::Every,
                })
                .collect(),
            promotes_from: None,
            promoted_by: vec![
                named(HOST, &[ClaimKind::Promotion]),
                named(BUILDER, &[ClaimKind::Provenance, ClaimKind::Promotion]),
            ],
            approvers: Approvers::NoneNamed(vec![NamedSigner {
                verified_by:
                    "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f@acme"
                        .into(),
                root: Some(acme()),
                ..named(CHUCK, &[ClaimKind::Promotion])
            }]),
        }
    }

    /// `args` as the command line parses them.
    fn parsed(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
    }

    /// Every file under `dir` with its bytes.
    fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        let mut walk = vec![dir.to_path_buf()];
        while let Some(at) = walk.pop() {
            for entry in fs::read_dir(&at).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk.push(path);
                } else {
                    found.insert(path.clone(), fs::read(&path).unwrap());
                }
            }
        }
        found
    }

    /// A repository on `main` declaring `swancloud-srv`, landed; the fakes
    /// holding its 0.3.0 and 0.4.0, each artifact carrying the builder's
    /// provenance; `beta` and `stable` each promoted to 0.4.0 by the host,
    /// among their promoters; and the fake target
    /// bound under `fake`, `cache` running 0.3.0 on it.
    struct Scratch {
        dir: TempDir,
        repo: PathBuf,
        head: Revision,
        fakes: Fakes,
        target: FakeTarget,
        first: Digest,
        second: Digest,
        /// Each installation and the channel that it follows, as the drive
        /// store holds the policy.
        follows: RefCell<Vec<(InstallationName, ChannelName)>>,
    }

    impl Scratch {
        fn new() -> Scratch {
            Scratch::whose_default_is("main")
        }

        /// The same in a repository whose one branch is `branch`.
        fn whose_default_is(branch: &str) -> Scratch {
            let dir = TempDir::new().unwrap();
            let repo = dir.path().join("repo");
            let head = landed(&repo);
            if branch != "main" {
                let git = git2::Repository::open(&repo).unwrap();
                let mut main = git.find_branch("main", git2::BranchType::Local).unwrap();
                main.rename(branch, false).unwrap();
            }
            let mut fakes = Fakes::new();
            fakes.policy.declares(declared());
            fakes.landing.land(&Branch::new(branch), &head);
            fakes.landing.defaults_to(&Branch::new(branch));
            fakes.signer.hold(&SignerId::new(HOST));
            fakes.member(
                &SignerId::new(CHUCK),
                &timber_fakes::person(
                    "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f",
                ),
                &acme(),
            );
            let target = fakes.target(&TargetProfile::new("fake"));
            let mut scratch = Scratch {
                dir,
                repo,
                head,
                fakes,
                target,
                first: Digest::of(b"none yet"),
                second: Digest::of(b"none yet"),
                follows: RefCell::new(Vec::new()),
            };
            scratch.first = scratch.published("0.3.0");
            scratch.second = scratch.published("0.4.0");
            for channel in ["beta", "stable"] {
                scratch.promoted(channel);
            }
            scratch.target.runs(
                &InstallationName::new("cache"),
                Running {
                    digest: scratch.first.clone(),
                    converged_at: "2026-01-01T00:00:00Z".into(),
                    note: None,
                },
            );
            scratch.target.at(CONVERGED);
            scratch
        }

        /// `swancloud-srv` at `version` tagged at the head and put in the
        /// fake store, its one artifact the file of the output that
        /// [`POLICY`] declares, carrying the builder's provenance; the
        /// index's digest.
        fn published(&self, version: &str) -> Digest {
            let repo = git2::Repository::open(&self.repo).unwrap();
            let head = repo
                .find_object(git2::Oid::from_str(self.head.as_str()).unwrap(), None)
                .unwrap();
            repo.tag_lightweight(&format!("swancloud-srv-v{version}"), &head, false)
                .unwrap();
            let store = &self.fakes.store;
            let version = Version::new(version);
            let meta = ArtifactMeta::new(
                Ecosystem::new(FILE),
                EcosystemName::new(COMPONENT),
                version.clone(),
            )
            .unwrap();
            let layer = store
                .put_bytes(format!("{COMPONENT} {version}").as_bytes())
                .unwrap()
                .digest;
            let digest = store
                .put_artifact(&Manifest::Artifact {
                    meta: meta.clone(),
                    layers: vec![layer],
                })
                .unwrap()
                .digest;
            let index = IndexMeta::new(
                ComponentName::new(COMPONENT),
                version,
                vec![Artifact {
                    digest: digest.clone(),
                    meta,
                }],
            )
            .unwrap()
            .published_from(self.head.clone(), None);
            let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
            let builder = SignerId::new(BUILDER);
            let signer = FakeSigner::new();
            signer.hold(&builder);
            let checked_out = repo.head().unwrap();
            let branch = Branch::new(checked_out.shorthand().unwrap());
            signer.in_run(&builder, Some(&branch));
            let claim = Claim {
                subject: digest.clone(),
                kind: ClaimKind::Provenance,
                revision: self.head.clone(),
                build: None,
                body: json!({ "buildDefinition": { "buildType": "https://example.com/build/v1", "resolvedDependencies": [timber_seams::catalogue::source(&self.head)] } }),
            };
            store
                .attach(&digest, &signer.sign(&claim, &builder).unwrap())
                .unwrap();
            index
        }

        /// `channel` moved to 0.4.0, its first promotion, by a person's
        /// move `chuck` signed on their own device, in no run, its policy
        /// requiring the builder's provenance and naming no approvers, so
        /// chuck, the member the policy lets claim a promotion, counts for
        /// a person's move.
        fn promoted(&self, channel: &str) {
            self.moved(channel, ("0.4.0", &self.second), None);
            self.fakes.policy.require(
                Audience::Channel(of(channel)),
                requiring(&[(ClaimKind::Provenance, BUILDER)]),
            );
        }

        /// `channel` moved to `to` by chuck, `after` the version that it held
        /// and the claim of the move before; the move's claim.
        fn moved(
            &self,
            channel: &str,
            to: (&str, &Digest),
            after: Option<((&str, &Digest), &Digest)>,
        ) -> Digest {
            let moved = |(version, index): (&str, &Digest)| Moved {
                version: Version::new(version),
                index: index.clone(),
            };
            let predecessor = after.map(|(_, claim)| claim);
            let promotion = Promotion {
                channel: ChannelName::new(channel),
                component: ComponentName::new(COMPONENT),
                to: moved(to),
                from: after.map(|(from, _)| moved(from)),
                predecessor: predecessor.cloned(),
                asker: timber_seams::Asker::Person,
                cause: None,
                executor: None,
                policy: Satisfied {
                    revision: self.head.clone(),
                    claims: vec![],
                },
                at: 1_793_000_000,
            };
            let device = FakeSigner::new();
            device.hold(&SignerId::new(CHUCK));
            let envelope = device
                .sign(&promotion.claim(self.head.clone()), &SignerId::new(CHUCK))
                .unwrap();
            let store = &self.fakes.drive_store;
            store.append(&of(channel), &envelope, predecessor).unwrap()
        }

        /// The publish of `version` recorded with one commit, whose message
        /// is `message`.
        fn noted(&self, version: &str, index: &Digest, message: &str) {
            let repo = git2::Repository::open(&self.repo).unwrap();
            let head = repo.head().unwrap().peel_to_commit().unwrap();
            let (author, tree) = (head.author(), head.tree().unwrap());
            let commit = repo.commit(None, &author, &author, message, &tree, &[&head]);
            let publish = timber_seams::Publish {
                component: ComponentName::new(COMPONENT),
                version: Version::new(version),
                tag: format!("{COMPONENT}-v{version}"),
                revision: self.head.clone(),
                branch: Branch::new("main"),
                index: index.clone(),
                store: Source::new(Seam::Store, "fake"),
                notes: Some(timber_seams::VersionNotes {
                    from: timber_seams::NotesFrom {
                        last: None,
                        commits: vec![Revision::new(commit.unwrap().to_string())],
                    },
                    text: format!("{message}\n"),
                    cut: false,
                    digest: Digest::of(message.as_bytes()),
                }),
                link: None,
                outputs: vec![],
            };
            let record = timber_seams::Record::Publish(publish);
            self.fakes.drive_store.record(&record).unwrap();
        }

        /// `installation` declared at the head, following `channel`, its
        /// target the profile `profile` with `settings`.
        fn declares(&self, installation: &str, channel: &str, profile: &str, settings: Value) {
            self.declares_at(installation, channel, profile, settings, None);
        }

        fn declares_at(
            &self,
            installation: &str,
            channel: &str,
            profile: &str,
            settings: Value,
            address: Option<&str>,
        ) {
            self.follows(installation, channel);
            self.fakes.policy.declares_at(
                &self.head,
                DeclaredInstallation {
                    name: InstallationName::new(installation),
                    channel: of(channel),
                    waits: false,
                    approvers: vec![],
                    target: Some(TargetTable {
                        profile: TargetProfile::new(profile),
                        settings,
                        definition: None,
                    }),
                    applied_by: None,
                    setup: vec![],
                    address: address.map(timber_seams::InstallationAddress::new),
                    agents: AgentRules::default(),
                },
            );
        }

        /// The policy recorded in the drive store, in which `installation`
        /// follows `channel` too.
        fn follows(&self, installation: &str, channel: &str) {
            let mut follows = self.follows.borrow_mut();
            follows.push((
                InstallationName::new(installation),
                ChannelName::new(channel),
            ));
            let component = ComponentName::new(COMPONENT);
            let each: Vec<_> = follows.iter().map(|(i, c)| (&component, i, c)).collect();
            self.fakes.drive_store.declares(&each);
        }

        /// The first start of `installation`, on `beta` at 0.4.0, as the cloud
        /// writes it.
        fn starts(&self, installation: &str) -> ActId {
            let id = ActId::parse(START).unwrap();
            let start = timber_seams::ApplyStart {
                of: timber_seams::AppliedTo {
                    component: ComponentName::new(COMPONENT),
                    installation: InstallationName::new(installation),
                },
                id: id.clone(),
                channel: ChannelName::new("beta"),
                index: self.second.clone(),
                try_: 1,
                wait_until: MOMENT + 900,
                replaces: None,
                asked: None,
                at: MOMENT,
            };
            let start = ApplyRecord::Start(start);
            self.fakes.drive_store.place_apply(&start);
            id
        }

        /// What timber recorded of each run, in a word each.
        fn recorded(&self) -> Vec<&'static str> {
            let records = self.fakes.drive_store.applies_recorded();
            let words = records.iter().map(|record| match record {
                ApplyRecord::Start(_) => "start",
                ApplyRecord::Begin(_) => "begin",
                ApplyRecord::End { .. } => "end",
                ApplyRecord::Lapse(_) => "lapse",
                ApplyRecord::Again(_) => "ask",
            });
            words.collect()
        }

        /// The line of the newest run, which timber began: its start, itself,
        /// 0.4.0's index, as no publish names it, and its try.
        fn start_line(&self) -> String {
            let records = self.fakes.drive_store.applies_recorded();
            let begun = records.iter().rev().find_map(|record| match record {
                ApplyRecord::Begin(begin) => Some((&begin.start, &begin.run)),
                _ => None,
            });
            let (start, run) = begun.expect("a run began");
            format!("start {start}, run {run}: {}, try 1", self.second)
        }

        fn binding(&self) -> Binding {
            Binding {
                state: None,
                drive: crate::profiles::drive_store::drive::open::local(),
                seams: self.fakes.seams(),
                store: Source::new(Seam::Store, "layout /srv/timber/layout"),
                signer: Some(SignerId::new(HOST)),
                trust: vec![],
                upstreams: Default::default(),
                landing_remote: None,
                landing_profile: None,
                shared: std::sync::Arc::new(timber_fakes::FakeSharedHistory),
                merges: std::sync::Arc::new(timber_fakes::FakeTreeMerge::default()),
            }
        }

        /// The fakes bound, and the targets that timber ships over them.
        fn binding_of_targets(&self) -> Binding {
            let reaching = || {
                Ok(profiles::target::Reaching {
                    stores: Box::new(timber_fakes::OneStore(self.fakes.store.clone())),
                    drive_store: Box::new(self.fakes.drive_store.clone()),
                    store: Box::new(self.fakes.store.clone()),
                })
            };
            let repository = timber_seams::RepositoryName {
                owner: "afterthought".into(),
                name: "swancloud".into(),
            };
            let mut binding = self.binding();
            binding.seams.targets =
                profiles::target::bound(&reaching, &self.repo, Ok(repository), &[]).unwrap();
            binding
        }

        /// `args` asked through `run` over `binding`, git's reads of the
        /// checkout for a binding answered in the process: the exit code
        /// and what it printed.
        fn run_over(&self, binding: &SeamResult<Binding>, args: &[&str]) -> (i32, String) {
            let mut cli = parsed(args).expect("the arguments parse");
            let _git = crate::profiles::landing::checkout::git();
            let mut out = Vec::new();
            let code = match cli.take_params(&self.repo) {
                Ok(()) => crate::run(&cli, binding, &self.repo, &mut out),
                Err(not) => crate::run(&cli, &Err(not), &self.repo, &mut out),
            };
            (code, String::from_utf8(out).unwrap())
        }

        /// `args` asked through `run` over the fakes.
        fn run(&self, args: &[&str]) -> (i32, String) {
            self.run_over(&Ok(self.binding()), args)
        }

        /// The digest of `chuck`'s move at the head of `beta`.
        fn head(&self) -> Digest {
            let chain = self.fakes.drive_store.chain(&of("beta")).unwrap();
            chain.claims.last().expect("beta has a head").digest()
        }

        /// How `chuck`'s move at the head of `beta` stands: for good, at the
        /// entry after the one that the fake ledger registers their key at.
        fn stands(&self) -> timber_core::Stands {
            let act = self.head();
            let Ok(timber_seams::Placed::At(place)) = self.fakes.drive_store.place(&act) else {
                panic!("beta's head has no place")
            };
            let registered = match self.fakes.keys.holder(&acme().domain, &member().key) {
                Ok(timber_seams::keys::Holder::Held { registered, .. }) => registered,
                other => panic!("chuck's key is held by {other:?}"),
            };
            timber_core::Stands {
                act,
                signer: SignerId::new(CHUCK),
                key: timber_core::domain::fingerprint(&member().key),
                store: Some(place.store),
                drive: Some(place.drive),
                standing: Standing::ForGood {
                    entry: registered + 1,
                },
                other_tree: None,
            }
        }

        /// What the target was asked of what it runs, or to apply, in
        /// order: every operation but the settings it is to be handed and the
        /// credentials they name, by which the reading of the policy judges
        /// those settings, whether what runs an installation gives them, and
        /// which settings name outputs.
        fn ops(&self) -> Vec<TargetOp> {
            let calls = self.target.calls().into_iter().map(|c| c.op);
            calls
                .filter(|op| {
                    !matches!(
                        op,
                        TargetOp::SettingsHanded
                            | TargetOp::Credentials
                            | TargetOp::RunGivesCredentials
                            | TargetOp::Outputs
                    )
                })
                .collect()
        }

        /// The digests of the report claims attached to `index`, in the
        /// order attached.
        fn reports_on(&self, index: &Digest) -> Vec<Digest> {
            self.fakes
                .store
                .claims_of(index)
                .unwrap()
                .iter()
                .filter(|e| Claim::from_envelope(e).is_some_and(|c| c.kind == ClaimKind::Report))
                .map(|e| e.digest())
                .collect()
        }
    }

    /// `answer`'s start and run, taken out of it: each is a new id.
    fn taken_ids(answer: &mut Value) -> [Option<Value>; 2] {
        let held = answer.as_object_mut().unwrap();
        ["start", "run"].map(|key| held.remove(key))
    }

    /// The source a JSON answer that is not `ok` names.
    fn source_of(printed: &Value) -> Value {
        assert!(printed.get("answer").is_none(), "{printed}");
        printed["error"]["source"].clone()
    }

    // Requirement: Apply converges one installation

    #[test]
    fn an_installation_applied_prints_it_its_channel_the_version_its_index_and_the_report() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let (code, printed) = s.run(&["apply", "cache", "--component", COMPONENT]);
        assert_eq!(code, render::OK, "{printed}");
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(
            lines,
            [
                format!(
                    "cache of swancloud-srv follows beta: 0.4.0 ({}) applied",
                    s.second
                ),
                "  a person's move by chuck, the member sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f".into(),
                format!("    {}", s.stands()),
                format!("  before: {}", s.first),
                format!("  runs: {}, converged {CONVERGED}", s.second),
                format!("  report: {}", s.reports_on(&s.second)[0]),
                "    not counted: the policy lets host claim no report of cache of swancloud-srv"
                    .into(),
                s.start_line(),
                "drive local".into(),
            ],
            "{printed}"
        );
        assert_eq!(
            s.ops(),
            [
                TargetOp::Desired,
                TargetOp::Current,
                TargetOp::Apply,
                TargetOp::Report
            ]
        );
    }

    /// The move that a computer's key signed is the policy's, told by the
    /// name that the policy lists the key under and by no member
    /// (a-channel-move-is-signed-by-whoever-makes-it).
    #[test]
    fn a_computers_move_is_told_as_the_policys_by_its_signer() {
        let s = Scratch::new();
        let studio = SignerId::new("studio");
        s.fakes.signer.by_key(&studio);
        let edge = of("edge");
        let mut required = requiring(&[(ClaimKind::Provenance, "studio")]);
        if let Required::Channel { promoted_by, .. } = &mut required {
            let kinds = [ClaimKind::Provenance, ClaimKind::Promotion];
            *promoted_by = vec![named("studio", &kinds)];
        }
        s.fakes
            .policy
            .require(Audience::Channel(edge.clone()), required);
        s.fakes.policy.auto(&edge, false);
        s.declares("cache", "edge", "fake", json!({}));

        let key = FakeSigner::new();
        key.hold(&studio);
        let Ok(timber_seams::Held::Manifest(Manifest::Index(index))) =
            s.fakes.store.read(&s.second)
        else {
            panic!("0.4.0's index is not held")
        };
        for artifact in index.artifacts() {
            let claim = Claim {
                subject: artifact.digest.clone(),
                kind: ClaimKind::Provenance,
                revision: s.head.clone(),
                build: None,
                body: json!({ "buildDefinition": { "buildType": "https://example.com/build/v1", "resolvedDependencies": [timber_seams::catalogue::source(&s.head)] } }),
            };
            let envelope = key.sign(&claim, &studio).unwrap();
            s.fakes.store.attach(&artifact.digest, &envelope).unwrap();
        }
        let promotion = Promotion {
            channel: edge.name.clone(),
            component: ComponentName::new(COMPONENT),
            to: Moved {
                version: Version::new("0.4.0"),
                index: s.second.clone(),
            },
            from: None,
            predecessor: None,
            asker: Asker::Ci,
            cause: Some(timber_seams::Cause::Publish {
                revision: s.head.clone(),
                index: s.second.clone(),
            }),
            executor: Some(timber_seams::Executor::open(&studio)),
            policy: Satisfied {
                revision: s.head.clone(),
                claims: vec![],
            },
            at: 1_793_000_000,
        };
        let envelope = key.sign(&promotion.claim(s.head.clone()), &studio).unwrap();
        s.fakes.drive_store.append(&edge, &envelope, None).unwrap();

        let (code, printed) = s.run(&["apply", "cache", "--component", COMPONENT]);
        assert_eq!(code, render::OK, "{printed}");
        assert!(
            printed
                .lines()
                .any(|l| l == "  the policy's move by studio"),
            "{printed}"
        );
        for word in ["person", "member"] {
            assert!(!printed.contains(word), "{printed}");
        }
    }

    #[test]
    fn json_prints_the_cores_answer_value_for_value() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let (code, printed) = s.run(&["apply", "cache", "--component", COMPONENT, "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let mut printed: Value = serde_json::from_str(&printed).unwrap();
        assert!(
            printed["value"].get("after").is_none(),
            "the apply names a move after its report: {printed}"
        );
        // Beside the core's answer: the start and the run, and the drive whose
        // store holds the report.
        let [start, run] = taken_ids(&mut printed);
        assert!(start.is_some() && run.is_some());
        let drive = printed.as_object_mut().unwrap().remove("drive");
        assert_eq!(drive, Some(json!("local")));
        let core: SeamResult<Applied> = Ok(Applied {
            installation: InstallationName::new("cache"),
            component: ComponentName::new(COMPONENT),
            channel: ChannelName::new("beta"),
            version: Version::new("0.4.0"),
            index: s.second.clone(),
            asker: Asker::Person,
            signer: SignerId::new(CHUCK),
            member: Some(
                timber_fakes::person(
                    "sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f",
                )
                .principal,
            ),
            applied: true,
            current: Ok(s.first.clone()),
            running: Ok(Running {
                digest: s.second.clone(),
                converged_at: CONVERGED.into(),
                note: None,
            }),
            report: Ok(s.reports_on(&s.second)[0].clone()),
            unattached: None,
            uncounted: Some(Ok(SignerId::new(HOST))),
            waits: None,
            unknown_keys: vec![],
            stands: Some(s.stands()),
        });
        assert_eq!(printed, answer_json(&core));
    }

    // Requirement: Apply prints the note of its target

    /// The note under what runs and in the JSON, on the run that applies and
    /// on one that applies nothing, each exiting as with none.
    #[test]
    fn note_is_printed_under_what_runs_and_held_in_the_json_of_each_run() {
        let note = "swancloud-srv-v0.4.0 was not sent to Jira: its commits name no issue of SHOP";
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.target.note(&InstallationName::new("cache"), note);
        for applied in [true, false] {
            let (code, printed) = s.run(&["apply", "cache"]);
            assert_eq!(code, render::OK, "{printed}");
            let mut lines = printed.lines();
            if !applied {
                let nothing = lines.next().unwrap();
                assert!(nothing.starts_with("nothing: "), "{printed}");
            }
            assert_eq!(
                lines.next().unwrap().contains("nothing applied"),
                !applied,
                "{printed}"
            );
            let runs = lines.position(|line| line.starts_with("  runs: "));
            assert!(runs.is_some(), "{printed}");
            assert_eq!(lines.next(), Some(format!("    {note}").as_str()));
        }
        let (code, printed) = s.run(&["apply", "cache", "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed["value"]["running"]["value"]["note"], note);
        assert_eq!(printed["value"]["applied"], false);
    }

    // Requirement: Apply's answer says where its report does not count

    /// The host may claim a report of `cache`: the text ends at the
    /// report's digest and the JSON names nothing uncounted. It names
    /// another installation: both name it, and the exit is the same.
    #[test]
    fn an_apply_whose_report_does_not_count_names_its_signer_and_exits_0() {
        for (named_in_policy, counts) in [("cache", true), ("staging", false)] {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            s.fakes.policy.require(
                Audience::Layout,
                Required::Layout {
                    claims: vec![],
                    given: false,
                    signers: vec![NamedSigner {
                        installations: Some(vec![format!("{COMPONENT}.{named_in_policy}")]),
                        ..named(HOST, &[ClaimKind::Report])
                    }],
                },
            );
            let (code, printed) = s.run(&["apply", "cache"]);
            assert_eq!(code, render::OK, "{printed}");
            let line =
                "    not counted: the policy lets host claim no report of cache of swancloud-srv";
            assert_eq!(printed.lines().any(|l| l == line), !counts, "{printed}");
            assert_eq!(printed.contains("not counted"), !counts, "{printed}");

            let (code, printed) = s.run(&["apply", "cache", "--again", "--json"]);
            assert_eq!(code, render::OK, "{printed}");
            let printed: Value = serde_json::from_str(&printed).unwrap();
            assert_eq!(
                printed["value"].get("uncounted"),
                (!counts)
                    .then(|| json!({ "answer": "ok", "value": HOST }))
                    .as_ref(),
                "{printed}"
            );
        }
    }

    #[test]
    fn a_target_that_keeps_no_marker_prints_its_unread_reason_and_exits_unreadable() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.target.holds_no_marker();
        let (code, printed) = s.run(&["apply", "cache"]);
        assert_eq!(code, render::UNREADABLE, "{printed}");
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(
            lines,
            [
                format!(
                    "cache of swancloud-srv follows beta: 0.4.0 ({}) applied",
                    s.second
                ),
                "  a person's move by chuck, the member sha256:7c2fb65f4b5accae489fa673e5687fa8e62a9b105ee330bc041ebb4a8bb5750f".into(),
                format!("    {}", s.stands()),
                "  before:".to_string(),
                "    the target (fake) could not read what cache runs".to_string(),
                NO_MARKER.to_string(),
                "  runs:".to_string(),
                "    the target (fake) could not read what cache runs".to_string(),
                NO_MARKER.to_string(),
                "  report:".to_string(),
                "    the target (fake) could not read what cache runs".to_string(),
                NO_MARKER.to_string(),
                s.start_line(),
                "drive local".to_string(),
            ],
            "{printed}"
        );
    }

    #[test]
    fn an_installation_running_the_head_already_says_so_and_applies_nothing() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        assert_eq!(s.run(&["apply", "cache"]).0, render::OK);
        let (code, printed) = s.run(&["apply", "cache"]);
        assert_eq!(code, render::OK, "{printed}");
        let lines: Vec<&str> = printed.lines().take(2).collect();
        assert_eq!(
            lines,
            [
                format!("nothing: cache of {COMPONENT} runs 0.4.0, the version of beta"),
                format!(
                    "cache of swancloud-srv follows beta: 0.4.0 ({}) running it already, \
                     nothing applied",
                    s.second
                )
            ],
            "{printed}"
        );
        assert_eq!(s.recorded(), ["start", "begin", "end"]);
        let applies = s.ops().iter().filter(|op| **op == TargetOp::Apply).count();
        assert_eq!(applies, 1, "applied again");
    }

    #[test]
    fn a_claim_found_wanting_prints_the_refusal_naming_it_exits_1_and_applies_nothing() {
        let s = Scratch::new();
        s.declares("prod", "stable", "fake", json!({}));
        s.fakes.policy.require(
            Audience::Channel(of("stable")),
            requiring(&[
                (ClaimKind::Provenance, BUILDER),
                (ClaimKind::Rebuild, "box"),
            ]),
        );
        let (code, printed) = s.run(&["apply", "prod"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("no rebuild"), "{printed}");
        assert!(printed.contains("box"), "{printed}");
        assert!(!s.ops().contains(&TargetOp::Apply), "applied");

        let (code, printed) = s.run(&["apply", "prod", "--again", "--json"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(
            printed["error"]["why"]["wanting"]["kind"], "rebuild",
            "{printed}"
        );
        assert!(!s.ops().contains(&TargetOp::Apply), "applied");
    }

    // Requirement: Apply binds the repository's targets

    #[test]
    fn an_installation_naming_the_nix_cache_reaches_it_and_timber_writes_nothing() {
        let s = Scratch::new();
        s.declares(
            "cache",
            "beta",
            "nix_cache",
            json!({ "attic": "fleet:swancloud", "closures": [COMPONENT] }),
        );
        let mut binding = s.binding();
        let reaching = || {
            Ok(profiles::target::Reaching {
                stores: Box::new(timber_fakes::OneStore(s.fakes.store.clone())),
                drive_store: Box::new(s.fakes.drive_store.clone()),
                store: Box::new(s.fakes.store.clone()),
            })
        };
        let repository = timber_seams::RepositoryName {
            owner: "afterthought".into(),
            name: "swancloud".into(),
        };
        binding.seams.targets =
            profiles::target::bound(&reaching, &s.repo, Ok(repository), &[]).unwrap();
        let before = files(s.dir.path());
        let (_, printed) = s.run_over(&Ok(binding), &["apply", "cache", "--json"]);
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(
            source_of(&printed),
            serde_json::to_value(Source::new(Seam::Target, "nix_cache")).unwrap(),
            "{printed}"
        );
        assert_eq!(files(s.dir.path()), before, "timber wrote a file");
    }

    // Requirement: Apply passes over another installation's adapter that
    // its host lacks

    /// `cache` on a channel with no chain names a setting that timber's own
    /// `nix_cache` does not read: with timber's own bound, the apply stops
    /// at the setting; with the host's `[adapters.nix_cache]`, which reads
    /// it, bound over it, the policy reads, and there is no version to start.
    #[test]
    fn the_hosts_definition_of_nix_cache_reads_the_settings_of_the_installation_asked_for() {
        let s = Scratch::new();
        s.declares("cache", "edge", "nix_cache", json!({ "bucket": "fleet" }));
        let host = profiles::target::adapter::definition::read(
            &toml::from_str("apply = [[\"push\", \"{{bucket}}\"]]\n[settings]\nbucket = {}\n")
                .unwrap(),
            "nix_cache",
            "/home/a/.config/timber/config.toml",
        )
        .unwrap();
        let applied_with = |adapters: &[_]| -> Value {
            let mut binding = s.binding();
            binding.seams.targets = profiles::target::bound(
                &|| Ok(profiles::target::one_store(s.fakes.store.clone())),
                &s.repo,
                Ok(timber_seams::RepositoryName {
                    owner: "afterthought".into(),
                    name: "swancloud".into(),
                }),
                adapters,
            )
            .unwrap();
            let (_, printed) = s.run_over(&Ok(binding), &["apply", "cache", "--json"]);
            serde_json::from_str(&printed).unwrap()
        };
        let own = applied_with(&[]);
        assert_eq!(source_of(&own)["seam"], "target", "{own}");
        assert!(own.to_string().contains("bucket"), "{own}");
        let hosts = applied_with(&[host]);
        let nothing = hosts["nothing"].as_str().unwrap_or_default();
        assert!(nothing.contains("edge of swancloud-srv names no version"));
    }

    /// What wrangler prints for a Worker that the account does not hold.
    const NO_WORKER: &str = "\u{2718} [ERROR] A request to the Cloudflare API failed.\n\n  \
                             This Worker does not exist on your account. [code: 10007]\n\n\n\
                             If you think this is a bug, please open an issue\n";

    /// A Worker as a stand-in `bun` keeps it, `s`'s checkout holding the
    /// lockfile that fixes its packages: the deploy's mark is kept, and read
    /// back with [`CONVERGED`]; the mark beside it.
    fn worker(s: &Scratch) -> (StandIn, Rc<RefCell<Option<String>>>) {
        worker_that(s, |_| None)
    }

    /// [`worker`], of which each run that `runs` answers ends so.
    fn worker_that(
        s: &Scratch,
        runs: impl Fn(&Call) -> Option<Ran> + 'static,
    ) -> (StandIn, Rc<RefCell<Option<String>>>) {
        fs::write(s.repo.join("bun.lock"), "{}\n").unwrap();
        let mark = Rc::new(RefCell::new(None::<String>));
        let kept = mark.clone();
        let bun = StandIn::new("bun", move |call: &Call| {
            if let Some(ran) = runs(call) {
                return Ok(ran);
            }
            let args = call.args_text();
            Ok(match (args[0].as_str(), args.get(2)) {
                ("-e", Some(index)) => {
                    *kept.borrow_mut() = Some(index.clone());
                    Ran::exited(0, "", "")
                }
                ("-e", None) if checks(&args[1]) => Ran::exited(0, "", ""),
                ("-e", None) => match &*kept.borrow() {
                    Some(index) => {
                        let read = json!({ "index": index, "at": CONVERGED });
                        Ran::exited(0, read.to_string(), "")
                    }
                    None => Ran::exited(1, "", NO_WORKER),
                },
                _ => Ran::exited(0, "", ""),
            })
        });
        (bun, mark)
    }

    /// A site's deploy, of the version's file that its installation names in
    /// `archive`, whose lockfile fixes its packages, that ends well is read
    /// back: the apply exits 0 with its report signed, and a second apply
    /// of the index it runs deploys nothing and answers the same report.
    #[test]
    fn a_site_deployed_exits_0_with_its_report_signed_and_is_not_deployed_again() {
        let s = Scratch::new();
        s.declares(
            "live",
            "beta",
            "cloudflare_workers",
            json!({ "archive": COMPONENT }),
        );
        let (bun, mark) = worker(&s);
        let _mkdir = StandIn::quiet("mkdir");
        let _tar = StandIn::quiet("tar");
        let binding = Ok(s.binding_of_targets());
        let deploys = || {
            let calls = bun.calls();
            calls.iter().filter(|c| c.args_text()[0] == "x").count()
        };

        let (code, printed) = s.run_over(&binding, &["apply", "live", "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let first: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(first["value"]["applied"], true, "{printed}");
        assert_eq!(first["value"]["current"]["error"]["kind"], "absent");
        assert_eq!(
            mark.borrow().as_deref(),
            Some(s.second.to_string().as_str())
        );
        assert_eq!(s.reports_on(&s.second).len(), 1, "{printed}");
        assert_eq!(deploys(), 1);

        let (code, printed) = s.run_over(&binding, &["apply", "live", "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let second: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(second["value"]["applied"], false, "{printed}");
        assert_eq!(second["value"]["report"], first["value"]["report"]);
        assert_eq!(s.reports_on(&s.second).len(), 1, "{printed}");
        assert_eq!(deploys(), 1, "deployed again");
    }

    /// The run that failed was the deploy, and nothing was read: the answer and the
    /// end that the store holds say so, with the command and its exit code. The end is
    /// still `unreadable`, so the next try waits as before.
    #[test]
    fn a_deploy_whose_program_fails_says_that_it_could_not_deploy() {
        let s = Scratch::new();
        let of_the_site = json!({ "archive": COMPONENT });
        s.declares("live", "beta", "cloudflare_workers", of_the_site);
        fs::write(s.repo.join("bun.lock"), "{}\n").unwrap();
        let _bun = StandIn::new("bun", move |call: &Call| {
            let args = call.args_text();
            Ok(match (args[0].as_str(), args.get(2)) {
                ("-e", Some(_)) => Ran::exited(3, "", "no such stage\n"),
                ("-e", None) if !checks(&args[1]) => Ran::exited(1, "", NO_WORKER),
                _ => Ran::exited(0, "", ""),
            })
        });
        let _mkdir = StandIn::quiet("mkdir");
        let _tar = StandIn::quiet("tar");
        let (code, printed) = s.run_over(&Ok(s.binding_of_targets()), &["apply", "live"]);
        assert_eq!(code, render::UNREADABLE, "{printed}");
        let says = "the target (cloudflare_workers) could not deploy with bun -e <script>";
        assert!(printed.contains(says), "{printed}");
        assert!(printed.contains("no such stage"), "{printed}");

        let records = s.fakes.drive_store.applies_recorded();
        let Some(ApplyRecord::End { end, .. }) = records.last() else {
            panic!("recorded {records:?}")
        };
        let timber_seams::ApplyAnswer::Unreadable { words, .. } = &end.answer else {
            panic!("ended {end:?}")
        };
        assert!(words.starts_with(says), "{words}");
        assert!(words.contains("exit code 3"), "{words}");
        assert!(!words.contains("could not read"), "{words}");
    }

    // Requirement: A first deploy says in one line that nothing is live yet

    /// The lines of `live`'s apply that say what it ran before, the read
    /// failing with `words`.
    fn before(words: &'static str) -> String {
        let s = Scratch::new();
        s.declares(
            "live",
            "beta",
            "cloudflare_workers",
            json!({ "archive": COMPONENT }),
        );
        fs::write(s.repo.join("bun.lock"), "{}\n").unwrap();
        let _bun = StandIn::new("bun", move |call: &Call| {
            let args = call.args_text();
            Ok(match (args[0].as_str(), args.get(2)) {
                ("-e", None) if !checks(&args[1]) => Ran::exited(1, "", words),
                _ => Ran::exited(0, "", ""),
            })
        });
        let _mkdir = StandIn::quiet("mkdir");
        let _tar = StandIn::quiet("tar");
        let (_, printed) = s.run_over(&Ok(s.binding_of_targets()), &["apply", "live"]);
        assert!(!printed.contains("Bun.spawnSync"), "a script: {printed}");
        let (_, after) = printed.split_once("  before:").expect("what ran before");
        let (before, _) = after.split_once("  runs:").expect("what runs");
        before.to_string()
    }

    #[test]
    fn a_first_deploy_says_in_one_line_that_nothing_is_live_yet() {
        assert_eq!(before(NO_WORKER), " nothing is live yet\n");
    }

    #[test]
    fn a_read_that_failed_is_an_error_in_two_lines_and_never_nothing_live() {
        let said = before(
            "\u{2718} [ERROR] A request to the Cloudflare API failed.\n\n  \
             Authentication error [code: 10000]\n\n\nIf you think this is a bug\n",
        );
        let lines: Vec<&str> = said.trim().lines().map(str::trim).collect();
        assert_eq!(lines.len(), 2, "{said}");
        assert!(
            lines[0].ends_with(&format!(
                "could not read what installation live of {COMPONENT} runs"
            )),
            "{said}"
        );
        assert_eq!(
            lines[1],
            "Authentication error [code: 10000] (check the installation's key, its account and \
             the network, then apply again)"
        );
        assert!(!said.contains("nothing is live"), "{said}");
    }

    // Requirement: Apply counts a person's head through the counted
    // approvers

    /// `beta`'s change of approvers adding `alice` waits at the head, its
    /// counted approver `chuck` at a first policy before it: an apply of
    /// `cache`, whose head `chuck` signed, prints the change beneath its
    /// first line, and its JSON carries it.
    #[test]
    fn an_apply_while_a_change_waits_names_it_beneath_its_first_line_and_in_its_json() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let first = Revision::new(format!("{:040x}", 1));
        s.fakes.landing.land(&Branch::new("main"), &first);
        s.fakes.landing.land(&Branch::new("main"), &s.head);
        s.fakes.policy.first_policy(&first);
        let Required::Channel {
            claims,
            promotes_from,
            promoted_by,
            approvers,
        } = requiring(&[(ClaimKind::Provenance, BUILDER)])
        else {
            unreachable!("a channel's policy")
        };
        let mut listed = approvers.signers().to_vec();
        listed.push(NamedSigner {
            verified_by:
                "sha256:a11c06c97f0e00af1a1fc3328fa763a9269723c8db8fac4f93af71db186d6e90@acme"
                    .into(),
            root: Some(acme()),
            ..named("alice", &[ClaimKind::Promotion])
        });
        s.fakes.policy.require_at(
            &s.head,
            Audience::Channel(of("beta")),
            Required::Channel {
                claims,
                promotes_from,
                promoted_by,
                approvers: Approvers::NoneNamed(listed),
            },
        );
        let (code, printed) = s.run(&["apply", "cache", "--component", COMPONENT]);
        assert_eq!(code, render::OK, "{printed}");
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(
            lines[1],
            format!(
                "  a change of who signs beta waits at {}, the policy {}: adds alice; signed by one of chuck",
                s.head,
                timber_seams::SignedOver::nothing().policy
            ),
            "{printed}"
        );
        let (code, printed) = s.run(&["apply", "cache", "--component", COMPONENT, "--json"]);
        assert_eq!(code, render::OK, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(
            printed["value"]["waits"]["revision"],
            s.head.as_str(),
            "{printed}"
        );
        assert_eq!(
            printed["value"]["waits"]["adds"],
            json!(["alice"]),
            "{printed}"
        );
    }

    // Requirement: Apply names on standard error what a tool never took

    /// `apply cache --json` with `tracker` told of it by a program that
    /// answers each try with `503`, or with no tool told: the exit, what it
    /// printed with the report's own digest taken out, and the lines on
    /// standard error.
    fn told_by_a_tool_that_is_down(told: bool, target_fails: bool) -> (i32, Value, Vec<String>) {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        if target_fails {
            let fault = Fault::Unreadable("no such stage\nand more".into());
            s.target.fault(TargetOp::Apply, fault, Times::Once);
        }
        if told {
            let tracker = timber_seams::ToolTold {
                integration: timber_seams::IntegrationName::new("tracker"),
                adapter: TargetProfile::new("tracker"),
                credential: None,
                definition: Some(json!({ "program": ["tracker"] })),
                settings: Default::default(),
                pass_env: Vec::new(),
                installations: vec![timber_seams::InstallationId::of(
                    &of("beta"),
                    &InstallationName::new("cache"),
                )],
            };
            s.fakes.policy.tells_at(&s.head, vec![tracker]);
        }
        let (tools, _, lines) = profiles::tools::tests::tellers(&s.fakes.store);
        let mut binding = s.binding();
        binding.seams.tools = Box::new(tools);
        let _tracker = StandIn::new("tracker", |_| Ok(Ran::exited(1, "", "503\n")));
        let args = ["apply", "cache", "--component", COMPONENT, "--json"];
        let (code, printed) = s.run_over(&Ok(binding), &args);
        let mut printed = serde_json::from_str(&printed).expect("one JSON document");
        taken_ids(&mut printed);
        let lines = lines.take();
        (code, printed, lines)
    }

    #[test]
    fn untold_states_are_on_standard_error_and_the_answer_and_exit_as_with_no_tool() {
        for (target_fails, ended) in [(false, "succeeded"), (true, "failed")] {
            let (code, printed, lines) = told_by_a_tool_that_is_down(true, target_fails);
            let untold = |state: &str| {
                format!(
                    "timber apply: tracker was not told that the deploy of 0.4.0 to \
                     {COMPONENT}/cache {state}: 503"
                )
            };
            assert_eq!(lines, [untold("started"), untold(ended)]);
            assert!(!printed.to_string().contains("tracker"), "{printed}");
            let without = told_by_a_tool_that_is_down(false, target_fails);
            assert_eq!((code, printed, vec![]), without);
            assert_eq!(code == render::OK, !target_fails);
        }
    }

    /// `apply cache`, at `address`, on a host whose policy turns `github` on
    /// for deploys with the key `credential`, where it names one: the lines
    /// on standard error. No place is read for the key.
    fn told_by_github(address: Option<&str>, credential: Option<&str>) -> Vec<String> {
        let s = Scratch::new();
        s.declares_at("cache", "beta", "fake", json!({}), address);
        let github = timber_seams::ToolTold {
            integration: timber_seams::IntegrationName::new("github"),
            adapter: TargetProfile::new("github"),
            credential: credential.map(|name| timber_seams::CredentialName::of(name).unwrap()),
            definition: None,
            settings: Default::default(),
            pass_env: Vec::new(),
            installations: vec![timber_seams::InstallationId::of(
                &of("beta"),
                &InstallationName::new("cache"),
            )],
        };
        s.fakes.policy.tells_at(&s.head, vec![github]);
        let (tools, _, lines) = profiles::tools::tests::tellers(&s.fakes.store);
        let mut binding = s.binding();
        binding.seams.tools = Box::new(tools);
        let (code, printed) = s.run_over(&Ok(binding), &["apply", "cache"]);
        assert_eq!(code, render::OK, "{printed}");
        assert!(s.fakes.credentials.reads().is_empty());
        assert!(s.fakes.kept.calls().is_empty(), "the place was looked for");
        lines.take()
    }

    /// Two tools are told one after the other, so at the most a state holds
    /// the apply for four minutes: for each tool, the minute of the version's
    /// files and the tool's own. The files are read once for each.
    #[test]
    fn untold_states_of_two_tools_hold_the_apply_for_two_minutes_each_at_most() {
        use profiles::tools::tests::{bound, slow};
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let tool = |name: &str| timber_seams::ToolTold {
            integration: timber_seams::IntegrationName::new(name),
            adapter: TargetProfile::new(name),
            credential: None,
            definition: Some(json!({ "program": [name] })),
            settings: Default::default(),
            pass_env: Vec::new(),
            installations: vec![timber_seams::InstallationId::of(
                &of("beta"),
                &InstallationName::new("cache"),
            )],
        };
        let tools = ["chat", "tracker"];
        s.fakes.policy.tells_at(&s.head, tools.map(tool).to_vec());
        let (bound, clock, lines) = bound(&s.fakes.store);
        let (stores, _) = slow(&s.fakes.store, &clock, [60]);
        let mut binding = s.binding();
        let bound = profiles::tools::Bound { stores, ..bound };
        binding.seams.tools = Box::new(profiles::tools::Tellers::new(bound));
        let began = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let _hang = tools.map(|name| {
            let (clock, began) = (clock.clone(), began.clone());
            StandIn::new(name, move |call| {
                let state = call.var("TIMBER_STATE").unwrap().to_str().unwrap();
                let at = profiles::tools::tries::Clock::now(&clock).as_secs();
                began.borrow_mut().push((name, state.to_string(), at));
                clock.runs(call.limit.unwrap());
                Err(std::io::Error::from(std::io::ErrorKind::TimedOut))
            })
        });
        let (code, printed) = s.run_over(&Ok(binding), &["apply", "cache"]);
        assert_eq!(code, render::OK, "{printed}");
        let began = began.take();
        let began: Vec<(&str, &str, u64)> = began
            .iter()
            .map(|(name, state, at)| (*name, state.as_str(), *at))
            .collect();
        assert_eq!(
            began,
            [
                ("chat", "started", 60),
                ("tracker", "started", 180),
                ("chat", "succeeded", 240),
                ("tracker", "succeeded", 300),
            ]
        );
        let ended = profiles::tools::tries::Clock::now(&clock).as_secs();
        assert_eq!(ended, 360);
        assert_eq!(lines.take().len(), 4);
    }

    /// `github` told of a deploy with no key named says so once, on one line.
    #[test]
    fn untold_tool_with_no_key_is_named_once_with_what_is_missing() {
        let lines = told_by_github(Some("https://acme.example"), None);
        let [line] = lines.as_slice() else {
            panic!("said {lines:?}")
        };
        assert!(
            line.starts_with(
                "timber apply: github was told nothing of the deploy of 0.4.0 to \
                 swancloud-srv/cache: [integrations.github] names no credential"
            ),
            "{line}"
        );
    }

    /// An installation that GitHub does not show is named with that, once,
    /// and not with the key that lacks as well.
    #[test]
    fn untold_installation_that_github_does_not_show_is_named_for_its_address() {
        for (address, why) in [
            (None, "it names no `address`"),
            (
                Some("https://site.localhost"),
                "its address https://site.localhost is not one that anyone can open",
            ),
        ] {
            let line = format!(
                "timber apply: github was told nothing of the deploy of 0.4.0 to \
                 swancloud-srv/cache: GitHub shows no deploy of swancloud-srv/cache, since {why}"
            );
            for credential in [None, Some("DEPLOYS")] {
                assert_eq!(told_by_github(address, credential), [line.as_str()]);
            }
        }
    }

    // Requirement: Each version that the channel takes is a released version
    // in Jira, and Jira gets one deployment for each move that is deployed

    /// `jira`, a release that keeps a version in Jira, and `cache`, whose
    /// deploys Jira is told of, each over the one site: a version taken,
    /// applied again and moved back.
    #[test]
    fn jira_holds_the_version_and_its_deploy_and_follows_the_channel_back() {
        use profiles::jira::stand_in::{Jira, ACCOUNT, CLIENT, PROJECT, SITE};
        use profiles::target::jira_version::JiraVersion;
        use timber_seams::{CredentialName, InstallationId, IntegrationName, ToolTold};
        let s = Scratch::new();
        let site = Jira::with(&["SHOP-9", "SHOP-142"]);
        // The host's reports count, so the second run finds each and signs none.
        s.fakes.policy.require(
            Audience::Layout,
            Required::Layout {
                claims: vec![],
                given: false,
                signers: vec![named(HOST, &[ClaimKind::Report])],
            },
        );
        s.noted("0.3.0", &s.first, "feat: pay by card (SHOP-142)");
        s.noted("0.4.0", &s.second, "fix: round the total (SHOP-9)");
        let at = format!("https://{SITE}");
        let (versions, deploys) = ("JIRA_VERSIONS", "JIRA_DEPLOYS");
        let release = json!({ "site": at, "project": PROJECT, "credential": versions });
        s.declares("jira", "beta", "jira_version", release);
        let address = Some("https://cache.acme.example");
        s.declares_at("cache", "beta", "fake", json!({}), address);
        let place = "vault://b.acme.dev/{installation}";
        let secrets = timber_seams::Secrets::new(place, vec!["access_token".into()]);
        s.fakes.policy.names_secrets(secrets.unwrap());
        for installation in ["jira", "cache"] {
            let kept = format!("vault://b.acme.dev/{COMPONENT}-{installation}");
            let of = format!("{COMPONENT}/{installation}");
            s.fakes.kept.keep(&of, &kept);
        }
        for (name, text) in [(versions, ACCOUNT), (deploys, CLIENT)] {
            let name = CredentialName::of(name).unwrap();
            s.fakes.credentials.holds(&name, text, "a fingerprint");
        }
        let told = ToolTold {
            integration: IntegrationName::new("jira"),
            adapter: TargetProfile::new("jira"),
            credential: CredentialName::of(deploys).ok(),
            definition: None,
            settings: [("site".to_string(), at)].into(),
            pass_env: Vec::new(),
            installations: vec![InstallationId::of(
                &of("beta"),
                &InstallationName::new("cache"),
            )],
        };
        s.fakes.policy.tells_at(&s.head, vec![told]);

        let (bound, _, lines) = profiles::tools::tests::bound(&s.fakes.store);
        let bound = profiles::tools::Bound {
            jira: site.client(),
            ..bound
        };
        let mut binding = s.binding();
        binding.seams.tools = Box::new(profiles::tools::Tellers::new(bound));
        let repository = timber_seams::RepositoryName {
            owner: "acme".into(),
            name: "swancloud".into(),
        };
        let target = JiraVersion::over(site.client(), repository, || MOMENT);
        let name = TargetProfile::new("jira_version");
        binding.seams.targets.insert(name, Box::new(target));
        let binding = Ok(binding);
        let applies = |applied: bool| {
            for installation in ["jira", "cache"] {
                let (code, printed) = s.run_over(&binding, &["apply", installation, "--json"]);
                assert_eq!(code, render::OK, "{printed}");
                let printed: Value = serde_json::from_str(&printed).unwrap();
                assert_eq!(printed["value"]["applied"], applied, "{printed}");
            }
        };
        // Each deployment's number, version, state and issues, in order.
        let deployments = || -> Vec<Value> {
            let holds = site.holds();
            let mut held: Vec<_> = holds.deployments.iter().collect();
            held.sort_by_key(|((_, _, number), _)| *number);
            held.into_iter()
                .map(|((_, _, number), sent)| {
                    let issues = &sent["associations"][0]["values"];
                    json!([number, sent["label"], sent["state"], issues])
                })
                .collect()
        };
        let released = |version: &str| {
            let version = site.version(&format!("{COMPONENT}-v{version}"));
            version.map(|version| version.released)
        };
        let (older, newer) = (format!("{COMPONENT}-v0.3.0"), format!("{COMPONENT}-v0.4.0"));

        applies(true);
        assert_eq!((released("0.3.0"), released("0.4.0")), (None, Some(true)));
        assert_eq!(site.fixed_in("SHOP-9"), [newer.as_str()]);
        let taken = json!([1, "0.4.0", "successful", ["SHOP-9"]]);
        assert_eq!(deployments(), std::slice::from_ref(&taken));

        let writes = site.writes().len();
        applies(false);
        assert_eq!(site.writes().len(), writes, "written again");

        let store = &s.fakes.drive_store;
        let chain = timber_core::channel(store, &of("beta")).unwrap();
        let timber_core::Channel::At { chain, .. } = chain else {
            panic!("beta holds no version")
        };
        let before = &chain.last().unwrap().0;
        let after = Some((("0.4.0", &s.second), before));
        s.moved("beta", ("0.3.0", &s.first), after);
        applies(true);
        assert_eq!(
            (released("0.3.0"), released("0.4.0")),
            (Some(true), Some(false))
        );
        assert_eq!(site.fixed_in("SHOP-142"), [older.as_str()]);
        assert_eq!(site.fixed_in("SHOP-9"), [newer.as_str()]);
        let back = json!([2, "0.3.0", "successful", ["SHOP-142"]]);
        assert_eq!(deployments(), [taken, back]);
        assert_eq!(lines.take(), [""; 0]);
    }

    // Requirement: A command says how a person's act stands

    /// `chuck`'s move of `beta` that no head in the ledger holds, and then one
    /// whose key was revoked first: each apply exits as a refusal, saying
    /// the move waits for its store's head or naming the key and the entry,
    /// and the target is asked nothing.
    #[test]
    fn an_apply_of_a_move_that_does_not_count_for_good_exits_1_saying_why() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let key = timber_core::domain::fingerprint(&member().key);
        for (more, standing, said) in [
            (
                &[][..],
                Standing::Waits,
                vec![s.head().to_string(), "waits for a head of the store".into()],
            ),
            (
                &["--again"],
                Standing::Revoked { entry: 28 },
                vec![key, "counts for nothing".into(), "entry 28".into()],
            ),
        ] {
            s.fakes.keys.stands(&s.head(), standing);
            let args = [&["apply", "cache", "--component", COMPONENT], more].concat();
            let (code, printed) = s.run(&args);
            assert_eq!(code, render::REFUSED, "{printed}");
            for named in said {
                assert!(printed.contains(&named), "{named} is not in {printed}");
            }
        }
        assert_eq!(s.ops(), vec![], "the target was asked");
    }

    // Requirement: Apply asks at a terminal before it puts a version live

    impl Scratch {
        /// `args` asked before a person at a terminal who types `answers`,
        /// one to each question: the exit code, what it printed, and how
        /// many questions were answered.
        fn run_before(&self, args: &[&str], answers: &[&str]) -> (i32, String, usize) {
            self.run_before_over(self.binding(), args, answers)
        }

        /// The same over `binding`.
        fn run_before_over(
            &self,
            binding: Binding,
            args: &[&str],
            answers: &[&str],
        ) -> (i32, String, usize) {
            let mut cli = parsed(args).expect("the arguments parse");
            cli.take_params(&self.repo).expect("the file is read");
            let crate::Command::Apply(args) = &cli.command else {
                panic!("no apply: {args:?}")
            };
            let _git = crate::profiles::landing::checkout::git();
            let mut answered = 0;
            let mut typed = || {
                let answer = answers.get(answered).map(|a| format!("{a}\n"));
                answered += 1;
                answer
            };
            let mut out = Vec::new();
            let code = run_before(args, &Ok(binding), &self.repo, &mut out, Some(&mut typed));
            (code, String::from_utf8(out).unwrap(), answered)
        }

        /// The landing's remote answers once more, and then no longer.
        fn cut_off(&self) {
            timber_seams::Landing::newest(&self.fakes.landing).unwrap();
            self.fakes.landing.unreachable("ssh: no route to host");
        }

        /// Whether the target was asked to apply.
        fn handed(&self) -> bool {
            self.ops().contains(&TargetOp::Apply)
        }
    }

    const QUESTION: &str = "Put v0.4.0 live? [y/N] ";

    #[test]
    fn a_yes_at_the_terminal_puts_the_version_live_after_what_it_changes() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let tables = "[installations.swancloud-srv.cache]\nchannel = \"beta\"\n";
        s.fakes.policy.writes_at(&s.head, tables, tables);
        let (code, printed, answered) = s.run_before(&["apply", "cache"], &["y"]);
        assert_eq!((code, answered), (render::OK, 1), "{printed}");
        let (shown, after) = printed.split_once(QUESTION).expect("the question");
        assert!(shown.starts_with("swancloud-srv.cache   "), "{printed}");
        assert!(shown.contains("built by"), "{printed}");
        assert!(
            shown.ends_with(
                "timber.toml\n  [installations.swancloud-srv.cache]\n  channel = \"beta\"\n"
            ),
            "{printed}"
        );
        assert!(after.contains(") applied\n"), "{printed}");
        assert!(s.handed());
    }

    #[test]
    fn a_no_at_the_terminal_changes_nothing_and_exits_as_a_refusal() {
        for answers in [&["n"][..], &[""], &[]] {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            let (code, printed, _) = s.run_before(&["apply", "cache"], answers);
            assert_eq!(code, render::REFUSED, "{printed}");
            assert!(
                printed.ends_with("v0.4.0 was not put live, and nothing changed\ndrive local\n"),
                "{printed}"
            );
            assert!(!s.handed(), "{printed}");
            assert_eq!(s.reports_on(&s.second), []);
        }
    }

    #[test]
    fn yes_shows_the_same_lines_and_asks_nothing() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let (code, printed, answered) = s.run_before(&["apply", "cache", "--yes"], &[]);
        assert_eq!((code, answered), (render::OK, 0), "{printed}");
        assert!(printed.starts_with("swancloud-srv.cache   "), "{printed}");
        assert!(!printed.contains("[y/N]"), "{printed}");
        assert!(s.handed());
    }

    // Requirement: A person may apply by the policy as last read

    /// The person sees the remote's words and as of when the policy is, and
    /// their yes puts the version live; the answer says the same.
    #[test]
    fn a_yes_typed_while_the_remote_does_not_answer_puts_the_version_live() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.cut_off();
        let (code, printed, answered) = s.run_before(&["apply", "cache"], &["y"]);
        assert_eq!((code, answered), (render::OK, 1), "{printed}");
        let (shown, after) = printed.split_once(QUESTION).expect("the question");
        let policy = format!("The policy and its roots are from {}, read ", s.head);
        for part in [shown, after] {
            assert!(part.contains("ssh: no route to host\n"), "{printed}");
            assert!(part.contains(&policy), "{printed}");
            assert!(
                part.contains(". A newer one may have merged.\n"),
                "{printed}"
            );
        }
        assert!(after.contains(") applied\n"), "{printed}");
        assert!(s.handed());
    }

    /// A newer landing may hold what this one lacks, so a refusal and an
    /// absence say that the remote is away, and as of when the policy is.
    #[test]
    fn an_apply_by_the_policy_as_last_read_that_ends_badly_says_so() {
        for (installation, exit) in [("cache", render::REFUSED), ("preview", render::ABSENT)] {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            s.fakes.policy.require(
                Audience::Channel(of("beta")),
                requiring(&[(ClaimKind::Rebuild, "box")]),
            );
            let (code, printed, _) = s.run_before(&["apply", installation], &[]);
            assert_eq!(code, exit, "{printed}");
            assert!(!printed.contains("warning:"), "{printed}");

            s.cut_off();
            let again = ["apply", installation, "--again"];
            let (code, printed, answered) = s.run_before(&again, &[]);
            assert_eq!((code, answered), (exit, 0), "{printed}");
            let at = render::utc(timber_fakes::NOW);
            for line in [
                "warning: ssh: no route to host\n".to_string(),
                format!(
                    "warning: The policy and its roots are from {}, read {at}. A newer one may \
                     have merged.\n",
                    s.head
                ),
            ] {
                assert!(printed.contains(&line), "{line} is not in {printed}");
            }
            assert!(!s.handed(), "{printed}");
        }
    }

    /// Nobody typed a yes to the policy as last read, so nothing is put live.
    #[test]
    fn no_apply_without_a_typed_yes_goes_on_while_the_remote_does_not_answer() {
        for (args, person) in [
            (&["apply", "cache"][..], false),
            (&["apply", "cache", "--yes"], false),
            (&["apply", "cache", "--yes"], true),
            (&["apply", "cache", "--json"], true),
        ] {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            s.cut_off();
            let (code, printed) = match person {
                true => {
                    let (code, printed, answered) = s.run_before(args, &["y"]);
                    assert_eq!(answered, 0, "{args:?}: {printed}");
                    (code, printed)
                }
                false => s.run(args),
            };
            assert_eq!(code, render::UNREADABLE, "{args:?}: {printed}");
            for words in ["ssh: no route to host", "nothing is applied"] {
                assert!(printed.contains(words), "{args:?}: {printed}");
            }
            assert!(!s.handed(), "{args:?}: {printed}");
        }
    }

    /// With `--json` at a terminal, and with no terminal, an apply prints
    /// what it did before it could ask, with `--yes` and without.
    #[test]
    fn json_or_no_terminal_shows_and_asks_nothing() {
        for yes in [&[][..], &["--yes"]] {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            let args = [&["apply", "cache", "--json"][..], yes].concat();
            let (code, printed, answered) = s.run_before(&args, &[]);
            assert_eq!((code, answered), (render::OK, 0), "{printed}");
            let printed: Value = serde_json::from_str(&printed).expect("one JSON document");
            assert_eq!(printed["value"]["applied"], true);

            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            let (code, printed) = s.run(&[&["apply", "cache"][..], yes].concat());
            assert_eq!(code, render::OK, "{printed}");
            assert!(
                printed.starts_with("cache of swancloud-srv follows beta"),
                "{printed}"
            );
        }
    }

    #[test]
    fn a_refusal_at_the_terminal_asks_nothing() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.fakes.policy.require(
            Audience::Channel(of("beta")),
            requiring(&[(ClaimKind::Rebuild, "box")]),
        );
        let (code, printed, answered) = s.run_before(&["apply", "cache"], &["y"]);
        assert_eq!((code, answered), (render::REFUSED, 0), "{printed}");
        assert!(!printed.contains("[y/N]"), "{printed}");
        assert!(!s.handed());
    }

    // Requirement: Apply reads its arguments from a file, and gives back the
    // start that the file names

    const START: &str = "019b2f1e-7c40-7a11-9e2d-3f4a5b6c7d8e";

    impl Scratch {
        /// `held` written beside the repository; the file's path.
        fn params_file(&self, held: &Value) -> String {
            let file = self.dir.path().join("p.json");
            fs::write(&file, held.to_string()).unwrap();
            file.display().to_string()
        }

        /// The file of a launch that puts `installation` live.
        fn launch(&self, installation: &str) -> String {
            self.params_file(&json!({
                "drive": "d1",
                "component": COMPONENT,
                "installation": installation,
                "start": START,
            }))
        }
    }

    #[test]
    fn params_put_live_what_the_typed_arguments_do_and_give_the_start_back() {
        let typed = Scratch::new();
        typed.declares("cache", "beta", "fake", json!({}));
        let (code, by_words) = typed.run(&["apply", "cache", "--component", COMPONENT]);
        assert_eq!(code, render::OK, "{by_words}");

        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.starts("cache");
        let (code, by_file) = s.run(&["apply", "--params", &s.launch("cache")]);
        assert_eq!(code, render::OK, "{by_file}");
        let line = s.start_line();
        assert!(line.starts_with(&format!("start {START}, run ")), "{line}");
        assert!(by_file.contains(&line), "{by_file}");
        assert_eq!(by_file.replace(&line, &typed.start_line()), by_words);
        assert_eq!(s.recorded(), ["begin", "end"]);
        assert_eq!(s.ops(), typed.ops());
    }

    /// The file names no branch, and the repository has no `main`: the apply goes by
    /// the branch that its remote names as the default one.
    #[test]
    fn params_go_by_the_repositorys_own_default_branch() {
        let s = Scratch::whose_default_is("trunk");
        s.declares("cache", "beta", "fake", json!({}));
        s.fakes.drive_store.place_event(timber_seams::StoreEvent {
            name: "v1.Declared".into(),
            args: json!({
                "repository": "acme/app", "branch": "trunk", "revision": s.head,
                "installations": [
                    { "component": COMPONENT, "installation": "cache", "channel": "beta" },
                ],
                "channels": [],
            }),
            skippable: false,
        });
        s.starts("cache");
        let (code, printed) = s.run(&["apply", "--params", &s.launch("cache")]);
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(s.recorded(), ["begin", "end"]);
        assert!(s.handed(), "{printed}");
    }

    /// A version put live, a start that ended already, and one refused.
    #[test]
    fn params_give_the_start_back_in_the_json_of_each_answer() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.starts("cache");
        let args = ["apply", "--yes", "--json", "--params", &s.launch("cache")];
        for applied in [true, false] {
            let (code, printed) = s.run(&args);
            assert_eq!(code, render::OK, "{printed}");
            let printed: Value = serde_json::from_str(&printed).expect("one JSON document");
            assert_eq!(printed["start"], START, "{printed}");
            assert_eq!(printed.get("run").is_some(), applied, "{printed}");
            if applied {
                assert_eq!(printed["value"]["applied"], true, "{printed}");
            } else {
                let nothing = printed["nothing"].as_str().unwrap_or_default();
                assert!(nothing.contains("ended converged"), "{printed}");
            }
        }
        let (_, printed) = s.run(&["apply", "cache", "--json"]);
        let printed: Value = serde_json::from_str(&printed).expect("one JSON document");
        assert_eq!(printed.get("start"), None, "{printed}");

        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.starts("cache");
        let args = ["apply", "--yes", "--json", "--params", &s.launch("cache")];
        s.fakes.policy.require(
            Audience::Channel(of("beta")),
            requiring(&[(ClaimKind::Rebuild, "box")]),
        );
        let (code, printed) = s.run(&args);
        assert_eq!(code, render::REFUSED, "{printed}");
        let printed: Value = serde_json::from_str(&printed).expect("one JSON document");
        assert_eq!(printed["start"], START, "{printed}");
    }

    /// A file is no yes: at a terminal the question stands, and a no gives the
    /// start back too.
    #[test]
    fn params_without_yes_ask_at_a_terminal() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.starts("cache");
        let file = s.launch("cache");
        let (code, printed, answered) = s.run_before(&["apply", "--params", &file], &["n"]);
        assert_eq!((code, answered), (render::REFUSED, 1), "{printed}");
        assert!(printed.contains(QUESTION), "{printed}");
        let line = format!("start {START}: {}, try 1\n", s.second);
        assert!(printed.contains(&line), "{printed}");
        assert!(!s.handed(), "{printed}");
        assert_eq!(s.recorded(), [""; 0]);

        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.starts("cache");
        let file = s.launch("cache");
        let args = ["apply", "--yes", "--params", &file];
        let (code, printed, answered) = s.run_before(&args, &[]);
        assert_eq!((code, answered), (render::OK, 0), "{printed}");
        assert!(s.handed(), "{printed}");
    }

    // Requirement: The alchemy adapter's deploy asks in a terminal and is given
    // yes in a job

    /// `live`, a stage of an Alchemy program.
    fn stage() -> Scratch {
        let s = Scratch::new();
        s.declares("live", "beta", "alchemy", json!({ "stage": "production" }));
        fs::write(s.repo.join("bun.lock"), "{}\n").unwrap();
        s
    }

    /// A stand-in `bun` whose Alchemy keeps what a deploy of the stage puts there.
    fn alchemy() -> StandIn {
        let kept = RefCell::new(None::<String>);
        StandIn::new("bun", move |call: &Call| {
            let args = call.args_text();
            let asked = args.iter().skip_while(|arg| *arg != "alchemy").skip(1);
            let asked: Vec<&str> = asked.map(String::as_str).collect();
            Ok(match asked[..] {
                ["deploy", ..] => {
                    let index = call.var("TIMBER_INDEX").expect("the version's index");
                    *kept.borrow_mut() = Some(index.to_string_lossy().into_owned());
                    Ran::exited(0, "", "")
                }
                ["state", "read", ..] => match &*kept.borrow() {
                    Some(index) => {
                        let read = json!({ "timber": { "index": index, "at": CONVERGED } });
                        Ran::exited(0, read.to_string(), "")
                    }
                    None => Ran::exited(0, "null\n", ""),
                },
                ["state", "list", stage, ..] => {
                    Ran::exited(1, "", format!("{stage}: path does not exist\n"))
                }
                _ => Ran::exited(0, "", ""),
            })
        })
    }

    /// Whether the one deploy that `bun` ran was given `--yes`, and whether it had
    /// the terminal.
    fn deployed(bun: &StandIn) -> (bool, bool) {
        let mut calls = bun.calls();
        calls.retain(|call| call.args_text().iter().any(|arg| arg == "deploy"));
        let [deploy] = <[Call; 1]>::try_from(calls).expect("one deploy");
        let yes = deploy.args_text().iter().any(|arg| arg == "--yes");
        (yes, deploy.terminal)
    }

    /// Each run is in a terminal, and timber's own question stands beside a file
    /// with no `--yes`.
    #[test]
    fn alchemy_asks_nobody_where_the_run_carries_its_yes() {
        let runs: [(&[&str], bool, &[&str]); 4] = [
            (&["--yes"], true, &[]),
            (&[], true, &["y"]),
            (&["--json"], true, &[]),
            (&["live", "--yes"], false, &[]),
        ];
        for (words, by_file, answers) in runs {
            let s = stage();
            let bun = alchemy();
            let file = s.launch("live");
            let mut args = vec!["apply"];
            args.extend(words);
            if by_file {
                s.starts("live");
                args.extend(["--params", &file]);
            }
            let binding = s.binding_of_targets();
            let (code, printed, answered) =
                at_terminal(|| s.run_before_over(binding, &args, answers));
            assert_eq!(
                (code, answered),
                (render::OK, answers.len()),
                "{args:?}: {printed}"
            );
            assert_eq!(deployed(&bun), (true, false), "{args:?}");
        }
    }

    #[test]
    fn alchemy_asks_a_person_at_a_terminal_who_gave_no_yes() {
        let s = stage();
        let bun = alchemy();
        let binding = s.binding_of_targets();
        let (code, printed, answered) =
            at_terminal(|| s.run_before_over(binding, &["apply", "live"], &["y"]));
        assert_eq!((code, answered), (render::OK, 1), "{printed}");
        assert_eq!(deployed(&bun), (false, true));
    }

    /// A job asks nobody, also where its stdin is a terminal.
    #[test]
    fn alchemy_asks_nobody_in_a_job() {
        let s = stage();
        s.starts("live");
        let bun = alchemy();
        let binding = Ok(s.binding_of_targets());
        let args = ["apply", "live", "--start", START];
        let (code, printed) = at_terminal(|| in_a_job(|| s.run_over(&binding, &args)));
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(deployed(&bun), (true, false));
    }

    #[test]
    fn params_that_cannot_be_read_name_each_key_and_apply_nothing() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let secret = "cf-token-1a2b3c";
        for (held, named) in [
            (
                json!({ "component": COMPONENT, "installation": "cache" }),
                &["drive is missing", "start is missing"][..],
            ),
            (
                json!({
                    "drive": "d1", "component": COMPONENT, "installation": "cache",
                    "start": START, "credentials": { "CLOUDFLARE_API_TOKEN": secret },
                }),
                &["credentials is not a key"],
            ),
        ] {
            let file = s.params_file(&held);
            let (code, printed) = s.run(&["apply", "--params", &file, "--json"]);
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert!(!printed.contains(secret), "{printed}");
            let printed: Value = serde_json::from_str(&printed).expect("one JSON document");
            let error = printed["error"].to_string();
            for named in [&[file.as_str()], named].concat() {
                assert!(error.contains(named), "no {named} in {printed}");
            }
        }
        assert!(s.target.calls().is_empty(), "the target was asked");
        assert_eq!(s.reports_on(&s.second), []);
    }

    #[test]
    fn params_beside_another_argument_or_with_no_installation_are_refused() {
        for (args, named) in [
            (&["apply"][..], &["INSTALLATION"][..]),
            (
                &["apply", "live", "--params", "p.json"],
                &["--params", "INSTALLATION"],
            ),
            (
                &["apply", "--params", "p.json", "--component", "site"],
                &["--params", "--component"],
            ),
            (
                &["apply", "--params", "p.json", "--branch", "main"],
                &["--params", "--branch"],
            ),
            (
                &["apply", "--params", "p.json", "--drive", "d1"],
                &["--params", "--drive"],
            ),
            (
                &["apply", "--params", "p.json", "--start", START],
                &["--params", "--start"],
            ),
            (
                &["apply", "--params", "p.json", "--again"],
                &["--params", "--again"],
            ),
            (
                &["apply", "live", "--again", "--start", START],
                &["--again", "--start"],
            ),
            (&["apply", "live", "--start", "19"], &["19", "--start"]),
        ] {
            let refused = parsed(args).expect_err("the arguments were taken");
            assert_eq!(refused.exit_code(), 2, "{args:?}: {refused}");
            let words = refused.to_string();
            for named in named {
                assert!(words.contains(named), "no {named} in {words}");
            }
        }
    }

    /// The store takes no begin: the answer names the start that this computer
    /// wrote, in the text and in the JSON, and no run.
    #[test]
    fn an_apply_that_fails_after_its_start_names_it() {
        for json in [false, true] {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            s.fakes.drive_store.fault_recording(
                timber_fakes::Recording::Begin,
                Fault::Unreadable("disk full".into()),
                Times::Once,
            );
            let more: &[&str] = if json { &["--json"] } else { &[] };
            let (code, printed) = s.run(&[&["apply", "cache"], more].concat());
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert!(printed.contains("disk full"), "{printed}");
            let records = s.fakes.drive_store.applies_recorded();
            let [ApplyRecord::Start(start)] = records.as_slice() else {
                panic!("recorded {records:?}")
            };
            if json {
                let printed: Value = serde_json::from_str(&printed).expect("one JSON document");
                assert_eq!(printed["start"], start.id.as_str(), "{printed}");
                assert!(printed.get("run").is_none(), "{printed}");
            } else {
                let line = format!("start {}: {}, try 1\n", start.id, s.second);
                assert!(printed.contains(&line), "{printed}");
            }
        }
    }

    // Requirement: A job applies only under the start that it is given

    /// Nothing is read, recorded or handed: the start is absent, and the answer
    /// says what to update. An ask there is refused.
    /// A person whose terminal waits on the record alone is told that the
    /// version is live, and what Ctrl-C leaves.
    #[test]
    fn an_end_that_is_tried_again_says_what_is_live_and_what_ctrl_c_leaves() {
        let source = Source::new(Seam::DriveStore, "drive");
        let not = SeamError::unreadable(&source, "the end", Some("disk full".into()));
        let live = Reached::Live("0.4.0 on live of site".into());
        let said = not_recorded_yet(&live, &not);
        assert!(said.starts_with("0.4.0 on live of site is live"), "{said}");
        assert!(
            said.contains("Ctrl-C") && said.contains("disk full"),
            "{said}"
        );
        assert!(!not_recorded_yet(&Reached::Nothing, &not).contains("is live"));
    }

    // Requirement: A recorded report whose copy the store does not take is a success

    /// The registry's words for an upload that it takes from no such job.
    const NO_UPLOAD: &str = "403: only a job of a push may upload here";

    /// The registry's words while it does not answer.
    const SILENT: &str = "503: the registry did not answer";

    /// The version's registry refuses each upload, or is silent: the drive's store holds the
    /// report and the run's end, so the deploy is a success, in a job and on a
    /// computer, and each later apply of it too.
    #[test]
    fn a_deploy_whose_registry_takes_no_report_is_a_success_once_the_report_is_recorded() {
        let refused = (
            Fault::Refused(NO_UPLOAD.into()),
            NO_UPLOAD,
            "refused",
            "    its copy beside the version was refused, and the drive's store holds it:",
        );
        let silent = (
            Fault::Unreadable(SILENT.into()),
            SILENT,
            "unreadable",
            "    its copy beside the version is not made, and the drive's store holds it:",
        );
        let each = [true, false].map(|job| [(job, refused.clone()), (job, silent.clone())]);
        for (job, (fault, words, kind, line)) in each.into_iter().flatten() {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            let store = &s.fakes.store;
            store.fault(timber_fakes::StoreOp::Attach, fault, Times::UntilHealed);
            let (code, printed) = if job {
                s.starts("cache");
                in_a_job(|| s.run(&["apply", "cache", "--start", START]))
            } else {
                s.run(&["apply", "cache"])
            };
            assert_eq!(code, render::OK, "in a job {job}: {printed}");
            assert_eq!(s.recorded().last(), Some(&"end"));
            let recorded = s.fakes.drive_store.reports_recorded();
            let [kept] = <[_; 1]>::try_from(recorded).unwrap();
            let claim = kept.envelope.digest();
            assert!(
                printed.contains(&format!("  report: {claim}\n")),
                "{printed}"
            );
            assert!(printed.lines().any(|l| l == line), "{printed}");
            assert!(printed.contains(words), "{printed}");
            // A silent registry may answer later, so the answer names the
            // command that the end of this test makes the copy with.
            let way = format!(
                "    the copy is made only when 0.4.0 is applied again, which timber \
                 does not start by itself: while beta names 0.4.0, run `timber apply cache \
                 --component {COMPONENT}` at a computer"
            );
            let told = printed.lines().any(|l| l == way);
            assert_eq!(told, kind == "unreadable", "{printed}");
            assert_eq!(s.reports_on(&s.second), []);

            // It runs already, and is put there once more: each a success, and
            // the run's end is no refusal.
            for more in [&[][..], &["--again"]] {
                let args = [&["apply", "cache", "--json"], more].concat();
                let (code, printed) = s.run(&args);
                assert_eq!(code, render::OK, "{more:?}: {printed}");
                let printed: Value = serde_json::from_str(&printed).unwrap();
                let value = &printed["value"];
                assert_eq!(value["report"]["answer"], "ok", "{printed}");
                let not = &value["unattached"]["error"];
                assert_eq!(not["kind"], kind, "{printed}");
                assert!(not.to_string().contains(words), "{printed}");
            }
            for record in s.fakes.drive_store.applies_recorded() {
                if let ApplyRecord::End { end, .. } = record {
                    let converged =
                        matches!(end.answer, timber_seams::ApplyAnswer::Converged { .. });
                    assert!(converged, "{end:?}");
                }
            }

            // Once the registry takes it, the report is beside the version, and
            // nothing more is said of it.
            store.heal(timber_fakes::StoreOp::Attach);
            let (code, printed) = s.run(&["apply", "cache", "--component", COMPONENT]);
            assert_eq!(code, render::OK, "{printed}");
            assert!(!printed.contains("its copy"), "{printed}");
            let newest = s.fakes.drive_store.reports_recorded();
            let newest = newest.last().unwrap().envelope.digest();
            assert!(s.reports_on(&s.second).contains(&newest));
        }
    }

    /// A report that nothing recorded fails the command, whether the registry
    /// refuses its copy or is silent.
    #[test]
    fn a_deploy_whose_report_is_recorded_nowhere_fails() {
        for copy in [
            Fault::Refused(NO_UPLOAD.into()),
            Fault::Unreadable(SILENT.into()),
        ] {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            let attach = timber_fakes::StoreOp::Attach;
            s.fakes.store.fault(attach, copy, Times::UntilHealed);
            // A run's report is one record with its end.
            let end = timber_fakes::Recording::End;
            let refused = Fault::Refused("read-only".into());
            let store = &s.fakes.drive_store;
            store.fault_recording(end, refused, Times::UntilHealed);
            let (code, printed) = s.run(&["apply", "cache"]);
            assert_eq!(code, render::REFUSED, "{printed}");
            assert_eq!(s.fakes.drive_store.reports_recorded().len(), 0);
        }
    }

    /// The registry refuses the copy and the cloud never takes the run's end: the
    /// job fails for the end, whatever became of the copy.
    #[test]
    fn a_job_whose_end_is_lost_fails_though_its_report_is_recorded() {
        let gone: Fails = |store| store.cloud_away(NO_NET);
        let went = away_with(true, &[], (Duration::ZERO, gone), vec![], |s| {
            let fault = Fault::Refused(NO_UPLOAD.into());
            let attach = timber_fakes::StoreOp::Attach;
            s.fakes.store.fault(attach, fault, Times::UntilHealed);
        });
        assert_eq!(went.code, render::NO_END, "{}", went.printed);
        assert!(went.printed.contains(NO_UPLOAD), "{}", went.printed);
        let last = &went.last;
        assert!(last.contains("timber's page does not know"), "{last}");
    }

    // Requirement: A job hands over its run's end until 50 minutes after its begin

    /// What the cloud's sync says while the net is gone.
    const NO_NET: &str = "the drive's service did not answer";

    /// A deploy of `cache` whose cloud goes away as the target is handed the
    /// version.
    struct Away {
        /// The last line of standard error.
        last: String,
        scratch: Scratch,
        code: i32,
        printed: String,
        /// How long it took by the test's clock.
        took: Duration,
        said: Vec<(Duration, String)>,
    }

    fn sync_of(token_refusal: Option<&str>) -> timber_seams::StoreSync {
        timber_seams::StoreSync::Cloud(timber_seams::CloudSync {
            connected: token_refusal.is_none(),
            waiting: 0,
            last_error: None,
            token_refusal: token_refusal.map(str::to_string),
            push_refusal: None,
        })
    }

    type Fails = fn(&timber_fakes::FakeDriveStore);

    /// The cloud goes away.
    const NET_GONE: Fails = |store| store.cloud_away(NO_NET);

    /// The store takes no end.
    const DISK_FULL: Fails = |store| {
        let fault = Fault::Unreadable("disk full".into());
        store.fault_recording(timber_fakes::Recording::End, fault, Times::UntilHealed);
    };

    /// `timber apply cache` with `more`, in a job or not, whose deploy takes the time
    /// given and whose store fails so meanwhile, each of `then` happening
    /// at its time after the cloud went away.
    fn away(
        job: bool,
        more: &[&str],
        fails: (Duration, Fails),
        then: Vec<(Duration, fn(&timber_fakes::FakeDriveStore))>,
    ) -> Away {
        away_with(job, more, fails, then, |_| {})
    }

    /// [`away`], over a scratch that `also` changes before the command runs.
    fn away_with(
        job: bool,
        more: &[&str],
        (deploys, goes): (Duration, Fails),
        then: Vec<(Duration, fn(&timber_fakes::FakeDriveStore))>,
        also: fn(&Scratch),
    ) -> Away {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        also(&s);
        let store = s.fakes.drive_store.clone();
        store.set_sync(sync_of(None));
        let mut args = vec!["apply", "cache"];
        if job {
            s.starts("cache");
            args.extend(["--start", START]);
        }
        args.extend(more);
        NOW.set(Duration::ZERO);
        SAID.take();
        AT.take();
        let happens = then.into_iter().map(|(at, does)| {
            let store = store.clone();
            (at, Box::new(move || does(&store)) as Happens)
        });
        AT.set(happens.collect());
        // The run asks for its hour once its begin counts, just before the target
        // is handed the version.
        let held = store.clone();
        READ.set(Some(Box::new(move || {
            if let Some(ApplyRecord::Begin(_)) = held.applies_recorded().last() {
                NOW.set(NOW.get().max(deploys));
                goes(&held);
            }
        })));
        let (code, printed) = match job {
            true => in_a_job(|| s.run(&args)),
            false => s.run(&args),
        };
        READ.take();
        let said = SAID.take();
        Away {
            code,
            printed,
            took: NOW.get(),
            last: said
                .last()
                .map_or_else(String::new, |(_, words)| words.clone()),
            said,
            scratch: s,
        }
    }

    const MINUTE: Duration = Duration::from_secs(60);

    /// The net is gone for ten minutes: the job says each minute what it waits
    /// for, hands the end over and is a success.
    #[test]
    fn a_job_hands_over_its_end_once_the_net_is_back_after_ten_minutes() {
        let went = away(
            true,
            &[],
            (Duration::ZERO, NET_GONE),
            vec![(10 * MINUTE, |store| store.cloud_back())],
        );
        assert_eq!(went.code, render::OK, "{}", went.printed);
        assert!(!went.printed.contains("not recorded"), "{}", went.printed);
        let (took, said) = (went.took, &went.said);
        assert!(took >= 10 * MINUTE && took <= 11 * MINUTE, "{took:?}");
        assert!((9..=10).contains(&said.len()), "{said:?}");
        for pair in said.windows(2) {
            assert_eq!(pair[1].0 - pair[0].0, MINUTE, "{said:?}");
        }
        for (_, words) in said {
            for part in [
                "on cache of swancloud-srv was deployed",
                NO_NET,
                "50 minutes",
            ] {
                assert!(words.contains(part), "no {part} in {words}");
            }
        }
    }

    /// The net is gone for longer than the run's hour: the job stops ten minutes
    /// before the hour and fails, and its log says what was deployed and that no page knows it.
    #[test]
    fn a_job_whose_end_the_cloud_never_took_fails_before_the_hour() {
        for more in [&[][..], &["--json"]] {
            let went = away(true, more, (Duration::ZERO, NET_GONE), vec![]);
            assert_eq!(went.code, render::NO_END, "{}", went.printed);
            assert_eq!(went.took, 50 * MINUTE);
            let words = &went.last;
            assert!(
                !went.printed.contains("goes with the job"),
                "{}",
                went.printed
            );
            for part in [
                "on cache of swancloud-srv was deployed, and the installation may show it already",
                "timber's page does not know",
                "goes with the job",
                "tried for 50 minutes",
                NO_NET,
                "Look at what the installation shows",
                "`timber apply cache --again` at a computer",
            ] {
                assert!(words.contains(part), "no {part} in {words}");
            }
            if let ["--json"] = more {
                let answer: Value = serde_json::from_str(&went.printed).unwrap();
                assert_eq!(answer["answer"], "ok", "{answer}");
                assert_eq!(answer["waiting"], NO_NET, "{answer}");
            }
            // The version stays where it is, and its report beside it.
            let s = &went.scratch;
            assert!(s.ops().contains(&TargetOp::Apply));
            assert_eq!(s.reports_on(&s.second).len(), 1);
        }
    }

    /// A deploy of 55 minutes ends after the 50 and still has its 30 seconds, whether
    /// the cloud does not take its end or the store can't hold it.
    #[test]
    fn a_job_whose_deploy_took_55_minutes_still_tries_for_30_seconds() {
        for (fails, said) in [(NET_GONE, NO_NET), (DISK_FULL, "disk full")] {
            let went = away(true, &[], (55 * MINUTE, fails), vec![]);
            assert_eq!(went.code, render::NO_END, "{}", went.printed);
            let tried = went.took - 55 * MINUTE;
            assert!(tried >= TRIES_FOR && tried < MINUTE, "{said}: {tried:?}");
            for part in ["tried for 30 seconds", said] {
                assert!(went.last.contains(part), "{}", went.last);
            }
        }
        let back: Fails = |store| store.cloud_back();
        let then = vec![(55 * MINUTE + Duration::from_secs(20), back)];
        let went = away(true, &[], (55 * MINUTE, NET_GONE), then);
        assert_eq!(went.code, render::OK, "{}", went.printed);
    }

    /// The token lapsed and the cloud refuses the next one: the sync asks for none
    /// for an hour, so the job fails at once with the cloud's words.
    #[test]
    fn a_job_whose_lapsed_token_is_refused_fails_with_the_clouds_words() {
        let refused: fn(&timber_fakes::FakeDriveStore) = |store| {
            store.set_sync(sync_of(Some(
                "404 `store`: No drive holds this repository.",
            )))
        };
        let went = away(
            true,
            &[],
            (Duration::ZERO, NET_GONE),
            vec![(5 * MINUTE, refused)],
        );
        assert_eq!(went.code, render::NO_END, "{}", went.printed);
        assert!(went.took < 6 * MINUTE, "{:?}", went.took);
        // The cloud's words end a sentence, which goes on with one full stop.
        for part in ["was deployed", "No drive holds this repository. Look at"] {
            assert!(went.last.contains(part), "{}", went.last);
        }
    }

    /// The cloud refuses the push: another try brings nothing, so the job fails at
    /// once with the cloud's reason.
    #[test]
    fn a_job_whose_push_the_cloud_refuses_fails_with_its_reason() {
        let refused: fn(&timber_fakes::FakeDriveStore) = |store| {
            store.set_sync(timber_seams::StoreSync::Cloud(timber_seams::CloudSync {
                connected: true,
                waiting: 1,
                last_error: None,
                token_refusal: None,
                push_refusal: Some(timber_seams::PushRefusal {
                    event: "v1.ApplyFinished".into(),
                    reason: "its schema is not known here".into(),
                    since: MOMENT,
                }),
            }))
        };
        let went = away(
            true,
            &[],
            (Duration::ZERO, NET_GONE),
            vec![(5 * MINUTE, refused)],
        );
        assert_eq!(went.code, render::NO_END, "{}", went.printed);
        assert!(went.took < 6 * MINUTE, "{:?}", went.took);
        for part in [
            "was deployed",
            "refused the push of v1.ApplyFinished",
            "its schema is not known here",
        ] {
            assert!(went.last.contains(part), "no {part} in {}", went.last);
        }
    }

    /// A store that takes the end at the third try holds it once, and the job is a
    /// success.
    #[test]
    fn a_job_whose_end_is_taken_at_the_third_try_succeeds() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        s.starts("cache");
        let store = s.fakes.drive_store.clone();
        let fault = Fault::Unreadable("disk full".into());
        store.fault_recording(timber_fakes::Recording::End, fault, Times::UntilHealed);
        NOW.set(Duration::ZERO);
        SAID.take();
        // The tries are at 0, 1 and 3 seconds.
        let heals = Box::new(move || store.heal_recording(timber_fakes::Recording::End)) as Happens;
        AT.set(vec![(Duration::from_secs(2), heals)]);
        let given = ["apply", "cache", "--start", START];
        let (code, printed) = in_a_job(|| s.run(&given));
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(s.recorded(), ["begin", "end"]);
        assert_eq!(NOW.get(), Duration::from_secs(3));
        let said = SAID.take();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].1.contains("disk full"), "{said:?}");
    }

    /// With no net after the deploy, the target can't be asked what runs or the
    /// report can't be signed: the job says what is known, and never that the deploy
    /// did not converge.
    #[test]
    fn a_job_that_could_not_confirm_its_deploy_says_what_is_known() {
        let (no_net, once) = (|| Fault::Unreadable(NO_NET.into()), Times::Once);
        type Faults<'a> = &'a dyn Fn(&Scratch);
        let cases: [(Faults<'_>, &str); 3] = [
            (
                &|s| s.target.fault(TargetOp::Report, no_net(), once),
                "0.4.0 on cache of swancloud-srv was deployed, and timber could not confirm that \
                 the installation runs it",
            ),
            (
                &|s| s.fakes.signer.fault(SignerOp::Sign, no_net(), once),
                "on cache of swancloud-srv was deployed, and the installation may show it already",
            ),
            (
                &|s| s.target.fault(TargetOp::Apply, no_net(), once),
                "The deploy of 0.4.0 on cache of swancloud-srv began, and timber could not \
                 confirm how it ended",
            ),
        ];
        for (faults, known) in cases {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            s.starts("cache");
            DISK_FULL(&s.fakes.drive_store);
            faults(&s);
            NOW.set(Duration::ZERO);
            SAID.take();
            AT.take();
            let given = ["apply", "cache", "--start", START];
            let (code, printed) = in_a_job(|| s.run(&given));
            assert_eq!(code, render::NO_END, "{printed}");
            let said = SAID.take();
            let words = &said.last().unwrap().1;
            assert!(words.contains(known), "no {known} in {words}");
            assert!(words.contains("may show it already"), "{words}");
            for words in [&printed, words] {
                assert!(!words.contains("did not converge"), "{words}");
            }
        }
    }

    /// timber's action shows the last line of standard error as why the job failed, so
    /// what else timber has to tell there comes before it.
    #[test]
    fn a_job_that_lost_its_end_says_so_after_all_else() {
        let source = Source::new(Seam::Landing, "sluice");
        let record = SeamError::unreadable(&source, "box:a.json", Some("no envelope".into()));
        for more in [&[][..], &["--json"]] {
            let s = Scratch::new();
            s.declares("cache", "beta", "fake", json!({}));
            s.starts("cache");
            s.fakes.landing.passes_over(record.clone());
            DISK_FULL(&s.fakes.drive_store);
            NOW.set(Duration::ZERO);
            SAID.take();
            AT.take();
            let given = [&["apply", "cache", "--start", START][..], more].concat();
            let (code, printed) = in_a_job(|| s.run(&given));
            assert_eq!(code, render::NO_END, "{printed}");
            let said = SAID.take();
            let [.., (_, before), (_, last)] = said.as_slice() else {
                panic!("said {said:?}")
            };
            assert!(before.contains("box:a.json"), "{before}");
            assert!(last.contains("timber's page does not know"), "{last}");
        }
    }

    /// A run that the target's own failure ends names the version that it was
    /// handed, and one that handed it none says that nothing was deployed.
    #[test]
    fn a_job_says_how_far_its_run_came() {
        let handed = Reached::Handed("0.4.0 on live of site".into());
        let words = not_handed_over(&handed, MINUTE, NO_NET, "timber apply live --again");
        assert!(words.contains("0.4.0 on live of site began"), "{words}");
        assert!(words.contains("may show it already"), "{words}");
        let words = not_handed_over(
            &Reached::Nothing,
            MINUTE,
            NO_NET,
            "timber apply live --again",
        );
        assert!(words.starts_with("Nothing was deployed."), "{words}");
    }

    /// A computer keeps its copy, so it waits 30 seconds and no longer, and the
    /// end goes up later.
    #[test]
    fn a_computer_waits_no_longer_for_the_cloud_than_half_a_minute() {
        let went = away(false, &[], (Duration::ZERO, NET_GONE), vec![]);
        assert_eq!(went.code, render::OK, "{}", went.printed);
        assert!(
            went.took <= Duration::from_millis(30_250),
            "{:?}",
            went.took
        );
        assert!(went.said.is_empty(), "{:?}", went.said);
        let waits = "waits on this computer";
        assert!(went.printed.contains(waits), "{}", went.printed);
    }

    #[test]
    fn an_apply_in_a_job_with_no_start_applies_nothing() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let (code, printed) = in_a_job(|| s.run(&["apply", "cache"]));
        assert_eq!(code, render::ABSENT, "{printed}");
        for said in ["--start", "action", "`timber init actions --force`"] {
            assert!(printed.contains(said), "no {said} in {printed}");
        }

        let (code, printed) = in_a_job(|| s.run(&["apply", "cache", "--json"]));
        assert_eq!(code, render::ABSENT, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed["error"]["kind"], "absent", "{printed}");
        for absent in ["value", "start", "run"] {
            assert!(printed.get(absent).is_none(), "{printed}");
        }

        let (code, printed) = in_a_job(|| s.run(&["apply", "cache", "--again"]));
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("`timber apply --again`"), "{printed}");
        assert_eq!(s.recorded(), [""; 0]);
        assert!(s.target.calls().is_empty(), "the target was asked");

        // The start that the dispatch gives is applied, once.
        s.starts("cache");
        let given = ["apply", "cache", "--start", START];
        let (code, printed) = in_a_job(|| s.run(&given));
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.contains(&s.start_line()), "{printed}");
        assert_eq!(s.recorded(), ["begin", "end"]);
        let (code, printed) = in_a_job(|| s.run(&given));
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.starts_with("nothing: "), "{printed}");
        assert_eq!(s.recorded(), ["begin", "end"]);
    }

    // Requirement: A job leaves a start to the computer that the policy names

    #[test]
    fn a_job_says_that_a_start_waits_for_a_computer_and_is_a_success() {
        let s = cache_applied_by(Some(timber_seams::AppliedBy::Kind("timber/apply".into())));
        s.starts("cache");
        let given = ["apply", "cache", "--start", START];
        let (code, printed) = in_a_job(|| s.run(&given));
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.starts_with("nothing: "), "{printed}");
        let (code, printed) = in_a_job(|| s.run(&[&given[..], &["--json"]].concat()));
        assert_eq!(code, render::OK, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        let why = printed["nothing"].as_str().unwrap();
        assert!(why.contains("the kind timber/apply"), "{why}");
        assert_eq!(
            (&printed["answer"], &printed["start"]),
            (&json!("ok"), &json!(START))
        );
        assert_eq!(s.recorded(), [""; 0]);
        assert!(s.target.calls().is_empty(), "the target was asked");

        let (code, printed) = s.run(&given);
        assert_eq!(code, render::OK, "{printed}");
        assert_eq!(s.recorded(), ["begin", "end"]);
    }

    // Requirement: Again asks for a deploy that did not converge

    #[test]
    fn again_asks_once_more_after_a_refusal() {
        let s = Scratch::new();
        s.declares("cache", "beta", "fake", json!({}));
        let (audience, beta) = (
            || Audience::Channel(of("beta")),
            "timber apply cache --again",
        );
        let rebuilt = requiring(&[(ClaimKind::Rebuild, "box")]);
        s.fakes.policy.require(audience(), rebuilt);
        assert_eq!(s.run(&["apply", "cache"]).0, render::REFUSED);
        let (code, printed) = s.run(&["apply", "cache"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("no rebuild") && printed.contains(beta));

        let (code, printed) = s.run(&["apply", "cache", "--again"]);
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("no rebuild"), "{printed}");
        let run = ["start", "begin", "end"];
        assert_eq!(s.recorded(), [&run[..], &["ask"], &run].concat());

        let built = requiring(&[(ClaimKind::Provenance, BUILDER)]);
        s.fakes.policy.require(audience(), built);
        let (code, printed) = s.run(&["apply", "cache", "--again"]);
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.contains(") applied\n"), "{printed}");
        let (code, printed) = s.run(&["apply", "cache", "--again"]);
        assert_eq!(code, render::OK, "{printed}");
        assert!(printed.contains("running it already"), "{printed}");
        assert_eq!(s.recorded().iter().filter(|r| **r == "ask").count(), 3);
    }

    // Requirement: An apply gets the same credentials whatever runs it

    /// The name by which the policy gives the site's token.
    const SITES: &str = "CLOUDFLARE_SITES";

    const TOKEN: &str = "cf-token-1a2b3c";

    /// What opens the place of the installation `live`, and its address.
    const SIGN_IN: &str = "s.9a8b7c";
    const PLACE: &str = "vault://b.acme.dev/swancloud-srv-live";

    /// timber's own binary, as the reader of credentials runs it.
    const READER: &str = "/bin/timber-under-test";

    /// The reader of the place [`PLACE`], which holds `token` as [`SITES`] and
    /// opens by [`SIGN_IN`] alone. A fingerprint is of the name and the value.
    fn place_holding(token: Option<&'static str>) -> StandIn {
        use base64::Engine as _;
        StandIn::new(READER, move |call: &Call| {
            let asked: Value = serde_json::from_slice(call.input.as_ref().unwrap()).unwrap();
            assert_eq!(asked["address"], PLACE);
            assert_eq!(asked["names"], json!([SITES]));
            let opened = call.var("TIMBER_SIGN_IN_ACCESS_TOKEN");
            assert_eq!(opened, Some(std::ffi::OsStr::new(SIGN_IN)));
            let answer = match token {
                Some(token) => json!({ "read": { SITES: {
                    "value": base64::engine::general_purpose::STANDARD.encode(token),
                    "fingerprint": fingerprint(token),
                } } }),
                None => json!({ "unread": {
                    "name": SITES, "place": PLACE, "said": "the store holds none",
                } }),
            };
            Ok(Ran::exited(0, answer.to_string(), ""))
        })
    }

    fn fingerprint(token: &str) -> String {
        Digest::of(format!("{SITES}\0{token}").as_bytes()).to_string()
    }

    /// What runs an apply: a job of GitHub Actions, by the variables that its
    /// written workflow gives, or a kind on a computer where a person ran
    /// `timber init`.
    #[derive(Clone, Copy, Debug)]
    enum Runs {
        Job,
        Kind,
    }

    /// A run of the target's tool, among what [`site_applied`] saw.
    const RAN: &str = "the target's tool ran";

    // Requirement: A job has each key masked before a program has it

    /// The mask is there before the target's tool runs for the first time. A
    /// computer asks for none.
    #[test]
    fn a_job_has_its_keys_masked_before_a_program_has_one() {
        for (runs, masks) in [(Runs::Job, &[TOKEN][..]), (Runs::Kind, &[])] {
            let seen = Seen::default();
            let (code, answer, ..) = site_seen(runs, Some(TOKEN), &seen, |_| None);
            assert_eq!(code, render::OK, "{runs:?}: {answer}");
            let seen = seen.lock().unwrap();
            let (before, after) = seen.split_at(masks.len());
            assert_eq!(before, masks, "{runs:?}");
            assert!(!after.is_empty() && after.iter().all(|line| line == RAN));
        }
    }

    /// Each mask that the job's action was asked for and each run of the target's
    /// tool, in order.
    type Seen = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

    /// [`site_seen`] by nobody.
    fn site_applied(
        runs: Runs,
        token: Option<&'static str>,
    ) -> (i32, Value, Vec<Option<String>>, Vec<Value>) {
        site_seen(runs, token, &Seen::default(), |_| None)
    }

    /// `live`, a site on Cloudflare whose token the policy names, applied as
    /// `runs` does over a place that holds `token`: the exit code, the answer,
    /// the token that each run of the target's tool was handed, the
    /// credentials that each signed report names. `seen` holds what it was asked to
    /// mask, with [`RAN`] for each run of that tool, which ends as `ends` answers
    /// where it answers.
    fn site_seen(
        runs: Runs,
        token: Option<&'static str>,
        seen: &Seen,
        ends: fn(&Call) -> Option<Ran>,
    ) -> (i32, Value, Vec<Option<String>>, Vec<Value>) {
        site_masked(runs, token, Some(seen), ends)
    }

    thread_local! {
        /// How each run of the newest [`site_masked`] ended.
        static ENDED: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    /// [`site_seen`], in a job whose action masks nothing where there is no `seen`.
    fn site_masked(
        runs: Runs,
        token: Option<&'static str>,
        seen: Option<&Seen>,
        ends: fn(&Call) -> Option<Ran>,
    ) -> (i32, Value, Vec<Option<String>>, Vec<Value>) {
        use crate::credentials::mask;
        use crate::credentials::secretspec::SecretSpec;
        use crate::credentials::sign_in::SignIns;
        use crate::profiles::setup::host::in_memory::InMemory;
        use crate::profiles::setup::kept::Kept;
        use crate::profiles::setup::{Hidden, Local as _, ADDRESS_VARIABLE};

        let s = Scratch::new();
        let settings = json!({
            "archive": COMPONENT,
            "credentials": { "CLOUDFLARE_API_TOKEN": SITES },
        });
        s.declares("live", "beta", "cloudflare_workers", settings);
        s.starts("live");
        let store = "vault://b.acme.dev/{installation}";
        let secrets = timber_seams::Secrets::new(store, vec!["access_token".into()]);
        s.fakes.policy.names_secrets(secrets.unwrap());
        let ran = seen.cloned().unwrap_or_default();
        let asked = seen.cloned();
        let (bun, _) = worker_that(&s, move |call| {
            ran.lock().unwrap().push(RAN.into());
            ends(call)
        });
        let _mkdir = StandIn::quiet("mkdir");
        let _tar = StandIn::quiet("tar");
        let _reader = place_holding(token);

        let mut binding = s.binding_of_targets();
        let file = s.launch("live");
        let (sign_ins, kept, args) = match runs {
            Runs::Job => {
                let given = |asked: &str| match asked {
                    "GITHUB_ACTIONS" => Some("true"),
                    ADDRESS_VARIABLE => Some(PLACE),
                    "TIMBER_SIGN_IN_ACCESS_TOKEN" => Some(SIGN_IN),
                    _ => None,
                };
                let held = move |asked: &str| {
                    given(asked).map(|value| timber_seams::Secret::new(value.as_bytes().to_vec()))
                };
                let no_host = || panic!("a job asked for weir's store");
                (
                    SignIns::Job(Box::new(held)),
                    Kept::of(move |asked| given(asked).map(Into::into), no_host),
                    vec!["apply", "live", "--start", START, "--json"],
                )
            }
            Runs::Kind => {
                let (store, root) = (InMemory::new(), s.dir.path().to_path_buf());
                let mark = format!("{COMPONENT}/live");
                let host = store.host(&root, "swancloud");
                host.keep_address(&mark, PLACE).unwrap();
                let sign_in = Hidden::new(SIGN_IN.as_bytes().to_vec());
                host.keep_sign_in(&mark, "access_token", &sign_in).unwrap();
                let this_host = move || Ok(store.host(&root, "swancloud"));
                (
                    SignIns::Host(Box::new(this_host.clone())),
                    Kept::of(|_| None, this_host),
                    vec!["apply", "--yes", "--params", &file, "--json"],
                )
            }
        };
        let masks = match asked {
            Some(asked) => mask::answering("masked\n", move |line| {
                asked.lock().unwrap().push(line.to_string());
            }),
            None => mask::Masks::bound(),
        };
        let keys = SecretSpec::new(READER, sign_ins).masking(masks);
        binding.seams.credentials = Box::new(keys);
        binding.seams.kept = Box::new(kept);

        let binding = Ok(binding);
        let (code, printed) = match runs {
            Runs::Job => in_a_job(|| s.run_over(&binding, &args)),
            Runs::Kind => s.run_over(&binding, &args),
        };
        let ended = s.fakes.drive_store.applies_recorded().into_iter();
        ENDED.set(
            ended
                .filter_map(|record| match record {
                    ApplyRecord::End { end, .. } => Some(match end.answer {
                        timber_seams::ApplyAnswer::Converged { .. } => "converged",
                        timber_seams::ApplyAnswer::Refused { .. } => "refused",
                        timber_seams::ApplyAnswer::Unreadable { .. } => "unreadable",
                        timber_seams::ApplyAnswer::Absent { .. } => "absent",
                    }),
                    _ => None,
                })
                .collect(),
        );
        // A short key is not hidden, and a time stays whole.
        let hidden = |token: &&str| token.len() >= 4 && !CONVERGED.contains(*token);
        if let Some(token) = token.filter(hidden) {
            let records = s.fakes.drive_store.applies_recorded();
            let claims = s.fakes.store.claims_of(&s.second).unwrap();
            for kept in [&printed, &format!("{records:?}"), &format!("{claims:?}")] {
                assert!(!kept.contains(token), "{kept}");
            }
        }
        let answer = serde_json::from_str(&printed).expect("one JSON document");
        let calls = bun.calls();
        let handed = calls.iter().filter(|call| call.args_text()[0] != "install");
        let handed = handed.map(|call| {
            let token = call.var("CLOUDFLARE_API_TOKEN")?;
            Some(token.to_string_lossy().into_owned())
        });
        let claims = s.fakes.store.claims_of(&s.second).unwrap();
        let reports = claims.iter().filter_map(Claim::from_envelope);
        let reports = reports.filter(|claim| claim.kind == ClaimKind::Report);
        let credentials = reports.map(|claim| claim.body["credentials"].clone());
        (code, answer, handed.collect(), credentials.collect())
    }

    // Requirement: A job whose action can mask no key reads none

    /// The start is over: no timer tries an absent end again, and no wait makes an
    /// older action newer.
    #[test]
    fn a_start_in_a_job_with_no_one_to_mask_ends_absent() {
        let (code, answer, handed, _) = site_masked(Runs::Job, Some(TOKEN), None, |_| None);
        assert_eq!(code, render::ABSENT, "{answer}");
        assert!(handed.is_empty(), "the target's tool ran");
        let said = answer.to_string();
        for part in [crate::credentials::mask::MASKS, "timber apply live --again"] {
            assert!(said.contains(part), "no {part} in {said}");
        }
        assert_eq!(ENDED.take(), ["absent"]);
    }

    // Requirement: No answer and no record repeats a key that timber read

    /// A made-up key in hexadecimal, which no known form of a secret finds.
    const HEX: &str = "00aa11bb22cc33dd44ee55ff66778899";

    /// The tool repeats its key where it fails, and where it answers what runs. Each
    /// answer, each record of the store and each signed report is held to hold none
    /// by [`site_seen`].
    #[test]
    fn a_tool_that_repeats_a_hex_key_leaves_none_in_the_store() {
        let fails = |call: &Call| {
            let said = format!("the key {HEX} is not taken");
            (call.args_text()[0] == "x").then(|| Ran::exited(1, "", said))
        };
        let answers = |call: &Call| {
            let args = call.args_text();
            let reads = args[0] == "-e" && args.len() == 2 && !checks(&args[1]);
            let at = json!({ "index": format!("of {HEX}"), "at": HEX });
            reads.then(|| Ran::exited(0, at.to_string(), ""))
        };
        for runs in [Runs::Job, Runs::Kind] {
            for ends in [fails as fn(&Call) -> Option<Ran>, answers] {
                let (code, answer, ..) = site_seen(runs, Some(HEX), &Seen::default(), ends);
                assert_eq!(code, render::UNREADABLE, "{runs:?}: {answer}");
                assert!(
                    answer.to_string().contains("<secret>"),
                    "{runs:?}: {answer}"
                );
            }
        }
    }

    /// The time of the tool is read before a key is taken out of it: of a short key,
    /// and of one that is the year.
    #[test]
    fn a_short_credential_in_the_tools_time_leaves_the_report_signed() {
        for key in ["2", "-11", "2026"] {
            assert!(CONVERGED.contains(key), "{key} is in no {CONVERGED}");
            for runs in [Runs::Job, Runs::Kind] {
                let (code, answer, _, reports) = site_applied(runs, Some(key));
                assert_eq!(code, render::OK, "{runs:?}, {key}: {answer}");
                assert_eq!(reports, [json!({ SITES: fingerprint(key) })], "{runs:?}");
                assert_eq!(
                    answer["value"]["running"]["value"]["converged_at"],
                    CONVERGED
                );
            }
        }
    }

    // Requirement: A key of fewer than four characters is not hidden

    #[test]
    fn a_credential_of_one_character_changes_no_word() {
        const SAID: &str = "no route to 10.1.1.1, tried 1 time";
        let fails = |call: &Call| (call.args_text()[0] == "x").then(|| Ran::exited(1, "", SAID));
        for runs in [Runs::Job, Runs::Kind] {
            let (code, answer, ..) = site_seen(runs, Some("1"), &Seen::default(), fails);
            assert_eq!(code, render::UNREADABLE, "{runs:?}: {answer}");
            assert!(answer.to_string().contains(SAID), "{runs:?}: {answer}");
        }
    }

    /// In the forms in which a program writes a key: as it is, in Base64 behind a
    /// name, and in an address.
    #[test]
    fn a_computers_answer_holds_no_key_that_its_tool_repeated() {
        use base64::Engine as _;
        const KEY: &str = "made/up +key";
        let fails = |call: &Call| {
            let basic = base64::engine::general_purpose::STANDARD.encode(format!("me:{KEY}"));
            let said = format!("no {KEY}, {basic} or ?key=made%2Fup%20%2Bkey");
            (call.args_text()[0] == "x").then(|| Ran::exited(1, "", said))
        };
        let (code, answer, ..) = site_seen(Runs::Kind, Some(KEY), &Seen::default(), fails);
        assert_eq!(code, render::UNREADABLE, "{answer}");
        let answer = answer.to_string();
        assert_eq!(answer.matches("or ?key=<secret>").count(), 2, "{answer}");
        for part in ["made/up", "bWFkZS91cCAra2V5", "1hZGUvdXAgK2tle", "made%2F"] {
            assert!(!answer.contains(part), "{part} in {answer}");
        }
    }

    #[test]
    fn same_credentials_reach_the_tool_and_the_report_from_a_job_and_a_kind() {
        let [job, kind] = [Runs::Job, Runs::Kind].map(|runs| {
            let (code, answer, handed, reports) = site_applied(runs, Some(TOKEN));
            assert_eq!(code, render::OK, "{runs:?}: {answer}");
            assert!(!handed.is_empty(), "{runs:?}: the tool did not run");
            for token in &handed {
                assert_eq!(token.as_deref(), Some(TOKEN), "{runs:?}");
            }
            assert_eq!(reports, [json!({ SITES: fingerprint(TOKEN) })], "{runs:?}");
            assert!(!answer.to_string().contains(TOKEN), "{runs:?}: {answer}");
            (handed, reports)
        });
        assert_eq!(job, kind);
    }

    #[test]
    fn same_credentials_missing_are_the_same_words_from_a_job_and_a_kind() {
        let [job, kind] = [Runs::Job, Runs::Kind].map(|runs| {
            let (code, answer, handed, reports) = site_applied(runs, None);
            assert_eq!(code, render::UNREADABLE, "{runs:?}: {answer}");
            assert_eq!(handed, Vec::<Option<String>>::new(), "{runs:?}");
            assert_eq!(reports, Vec::<Value>::new(), "{runs:?}");
            let error = answer["error"].clone();
            for named in [SITES, "live", PLACE] {
                assert!(error.to_string().contains(named), "no {named} in {answer}");
            }
            error
        });
        assert_eq!(job, kind);
    }

    // Requirement: A computer's own variables give no credential

    /// The stand-in for the reader holds the sign-in to the one that the setup
    /// kept.
    #[test]
    fn same_credentials_are_the_places_whatever_the_computers_own_variables_hold() {
        let own = [
            ("CLOUDFLARE_API_TOKEN", "a-persons-token"),
            (SITES, "a-persons-token"),
            ("TIMBER_SIGN_IN_ACCESS_TOKEN", "a-persons-sign-in"),
        ];
        let applied = |token| under_env(&own, || site_applied(Runs::Kind, token));

        let (code, answer, handed, reports) = applied(Some(TOKEN));
        assert_eq!(code, render::OK, "{answer}");
        assert!(!handed.is_empty(), "the tool did not run");
        assert!(handed.iter().all(|token| token.as_deref() == Some(TOKEN)));
        assert_eq!(reports, [json!({ SITES: fingerprint(TOKEN) })]);

        let (code, answer, handed, reports) = applied(None);
        assert_eq!(code, render::UNREADABLE, "{answer}");
        assert_eq!((handed, reports), (vec![], vec![]));
    }

    // Requirement: timber starts no build in AWS, and does not take its place

    /// `cache` following `beta`, applied by `applied_by`, in a repository
    /// whose builds in AWS are `acme-pool-release`'s and whose `[publish]`
    /// names them too.
    fn cache_applied_by(applied_by: Option<timber_seams::AppliedBy>) -> Scratch {
        let s = Scratch::new();
        s.follows("cache", "beta");
        s.fakes.policy.declares_at(
            &s.head,
            DeclaredInstallation {
                name: InstallationName::new("cache"),
                channel: of("beta"),
                waits: false,
                approvers: vec![],
                target: Some(TargetTable {
                    profile: TargetProfile::new("fake"),
                    settings: json!({}),
                    definition: None,
                }),
                applied_by,
                setup: vec![],
                address: None,
                agents: AgentRules::default(),
            },
        );
        let release = timber_seams::ReleaseBinding {
            publish: Some(timber_seams::StartedBy::Ci("codebuild".into())),
            codebuild: Some(timber_seams::CodeBuild {
                project: "acme-pool-release".into(),
                region: "us-west-2".into(),
            }),
        };
        s.fakes.policy.releases_at(&s.head, release);
        s
    }

    /// The refusal is the end of the start that the apply was given, so nothing
    /// tries that start again.
    #[test]
    fn codebuild_that_applies_refuses_a_given_start_and_ends_it() {
        let s = cache_applied_by(Some(timber_seams::AppliedBy::Ci("codebuild".into())));
        let start = s.starts("cache");
        let args = ["apply", "cache", "--start", start.as_str()];
        for _ in 0..2 {
            let (code, printed) = s.run(&args);
            assert_eq!(code, render::REFUSED, "{printed}");
            assert!(printed.contains("starts no build in AWS"), "{printed}");
            assert_eq!(s.recorded(), ["begin", "end"]);
        }
        let records = s.fakes.drive_store.applies_recorded();
        let Some(ApplyRecord::End { end, .. }) = records.last() else {
            panic!("recorded {records:?}")
        };
        assert_eq!(end.start, start);
        let timber_seams::ApplyAnswer::Refused { words, .. } = &end.answer else {
            panic!("ended {end:?}")
        };
        assert!(words.contains("starts no build in AWS"), "{words}");
        assert!(s.target.calls().is_empty(), "the target was asked");
    }

    #[test]
    fn codebuild_that_applies_an_installation_refuses_the_apply_and_asks_nobody() {
        let s = cache_applied_by(Some(timber_seams::AppliedBy::Ci("codebuild".into())));
        let (code, before_a_person, answered) = s.run_before(&["apply", "cache"], &["y"]);
        assert_eq!((code, answered), (render::REFUSED, 0), "{before_a_person}");
        let (code, in_a_script) = s.run(&["apply", "cache", "--json"]);
        assert_eq!(code, render::REFUSED, "{in_a_script}");
        for printed in [before_a_person, in_a_script] {
            for named in [
                "[installations.swancloud-srv.cache] in .config/timber.toml",
                "acme-pool-release",
                "starts no build in AWS",
            ] {
                assert!(printed.contains(named), "{named} is not in {printed}");
            }
        }
        assert!(s.target.calls().is_empty(), "the target was asked");
        assert_eq!(s.reports_on(&s.second), []);
    }

    /// With the remote away a person is told so and as of when the policy is
    /// that names the build, and where nobody types a yes it ends as every
    /// other apply.
    #[test]
    fn codebuild_that_applies_is_told_as_of_when_with_the_remote_away() {
        let s = cache_applied_by(Some(timber_seams::AppliedBy::Ci("codebuild".into())));
        s.cut_off();
        let (code, printed, answered) = s.run_before(&["apply", "cache"], &["y"]);
        assert_eq!((code, answered), (render::REFUSED, 0), "{printed}");
        let at = render::utc(timber_fakes::NOW);
        for words in [
            "starts no build in AWS".to_string(),
            "warning: ssh: no route to host\n".into(),
            format!("roots are from {}, read {at}. A newer one may", s.head),
        ] {
            assert!(printed.contains(&words), "{words} is not in {printed}");
        }
        let (yes_at_once, printed, _) = s.run_before(&["apply", "cache", "--yes"], &[]);
        assert_eq!(yes_at_once, render::UNREADABLE, "{printed}");
        for args in [&["apply", "cache"][..], &["apply", "cache", "--json"]] {
            let (code, printed) = s.run(args);
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert!(printed.contains("ssh: no route to host"), "{printed}");
        }
        assert!(s.target.calls().is_empty(), "the target was asked");
    }

    /// `preview` following `alpha/*`, which `bolt/*` moves, applied by
    /// `mains` in the policy of `main` and by `bolts` in that of `bolt/x`, one
    /// commit after it.
    fn preview_applied_by(
        mains: Option<timber_seams::AppliedBy>,
        bolts: Option<timber_seams::AppliedBy>,
    ) -> Scratch {
        let s = cache_applied_by(None);
        let repo = git2::Repository::open(&s.repo).unwrap();
        let main = repo.head().unwrap().peel_to_commit().unwrap();
        let (author, tree) = (main.author(), main.tree().unwrap());
        let message = "feat: of the bolt";
        let head = Some("refs/heads/bolt/x");
        let head = repo.commit(head, &author, &author, message, &tree, &[&main]);
        let head = Revision::new(head.unwrap().to_string());
        let bolt = Branch::new("bolt/x");
        for landed in [&s.head, &head] {
            s.fakes.landing.land(&bolt, landed);
        }
        s.fakes.policy.pattern(timber_seams::ChannelPattern {
            component: Some(ComponentName::new(COMPONENT)),
            name: "alpha/*".into(),
            branches: timber_seams::BranchPattern::new("bolt/*"),
        });
        for (at, channel, applied_by) in [(&s.head, "alpha/*", mains), (&head, "alpha/x", bolts)] {
            let policy = &s.fakes.policy;
            policy.declares_at(
                at,
                DeclaredInstallation {
                    name: InstallationName::new("preview"),
                    channel: of(channel),
                    waits: false,
                    approvers: vec![],
                    target: Some(TargetTable {
                        profile: TargetProfile::new("fake"),
                        settings: json!({}),
                        definition: None,
                    }),
                    applied_by,
                    setup: vec![],
                    address: None,
                    agents: AgentRules::default(),
                },
            );
        }
        s
    }

    /// `main`'s policy says what applies a bolt's preview, so the bolt's own
    /// neither takes the build in AWS away nor names one.
    #[test]
    fn codebuild_that_applies_a_bolts_preview_is_named_by_mains_policy_alone() {
        let build = || Some(timber_seams::AppliedBy::Ci("codebuild".into()));
        let refused = "starts no build in AWS";
        let args = ["apply", "preview", "--branch", "bolt/x"];

        let s = preview_applied_by(build(), None);
        let (code, printed) = s.run(&args);
        assert_eq!(code, render::REFUSED, "{printed}");
        for named in ["[installations.swancloud-srv.preview]", refused] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        assert!(s.target.calls().is_empty(), "the target was asked");

        let (_, printed) = preview_applied_by(None, build()).run(&args);
        assert!(!printed.contains(refused), "{printed}");
    }

    /// The publish's binding is none of the installation's.
    #[test]
    fn codebuild_for_the_publish_alone_leaves_the_apply_to_the_computer() {
        let s = cache_applied_by(None);
        let (code, printed) = s.run(&["apply", "cache"]);
        assert_eq!(code, render::OK, "{printed}");
        assert!(s.handed());
    }
}
