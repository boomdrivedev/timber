//! `timber sync [revision]`: the cache entries a landed revision's
//! passing verdicts name, rendered into the checkout it runs in where
//! its tools read them, and then each layout of a version the
//! checkout's lockfiles pin, rendered at `.timber/layouts/<ecosystem>/`
//! holding only what the policy for layouts at that revision admits; by
//! default for the newest revision of the branch the checkout descends
//! from (a-layout-holds-only-versions-its-policy-satisfies,
//! an-address-a-client-records-names-no-host-and-no-owner,
//! only-a-publish-makes-an-artifact-of-a-cache-entry). Filling the cache
//! asks the policy only which signers' digests of files count; the layouts read the consumer's layout line, or,
//! where it writes none, the publisher's, else the given, each claim read
//! through the signers the consumer's file names for it, else through the
//! host's own signer and those its bindings trust
//! (a-consumers-layout-policy-comes-from-its-landed-file-or-the-publishers-claim).
//! It writes nothing to the store. Where a layout's projection serves it,
//! the layout names the address its clients read it at, the core's name
//! and port with the checkout's repository in the path, and sync names
//! the repository to the host and finds the host's serving process or
//! starts it, as `timber status --page` does
//! (one-serving-process-answers-a-host). Text names each layout's place
//! and, per pin and per version judged for a range, held with its index,
//! refused with the claim found wanting and the signers checked, and a
//! count of the pins the store does not name; then each range, what
//! required it and the version held for it or that none within it was
//! admitted
//! (the-core-closes-a-layout-through-the-projection-and-the-store); a
//! layout that cannot be refreshed says what it holds and when it was
//! rendered, beside what could not be read; then where each served layout
//! is served and the process serving it. The exit is the worst among the
//! entries and pins not absent, a version judged for a range counting
//! only where its range holds none, since a range holding an older
//! admitted version builds, a layout that cannot be refreshed counting as
//! its cause, a served layout's address and the serving process each
//! counting as a layout's answer.

use std::io::{self, Write};
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use clap::Args;
use timber_core::render::{Kept, Refreshed};
use timber_core::{
    answer_json, sync_checkout, CheckoutAsk, CheckoutSynced, HeldPin, History, Layouts, PinAnswer,
    PolicyOf, RangeAnswer, Refresh, RepositoryName, Under, LOCAL,
};
use timber_seams::{printable, Branch, Ecosystem, SeamError, SeamResult, Source, Why};

use crate::commands::now;
use crate::commands::serve::{self, host, host::Host, host::Serving};
use crate::profiles::drive_store::drive::client::detached;
use crate::profiles::drive_store::drive::reach::Reaching;
use crate::{render, Binding};
use weir_resident::store::DriveId;

#[derive(Debug, Args)]
pub struct SyncArgs {
    /// The landed revision whose verdicts name the entries and whose
    /// policy judges the layouts, any name git reads for a commit; by
    /// default the newest revision of the branch the checkout descends
    /// from.
    pub revision: Option<String>,
    /// The branch that landed it.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// Sync asked over `binding` in the repository at `at`, on the host the
/// environment places, its serving process at the core's address, started
/// from this binary where none answers.
pub fn run(args: &SyncArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    let host = Host::of_environment();
    let started = host.as_ref().map(|host| detached(host.state.clone()));
    let started = started.map_err(SeamError::clone);
    let start = move || match &started {
        Ok(start) => start(),
        Err(not) => Err(not.clone()),
    };
    run_on(args, binding, at, out, &host, serve::address(), start)
}

/// Sync asked over `binding` in the repository at `at`, on `host`, its
/// serving process found at `address` or started by `start` where a
/// layout is served and none answers: what the command line prints, with
/// its exit code. A test gives a host, an address and a start of its own,
/// so it reads no file of the host running it and starts nothing real.
pub fn run_on(
    args: &SyncArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
    host: &SeamResult<Host>,
    address: SocketAddr,
    start: impl Fn() -> SeamResult<()> + Send + Sync + 'static,
) -> i32 {
    let (answer, repository) = ask(args, binding, at, host);
    let reach = |host: &Host| Reaching::new(&host.state, Arc::new(start));
    let serving = answer
        .as_ref()
        .ok()
        .zip(binding.as_ref().ok())
        .and_then(|(synced, binding)| {
            serving(
                synced,
                &repository,
                &binding.drive,
                host,
                at,
                address,
                reach,
            )
        });
    let warnings = render::warnings_of(binding);
    let _ = if args.json {
        let mut value = answer_json(&answer);
        if let Some(serving) = &serving {
            value["serving"] = answer_json(serving);
        }
        render::with_warnings(&mut value, &warnings);
        serde_json::to_writer_pretty(&mut *out, &value)
            .map_err(io::Error::from)
            .and_then(|()| writeln!(out))
    } else {
        text(out, &answer)
            .and_then(|()| match &serving {
                Some(serving) => serving_text(out, address, serving),
                None => Ok(()),
            })
            .and_then(|()| render::warning_lines(out, &warnings))
    };
    render::worst([
        exit(&answer),
        serving.as_ref().map_or(render::OK, render::exit),
    ])
}

/// Where any layout `synced` answers is served at an address, the
/// checkout's repository named to `host` and the host's serving process
/// found at `address`, or started, as `reach` gives for the host and as
/// `timber status --page` does; none where no layout is served, so nothing is
/// named or started (one-serving-process-answers-a-host).
fn serving(
    synced: &CheckoutSynced,
    repository: &SeamResult<RepositoryName>,
    drive: &DriveId,
    host: &SeamResult<Host>,
    at: &Path,
    address: SocketAddr,
    reach: impl FnOnce(&Host) -> Reaching,
) -> Option<SeamResult<Serving>> {
    if !synced.served.values().any(Result::is_ok) {
        return None;
    }
    let found = || {
        let host = host.as_ref().map_err(SeamError::clone)?;
        let repository = repository.as_ref().map_err(SeamError::clone)?;
        let history = History::open(at)?;
        let root = history.workdir().unwrap_or_else(|| history.common_dir());
        host::name(host, repository, &root, drive)?;
        host::reached(address, repository, &reach(host))
    };
    Some(found())
}

/// The core's answer of the checkout at `at`, and the repository the
/// checkout is of, by its landing's remote as `host`'s bindings file
/// names it.
fn ask(
    args: &SyncArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    host: &SeamResult<Host>,
) -> (SeamResult<CheckoutSynced>, SeamResult<RepositoryName>) {
    let repository = host
        .as_ref()
        .map_err(SeamError::clone)
        .and_then(|host| host::repository_of(host, at));
    let synced = synced(args, binding, at, &repository);
    (synced, repository)
}

fn synced(
    args: &SyncArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    repository: &SeamResult<RepositoryName>,
) -> SeamResult<CheckoutSynced> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    let revision = match &args.revision {
        Some(text) => history.resolve(text)?,
        None => history.base(&branch)?,
    };
    let tree = history.workdir().ok_or_else(|| {
        SeamError::absent(
            &Source::history(LOCAL),
            format!("working tree at {}, to render into", at.display()),
        )
    })?;
    let ask = CheckoutAsk {
        branch,
        revision,
        tree,
        when: now(),
        trusted: binding.trust.clone(),
        repository: repository.clone(),
        upstreams: binding.upstreams.clone(),
        fetcher: binding.signer.clone(),
    };
    sync_checkout(&binding.seams, &history, &Layouts::at(&history), &ask)
}

/// A pin's code: an answer, or a pin the store does not name, counts as
/// an answer.
fn pin_code(pin: &PinAnswer) -> i32 {
    match &pin.answer {
        Ok(_) | Err(SeamError::Absent(_)) => render::OK,
        Err(not) => render::code(not),
    }
}

/// The whole answer's code when it is no answer; otherwise the worst of
/// the entries' and the pins' refused and unreadable answers, an entry
/// gone, a signed result that the store lacks or a pin it does not name
/// counting as an answer, as a landing of an older merge queue's with no result
/// does, any other result not taken as why it is not, and a
/// layout that cannot be refreshed as what stopped it.
fn exit(answer: &SeamResult<CheckoutSynced>) -> i32 {
    let synced = match answer {
        Err(not) => return render::code(not),
        Ok(synced) => synced,
    };
    let entries = synced.entries.iter().map(|(_, entry)| match entry {
        Ok(_) | Err(SeamError::Absent(_)) => render::OK,
        Err(not) => render::code(not),
    });
    let not_taken = synced.not_taken.iter().map(|(_, not)| match not {
        SeamError::Refused(r) if matches!(r.why, Why::ResultNotStored { .. }) => render::OK,
        not => render::code(not),
    });
    let layouts = synced.layouts.iter().map(|(_, layout)| match layout {
        Err(not) => render::code(not),
        Ok(Refresh::Kept(kept)) => render::code(&kept.because),
        Ok(Refresh::Refreshed(refreshed)) => layout_code(refreshed),
    });
    let served = synced.served.values().map(render::exit);
    render::worst(entries.chain(not_taken).chain(layouts).chain(served))
}

/// A layout's code: the worst of its pins', of the versions judged for a
/// range whose range holds none, and of the ranges the projection would
/// not read (a-layout-holds-only-versions-its-policy-satisfies).
fn layout_code(layout: &Refreshed) -> i32 {
    let holds_none = |pin: &PinAnswer| {
        layout
            .ranges
            .iter()
            .any(|r| r.range.name == pin.pin.name && matches!(r.answer, Ok(None)))
    };
    let pins = layout.pins.iter().map(pin_code);
    let asked = layout.asked.iter().filter(|a| holds_none(a)).map(pin_code);
    let ranges = layout.ranges.iter().map(|r| match &r.answer {
        Ok(_) => render::OK,
        Err(not) => render::code(not),
    });
    render::worst(pins.chain(asked).chain(ranges))
}

/// `seconds` since the Unix epoch as a UTC date and time, as a person
/// reads it.
fn utc(seconds: u64) -> String {
    let (days, of_day) = (seconds / 86_400, seconds % 86_400);
    // The civil date of a day count, after Howard Hinnant's
    // `civil_from_days`, for days on or after 1970-01-01.
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day / 3_600,
        of_day % 3_600 / 60,
        of_day % 60
    )
}

/// The policy a layout was rendered under, as a person reads it.
fn under(policy: &Under) -> String {
    match policy {
        Under::Own { revision } => format!("under its own policy at {revision}"),
        Under::Publisher => "under each version's publisher's policy, else the given".into(),
    }
}

/// The policy that judged one version, where it is not the layout's own.
fn judged_by(policy: &Option<PolicyOf>) -> String {
    match policy {
        Some(PolicyOf::Publisher { revision }) => {
            format!(" under its publisher's policy at {revision}")
        }
        Some(PolicyOf::Given {
            revision: Some(revision),
        }) => format!(" under the given policy at {revision}"),
        Some(PolicyOf::Given { revision: None }) => {
            " under the given policy, through the signers the host trusts".into()
        }
        Some(PolicyOf::UpstreamOwn { revision }) => {
            format!(" under its policy for upstream packages at {revision}")
        }
        Some(PolicyOf::UpstreamGiven {
            revision: Some(revision),
        }) => format!(" under the given policy for upstream packages at {revision}"),
        Some(PolicyOf::UpstreamGiven { revision: None }) => {
            " under the given policy for upstream packages, through the signers the host trusts"
                .into()
        }
        _ => String::new(),
    }
}

/// Where a held version came from, beside its digest: a public package
/// fetched from its upstream on this sync, naming it, or read from the
/// pull-through cache, where another sync or host kept it; nothing for
/// an owner's version (timber-reads-public-packages-through-a-pull-through-cache).
fn came_from(pin: &PinAnswer, held: &HeldPin) -> String {
    match (&pin.fetched, &held.upstream) {
        (Some(upstream), _) => format!(", fetched from {upstream}"),
        (None, Some(_)) => ", read from the pull-through cache".into(),
        (None, None) => String::new(),
    }
}

fn refreshed(out: &mut dyn Write, ecosystem: &Ecosystem, layout: &Refreshed) -> io::Result<()> {
    writeln!(
        out,
        "layout {ecosystem} at {}, rendered {}",
        layout.at,
        under(&layout.policy)
    )?;
    let mut absent = 0;
    for pin in layout.pins.iter().chain(&layout.asked) {
        let (name, version) = (&pin.pin.name, &pin.pin.version);
        match &pin.answer {
            Ok(held) => writeln!(
                out,
                "  {name} {version} held, {}{}{}",
                held.index.as_ref().unwrap_or(&held.artifact),
                came_from(pin, held),
                judged_by(&pin.policy)
            )?,
            Err(SeamError::Absent(_)) => absent += 1,
            Err(not) => render::not(out, &format!("  {name} {version}: "), not)?,
        }
    }
    if absent > 0 {
        let pins = if absent == 1 { "pin" } else { "pins" };
        writeln!(out, "  {absent} {pins} the store does not name")?;
    }
    for range in &layout.ranges {
        ranged(out, range)?;
    }
    Ok(())
}

/// One range's line: its name and range, what required it, and the
/// version held for it or that none within it was admitted
/// (the-core-closes-a-layout-through-the-projection-and-the-store).
fn ranged(out: &mut dyn Write, range: &RangeAnswer) -> io::Result<()> {
    let by = match &range.by {
        None => "the checkout's manifest".to_string(),
        Some(by) => format!("{} {}", by.name, by.version),
    };
    let line = format!(
        "  range {} {} from {by}",
        range.range.name, range.range.range
    );
    match &range.answer {
        Ok(Some(version)) => writeln!(out, "{line}: {version} held"),
        Ok(None) => writeln!(out, "{line}: none within it admitted"),
        Err(not) => render::not(out, &format!("{line}: "), not),
    }
}

fn kept(out: &mut dyn Write, ecosystem: &Ecosystem, layout: &Kept) -> io::Result<()> {
    match (layout.rendered_at, &layout.policy) {
        (Some(at), Some(policy)) => writeln!(
            out,
            "layout {ecosystem} at {} left as it was, rendered {} {}",
            layout.at,
            utc(at),
            under(policy)
        )?,
        _ => writeln!(
            out,
            "layout {ecosystem} at {} holds nothing and was never rendered",
            layout.at
        )?,
    }
    for held in &layout.holds {
        writeln!(
            out,
            "  {} {} held, {}",
            held.name,
            held.version,
            held.index.as_ref().unwrap_or(&held.artifact)
        )?;
    }
    render::not(out, "  ", &layout.because)
}

fn text(out: &mut dyn Write, answer: &SeamResult<CheckoutSynced>) -> io::Result<()> {
    let synced = match answer {
        Ok(synced) => synced,
        Err(not) => return render::not(out, "", not),
    };
    if let Some(lacking) = &synced.lacking {
        render::not(out, "", lacking)?;
    } else if synced.entries.is_empty() && synced.not_taken.is_empty() {
        writeln!(
            out,
            "no passing verdict of {} names a build",
            synced.revision
        )?;
    }
    for (build, entry) in &synced.entries {
        let build = printable(build.as_str());
        match entry {
            Ok(filled) => {
                let by: Vec<&str> = filled.rendered.iter().map(|e| e.as_str()).collect();
                writeln!(
                    out,
                    "{build} rendered by {}, {}",
                    by.join(" and "),
                    filled.digest
                )?;
            }
            Err(SeamError::Absent(a)) => writeln!(out, "{build} absent: {}", printable(&a.what))?,
            Err(not) => render::not(out, &format!("{build}: "), not)?,
        }
    }
    for (check, not) in &synced.not_taken {
        let check = printable(check.as_str());
        render::not(out, &format!("{check}: "), not)?;
    }
    for (ecosystem, layout) in &synced.layouts {
        match layout {
            Ok(Refresh::Refreshed(layout)) => refreshed(out, ecosystem, layout)?,
            Ok(Refresh::Kept(layout)) => kept(out, ecosystem, layout)?,
            Err(not) => render::not(out, &format!("layout {ecosystem}: "), not)?,
        }
        match synced.served(ecosystem) {
            Some(Ok(address)) => writeln!(out, "  served at {address}")?,
            Some(Err(not)) => render::not(out, "  not served: ", not)?,
            None => {}
        }
    }
    render::left_out(out, "", &synced.unknown_keys)
}

/// The host's serving process as sync found or started it, or why it
/// could not.
fn serving_text(
    out: &mut dyn Write,
    address: SocketAddr,
    serving: &SeamResult<Serving>,
) -> io::Result<()> {
    match serving {
        Ok(serving) => writeln!(
            out,
            "the host's timber serve answers at http://{address}, process {}",
            serving.pid
        ),
        Err(not) => render::not(out, "serving: ", not),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use tempfile::TempDir;
    use timber_core::{artifact_name, Own, PublicPolicy, RenderAsk};
    use timber_fakes::{FakeSigner, Fakes};
    use timber_seams::{
        Artifact, ArtifactMeta, AskedOf, ClaimKind, ComponentName, Digest, EcosystemName,
        IndexMeta, Manifest, NamedSigner, Pin, Range, RequiredClaim, Requirement, Revision, Signer,
        SignerId, Store, Version,
    };

    use super::*;

    /// The signer whose moves of a channel the consumer's policy counts.
    const CI: &str = "ci";
    const LANDED: &str = "4f2a9c1";

    fn eco() -> Ecosystem {
        Ecosystem::new("eco")
    }

    /// A promotion by [`CI`], which a counted move attaches to the index
    /// it moved a channel to.
    fn promotion() -> RequiredClaim {
        RequiredClaim {
            kind: ClaimKind::Promotion,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![NamedSigner {
                id: SignerId::new(CI),
                verified_by: format!("{CI}'s key"),
                kinds: vec![ClaimKind::Promotion],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
            asked_of: AskedOf::Every,
        }
    }

    /// `site` at `version` published to `fakes`' store and named, its
    /// index carrying a promotion by [`CI`] where `promoted`, the policy's
    /// move about the index naming its asker's kind, `ci`, made in a run
    /// on `main` at the version's revision, and its artifact [`CI`]'s
    /// provenance made in the same run: a move each apply counts.
    fn publish(fakes: &Fakes, version: &str, promoted: bool) {
        let (name, version) = (EcosystemName::new("site"), Version::new(version));
        let meta = ArtifactMeta::new(eco(), name.clone(), version.clone()).unwrap();
        let store = &fakes.store;
        let bytes = format!("site {version}");
        let layer = store.put_bytes(bytes.as_bytes()).unwrap().digest;
        let digest = store
            .put_artifact(&Manifest::Artifact {
                meta: meta.clone(),
                layers: vec![layer],
            })
            .unwrap()
            .digest;
        let index = IndexMeta::new(
            ComponentName::new("site"),
            version.clone(),
            vec![Artifact {
                digest: digest.clone(),
                meta,
            }],
        )
        .unwrap();
        let index = store.put_artifact(&Manifest::Index(index)).unwrap().digest;
        store
            .name(&artifact_name(&eco(), &name, &version), &index, None)
            .unwrap();
        if promoted {
            let ci = SignerId::new(CI);
            let signer = FakeSigner::new();
            signer.hold(&ci);
            let claim = timber_seams::Promotion {
                channel: timber_seams::ChannelName::new("beta"),
                component: ComponentName::new("site"),
                to: timber_seams::Moved {
                    version: version.clone(),
                    index: index.clone(),
                },
                from: None,
                predecessor: None,
                asker: timber_seams::Asker::Ci,
                cause: Some(timber_seams::Cause::Publish {
                    revision: Revision::new("p1b11s4"),
                    index: index.clone(),
                }),
                executor: None,
                policy: timber_seams::Satisfied {
                    revision: Revision::new("p1b11s4"),
                    claims: vec![],
                },
                at: 1_793_000_000,
            }
            .claim(Revision::new("p1b11s4"));
            // A move each apply counts: made in a run of main's workflow on
            // `main` at the version's revision, each artifact of the index
            // carrying its provenance of that revision made in the same run
            // (a-given-layout-admits-what-a-counted-move-reached).
            let ran = timber_seams::Ran {
                branch: Some(timber_seams::Branch::new("main")),
                revision: Revision::new("p1b11s4"),
            };
            let moves = FakeSigner::forge_run(&signer.sign(&claim, &ci).unwrap(), Some(&ran));
            store.attach(&index, &moves).unwrap();
            let built = timber_seams::Claim {
                subject: digest.clone(),
                kind: ClaimKind::Provenance,
                revision: Revision::new("p1b11s4"),
                build: None,
                body: json!({ "buildDefinition": { "buildType": "https://example.com/build/v1", "resolvedDependencies": [timber_seams::catalogue::source(&ran.revision)] } }),
            };
            let built = FakeSigner::forge_run(&signer.sign(&built, &ci).unwrap(), Some(&ran));
            store.attach(&digest, &built).unwrap();
        }
    }

    /// A sync over the fakes of a checkout whose manifest declares `site`
    /// by the range `1`, the store naming each of `published` and the
    /// consumer's policy requiring a promotion by [`CI`], those promoted
    /// admitted: its answer, its text and its exit.
    fn synced(published: &[(&str, bool)]) -> (SeamResult<CheckoutSynced>, String, i32) {
        let mut fakes = Fakes::new();
        fakes.projection(&eco());
        for (version, promoted) in published {
            publish(&fakes, version, *promoted);
        }
        let dir = TempDir::new().unwrap();
        let refreshed = timber_core::render::render(
            &fakes.seams(),
            &Layouts::open(dir.path().join("record")),
            &RenderAsk {
                ecosystem: eco(),
                pins: vec![Pin::Range(Requirement {
                    name: EcosystemName::new("site"),
                    range: Range::new("1"),
                })],
                branch: Branch::new("main"),
                own: Some(Own {
                    revision: Revision::new(LANDED),
                    claims: vec![promotion()],
                    given: false,
                    signers: vec![],
                }),
                trusted: vec![],
                tree: dir.path().join("checkout"),
                when: 1_767_225_600,
                upstreams: Default::default(),
                fetcher: None,
                public: timber_core::PublicPolicy::read(None),
            },
        )
        .unwrap();
        let answer = Ok(CheckoutSynced {
            branch: Branch::new("main"),
            revision: Revision::new(LANDED),
            entries: vec![],
            not_taken: vec![],
            lacking: None,
            layouts: vec![(eco(), Ok(Refresh::Refreshed(refreshed)))],
            served: Default::default(),
            unknown_keys: vec![],
        });
        let mut printed = Vec::new();
        text(&mut printed, &answer).unwrap();
        let code = exit(&answer);
        (answer, String::from_utf8(printed).unwrap(), code)
    }

    /// A signed result that the store lacks is said and leaves the exit 0;
    /// one of a signer that the policy does not name makes it 1.
    #[test]
    fn a_result_not_taken_sets_the_exit_unless_it_is_gone() {
        let refused = |why, said: Option<&str>| {
            let source = Source::new(timber_seams::Seam::Store, "fake");
            SeamError::refused(&source, why, said.map(str::to_string))
        };
        let check = |name: &str| timber_seams::Check::new(name);
        let gone = refused(
            Why::ResultNotStored {
                check: check("web:dist"),
                result: Digest::of(b"gone"),
                file: None,
                again: "make it again".into(),
            },
            None,
        );
        let strangers = refused(Why::Said, Some("a stranger signed it"));
        for (not_taken, code) in [
            (vec![(check("web:dist"), gone.clone())], render::OK),
            (
                vec![(check("web:dist"), gone), (check("web:docs"), strangers)],
                1,
            ),
        ] {
            let checks: Vec<String> = not_taken.iter().map(|(c, _)| c.to_string()).collect();
            let answer = Ok(CheckoutSynced {
                branch: Branch::new("main"),
                revision: Revision::new(LANDED),
                entries: vec![],
                not_taken,
                lacking: None,
                layouts: vec![],
                served: Default::default(),
                unknown_keys: vec![],
            });
            assert_eq!(exit(&answer), code, "{checks:?}");
            let mut printed = Vec::new();
            text(&mut printed, &answer).unwrap();
            let printed = String::from_utf8(printed).unwrap();
            let mut json = Vec::new();
            render::json(&mut json, &answer).unwrap();
            let json: serde_json::Value = serde_json::from_slice(&json).unwrap();
            for (at, check) in checks.iter().enumerate() {
                assert!(printed.contains(&format!("{check}: ")), "{printed}");
                assert_eq!(json["value"]["not_taken"][at]["check"], json!(check));
            }
            assert!(printed.contains("make it again"), "{printed}");
        }
    }

    /// A landing of a merge queue too old for timber is said in place of its
    /// entries, and leaves the exit 0 for the layouts beside it.
    #[test]
    fn a_landing_of_an_older_sluice_is_said_where_there_is_no_entry() {
        let source = Source::new(timber_seams::Seam::Landing, "fake");
        let landing = Revision::new(LANDED);
        let answer = Ok(CheckoutSynced {
            branch: Branch::new("main"),
            revision: landing.clone(),
            entries: vec![],
            not_taken: vec![],
            lacking: Some(SeamError::refused(
                &source,
                Why::OlderSluice { landing },
                None,
            )),
            layouts: vec![],
            served: Default::default(),
            unknown_keys: vec![],
        });
        assert_eq!(exit(&answer), render::OK);
        let mut printed = Vec::new();
        text(&mut printed, &answer).unwrap();
        let printed = String::from_utf8(printed).unwrap();
        assert!(printed.contains("a sluice later than 0.150.1"), "{printed}");
        assert!(!printed.contains("no passing verdict"), "{printed}");
        let mut json = Vec::new();
        render::json(&mut json, &answer).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&json).unwrap();
        let why = &json["value"]["lacking"]["error"]["why"];
        assert_eq!(why["older_sluice"]["landing"], json!(LANDED));
    }

    #[test]
    fn a_range_holding_an_older_admitted_version_beside_a_refused_newer_one_exits_0() {
        let (answer, printed, code) = synced(&[("1.0.0", true), ("1.1.0", true), ("1.2.0", false)]);
        let lines: Vec<&str> = printed.lines().collect();
        assert!(
            lines.iter().any(|l| l.starts_with("  site 1.2.0: ")),
            "{printed}"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("  site 1.1.0 held, sha256:")),
            "{printed}"
        );
        assert_eq!(
            lines.last(),
            Some(&"  range site 1 from the checkout's manifest: 1.1.0 held"),
            "{printed}"
        );
        assert_eq!(code, render::OK, "{printed}");
        let mut json = Vec::new();
        render::json(&mut json, &answer).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&json).unwrap();
        let layout = &value["value"]["layouts"][0]["value"]["refreshed"];
        assert_eq!(layout["asked"][0]["version"], "1.2.0", "{layout}");
        assert_eq!(layout["asked"][0]["error"]["kind"], "refused", "{layout}");
        assert_eq!(
            (
                &layout["ranges"][0]["name"],
                &layout["ranges"][0]["range"],
                &layout["ranges"][0]["by"],
                &layout["ranges"][0]["value"]
            ),
            (&json!("site"), &json!("1"), &json!(null), &json!("1.1.0")),
            "{layout}"
        );
    }

    #[test]
    fn a_range_holding_none_counts_the_refused_version_against_the_exit() {
        let (_, printed, code) = synced(&[("1.2.0", false)]);
        assert!(
            printed.lines().any(
                |l| l == "  range site 1 from the checkout's manifest: none within it admitted"
            ),
            "{printed}"
        );
        assert_eq!(code, render::REFUSED, "{printed}");
    }

    /// `timber sync`'s answer over the fakes, twice, in a checkout whose
    /// lockfile pins `left-pad` 1.3.0, on a host binding an upstream that
    /// serves it: fetched from that upstream, then read from the
    /// pull-through cache, in the text and the JSON, each exiting 0
    /// (timber-reads-public-packages-through-a-pull-through-cache).
    #[test]
    fn a_public_package_is_named_fetched_then_read_from_the_pull_through_cache() {
        let mut fakes = Fakes::new();
        let projection = fakes.projection(&eco());
        let host = SignerId::new("box");
        fakes.signer.hold(&host);
        let upstream = timber_seams::Upstream::new("https://upstream.test/registry");
        let left_pad = timber_seams::Pinned {
            name: EcosystemName::new("left-pad"),
            version: Version::new("1.3.0"),
        };
        let bytes = b"left-pad 1.3.0";
        projection.upstream_serves(
            &upstream,
            &left_pad,
            bytes,
            "https://upstream.test/registry/left-pad/-/left-pad-1.3.0.tgz",
            timber_seams::Checksum::Sha256(timber_seams::Digest::of(bytes).hex().to_string()),
        );
        let dir = TempDir::new().unwrap();
        let layouts = Layouts::open(dir.path().join("record"));
        let ask = RenderAsk {
            ecosystem: eco(),
            pins: vec![Pin::Version(left_pad.clone())],
            branch: Branch::new("main"),
            own: None,
            trusted: vec![NamedSigner {
                id: host.clone(),
                verified_by: "box's key".into(),
                kinds: vec![],
                checks: vec![],
                root: None,
                installations: None,
                machines: None,
            }],
            tree: dir.path().join("checkout"),
            when: 1_767_225_600,
            upstreams: [(eco(), upstream.clone())].into(),
            fetcher: Some(host),
            public: PublicPolicy::read(None),
        };
        let mut answered = Vec::new();
        for _ in 0..2 {
            let refreshed = timber_core::render::render(&fakes.seams(), &layouts, &ask).unwrap();
            let answer = Ok(CheckoutSynced {
                branch: Branch::new("main"),
                revision: Revision::new(LANDED),
                entries: vec![],
                not_taken: vec![],
                lacking: None,
                layouts: vec![(eco(), Ok(Refresh::Refreshed(refreshed)))],
                served: Default::default(),
                unknown_keys: vec![],
            });
            let mut printed = Vec::new();
            text(&mut printed, &answer).unwrap();
            let mut json = Vec::new();
            render::json(&mut json, &answer).unwrap();
            let value: serde_json::Value = serde_json::from_slice(&json).unwrap();
            answered.push((
                String::from_utf8(printed).unwrap(),
                value["value"]["layouts"][0]["value"]["refreshed"]["pins"][0].clone(),
                exit(&answer),
            ));
        }
        let name = timber_seams::upstream_name(&eco(), &left_pad.name, &left_pad.version);
        let [(first, first_json, first_code), (second, second_json, second_code)] =
            answered.try_into().unwrap();
        let held = |printed: &str| {
            printed
                .lines()
                .find(|l| l.starts_with("  left-pad 1.3.0 held, "))
                .map(str::to_string)
                .unwrap_or_else(|| panic!("left-pad 1.3.0 is not held: {printed}"))
        };
        assert!(
            held(&first).contains(", fetched from https://upstream.test/registry"),
            "{first}"
        );
        assert!(
            held(&second).contains(", read from the pull-through cache"),
            "{second}"
        );
        assert_eq!(first_json["fetched"], json!(upstream), "{first_json}");
        assert_eq!(first_json["value"]["upstream"], json!(name), "{first_json}");
        assert!(second_json.get("fetched").is_none(), "{second_json}");
        assert_eq!(
            second_json["value"]["upstream"],
            json!(name),
            "{second_json}"
        );
        assert_eq!((first_code, second_code), (render::OK, render::OK));
    }
}

/// The serving process that a sync with a served layout finds, of another
/// version.
#[cfg(test)]
mod serving_reached {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use serde_json::json;
    use tempfile::TempDir;
    use timber_seams::Revision;

    use super::*;
    use crate::profiles::drive_store::drive::client::Starter;
    use crate::profiles::drive_store::drive::protocol::PROTOCOL;
    use crate::profiles::drive_store::drive::reach::cannot_end;
    use crate::profiles::drive_store::drive::stand_in::{
        hearing, hello, refusal, waiting, Does, StandIn,
    };
    use crate::profiles::loopback::Loopback;

    /// What a sync of the timber `version` answers of the process, where one
    /// that says `said` and does `does` runs: the process as it was found,
    /// how often one was started, and what was said beside the answer.
    struct Reached {
        found: SeamResult<Serving>,
        starts: usize,
        said: Vec<String>,
        heard: Vec<String>,
    }

    fn reached(
        version: &'static str,
        said: serde_json::Value,
        does: impl Fn(&str) -> Does + Send + Sync + 'static,
    ) -> Reached {
        let dir = TempDir::new().unwrap();
        let host = Host::of_state(&dir.path().join("state/timber"));
        std::fs::create_dir_all(&host.state).unwrap();
        let checkout: PathBuf = dir.path().join("app");
        git2::Repository::init(&checkout).unwrap();
        let address = Loopback::start(|_| {
            let serving = json!({ "serving": "timber", "revision": "4f2a9c1", "pid": 7 });
            (200, serving.to_string())
        });
        let at: SocketAddr = address
            .address()
            .trim_start_matches("http://")
            .parse()
            .unwrap();
        let old = StandIn::start(&host.state, said, None, does);
        let synced = CheckoutSynced {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            entries: Vec::new(),
            not_taken: Vec::new(),
            lacking: None,
            layouts: Vec::new(),
            served: BTreeMap::from([(Ecosystem::new("eco"), Ok("http://at".into()))]),
            unknown_keys: Vec::new(),
        };
        let repository = Ok(RepositoryName {
            owner: "acme".into(),
            name: "app".into(),
        });
        let starts = Arc::new(AtomicUsize::new(0));
        let (say, words) = hearing();
        let reach = |host: &Host| {
            let (counted, state) = (Arc::clone(&starts), host.state.clone());
            let kept = std::sync::Mutex::new(Vec::new());
            let start: Starter = Arc::new(move || {
                counted.fetch_add(1, Ordering::SeqCst);
                let next = StandIn::start(&state, hello(PROTOCOL, version, false), None, |_| {
                    refusal("it is asked nothing")
                });
                kept.lock().unwrap().push(next);
                Ok(())
            });
            Reaching::new(&host.state, start)
                .of_version(version)
                .waiting(Duration::from_secs(20))
                .saying(say)
        };
        let found = serving(
            &synced,
            &repository,
            &crate::profiles::drive_store::drive::open::local(),
            &Ok(host),
            &checkout,
            at,
            reach,
        );
        let said = words.lock().unwrap().clone();
        Reached {
            found: found.expect("a layout is served"),
            starts: starts.load(Ordering::SeqCst),
            said,
            heard: old.heard(),
        }
    }

    #[test]
    fn by_a_newer_timber_is_a_process_of_its_own() {
        let reached = reached("0.51.0", hello(PROTOCOL, "0.50.0", false), |_| waiting(&[]));
        assert_eq!(reached.found.unwrap().pid, 7);
        assert_eq!(reached.starts, 1);
        assert_eq!(reached.heard.len(), 1);
    }

    #[test]
    fn by_an_older_timber_is_the_process_as_it_is() {
        let reached = reached("0.50.0", hello(PROTOCOL, "0.51.0", false), |_| {
            refusal("it runs on")
        });
        assert_eq!(reached.found.unwrap().pid, 7);
        assert_eq!(reached.starts, 0);
        assert_eq!(reached.heard, Vec::<String>::new());
    }

    /// What answers at the address is then another home's.
    #[test]
    fn of_a_home_that_has_not_the_address_is_unreadable_saying_who_has_it() {
        let mut said = hello(PROTOCOL, "0.51.0", false);
        said["address_taken"] = json!("timber");
        let reached = reached("0.51.0", said, |_| refusal("it runs on"));
        match reached.found {
            Err(SeamError::Unreadable(u)) => {
                let said = u.said.unwrap();
                assert!(said.contains("another user or home"), "{said}");
            }
            other => panic!("the process was found: {other:?}"),
        }
        assert_eq!(reached.starts, 0);
        assert_eq!(reached.heard, Vec::<String>::new());
    }

    #[test]
    fn of_an_older_protocol_is_used_with_the_words() {
        let reached = reached("0.51.0", hello(8, "", false), |_| {
            refusal("it reads no such ask")
        });
        assert_eq!(reached.found.unwrap().pid, 7);
        assert_eq!(reached.starts, 0);
        assert_eq!(reached.said, [cannot_end()]);
    }
}
