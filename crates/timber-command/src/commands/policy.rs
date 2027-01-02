//! `timber policy`: the policy in force at the governed branch's landed
//! head, the one table the givens and the repository's file make, as the
//! policy seam answers it: what acceptance and a layout require, and
//! every channel, the givens beside the repository's own, with how each
//! moves, whether a following one takes prereleases, the claims it
//! requires, its promoters and who may ask for it; what starts a publish,
//! with the project and the region of a build in AWS, or that the policy
//! names nothing that does (a-publish-names-what-runs-it-as-an-apply-does);
//! and beneath the channels each
//! given held off, with how it would move and the line that switches it
//! on, from the same channels answer
//! (a-channel-is-its-component-and-its-name,
//! offering-is-never-trusting). Beneath what acceptance and a layout
//! require it says how long cache entries are kept from their push, and
//! whether that is the givens' time or the file's, or the answer that
//! was not one
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed), and
//! beneath that each trust domain the policy pins, by the root that pins
//! it, with each signer of every machine of it beneath, or that it pins
//! none (a-policy-pins-its-trust-domain-by-its-first-entry,
//! a-policy-signer-names-every-machine-of-its-domain-for-reports). A
//! claim asked of built artifacts alone is shown so
//! (a-versions-notes-are-rendered-by-the-version-rules-tool). Who signs
//! a person's move of each channel is its counted approvers, and beneath
//! the channels each change of them that waits is shown with who may sign
//! it, the statement and the bytes to sign in its JSON
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
//! It is bound as status is, to the landing, the policy and the drive store's
//! signed policies, shown as last read where the drive store answers them so,
//! every signer profile verify-only to tell them; it binds no store, signs
//! nothing and writes nothing
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
//!
//! `timber policy --signed <path>` records a member's signed policy: the
//! file DSSE's JSON, read as `timber promote --signed` reads a signed move
//! ([`signed_file`]), and handed to the core, which holds it through the
//! drive store only where it would count; a file that is no such envelope is
//! unreadable naming it, and the core is not asked
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
//! It says whether the signed policy counts for good or waits for its
//! store's head, and exits 0 either way
//! (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//! It reads the asker's time from the clock and hands it to the core.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Args;
use timber_core::counted::{self, PolicyHeld, SignedPolicyAsk};
use timber_core::{also, in_force, ChannelInForce, InForce, InForceAsk, Waits};
use timber_seams::{
    AskedOf, Branch, ChannelId, DeclaredChannel, HeldChannel, Keeping, NamedSigner, PinnedDomain,
    Read, ReleaseBinding, Required, RequiredClaim, SeamError, SeamResult, StartedBy, UnknownKey,
};
use timber_verify::policy::CODEBUILD;

use crate::commands::{now, signed_file};
use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct PolicyArgs {
    /// The branch whose landed head holds the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// Record the policy a member signed: a DSSE envelope in JSON holding
    /// the statement `timber policy --json` answered and the signature of
    /// the member's key.
    #[arg(long)]
    pub signed: Option<PathBuf>,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else the one that keeps
    /// this repository, else this computer's default drive.
    #[arg(long)]
    pub drive: Option<String>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// The policy in force asked over `binding` in the repository at `at`:
/// exit 0 whenever an answer is made, each part carrying its own, and the
/// answer's own code where the branch's head cannot be read or has not
/// landed. With `--signed`, the signed policy recorded: exit 0 where it is
/// held, 1 where it is refused and 3 where it cannot be read.
pub fn run(
    args: &PolicyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    if let Some(path) = &args.signed {
        let drive = binding.as_ref().ok().map(|b| &b.drive);
        let answer =
            signed_file::read(path).and_then(|envelope| record(args, binding, at, envelope));
        let warnings = render::warnings_of(binding);
        let _ = if args.json {
            render::json_warned(out, &answer, drive, &warnings)
        } else {
            held_text(out, &answer)
                .and_then(|()| render::warning_lines(out, &warnings))
                .and_then(|()| render::drive_line(out, drive))
        };
        return render::exit(&answer);
    }
    let answer = ask(args, binding, at);
    let _ = match (&answer, args.json) {
        (_, true) => render::json(out, &answer),
        (Ok(in_force), false) => text(out, in_force),
        (Err(not), false) => render::not(out, "", not),
    };
    render::exit(&answer)
}

fn ask(args: &PolicyArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<InForce> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    in_force(
        &binding.seams,
        &history,
        &InForceAsk {
            branch: Branch::new(&args.branch),
        },
    )
}

/// The signed policy a member signed, `envelope`, recorded on the branch
/// `args` names.
fn record(
    args: &PolicyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    envelope: timber_seams::Envelope,
) -> SeamResult<PolicyHeld> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    counted::record(
        &binding.seams,
        &history,
        &SignedPolicyAsk {
            branch: Branch::new(&args.branch),
            envelope,
            at: now(),
        },
    )
}

/// A signed policy recorded, as a person reads it: the revision and the
/// policy's digest it is over, the member who signed it and each channel
/// and each installation it counts for, how it stands beneath it, then each key that a policy it
/// rests on was read without; or its refusal, naming who may sign each
/// change that waits.
fn held_text(out: &mut dyn Write, answer: &SeamResult<PolicyHeld>) -> io::Result<()> {
    match answer {
        Ok(held) => {
            writeln!(
                out,
                "the policy at {}, {}, signed by {}, held: it counts for {}\n  {}",
                held.revision,
                held.policy,
                held.signer,
                held.channels
                    .iter()
                    .map(ToString::to_string)
                    .chain(
                        held.installations
                            .iter()
                            .map(|installation| format!("the installation {installation}"))
                    )
                    .collect::<Vec<_>>()
                    .join(", "),
                held.stands
            )?;
            render::left_out(out, "", &held.unknown_keys)
        }
        Err(not) => render::not(out, "", not),
    }
}

/// The line acceptance is shown under: `acceptance`, and, where the
/// landed head's landing names another revision as the one that judged it,
/// that the claims were read there
/// (each-check-of-a-move-works-out-the-acceptance).
fn acceptance_line(in_force: &InForce) -> String {
    let (at, head) = (&in_force.acceptance_at, &in_force.revision);
    if at == head {
        return "acceptance".into();
    }
    format!("acceptance, read at {at}, which judged {head}")
}

fn text(out: &mut dyn Write, in_force: &InForce) -> io::Result<()> {
    writeln!(out, "{} at {}", in_force.branch, in_force.revision)?;
    writeln!(out)?;
    writeln!(out, "{}", acceptance_line(in_force))?;
    required(out, &in_force.acceptance)?;
    writeln!(out, "layout")?;
    required(out, &in_force.layout)?;
    release(out, &in_force.release)?;
    cache(out, &in_force.cache)?;
    domains(out, &in_force.domains, &in_force.layout)?;
    writeln!(out)?;
    writeln!(out, "channels")?;
    let channels = match &in_force.channels {
        Ok(channels) => channels,
        Err(not) => {
            render::not(out, "  ", not)?;
            return left_out(out, &in_force.unknown_keys, &[]);
        }
    };
    for channel in &channels.in_force {
        self::channel(out, channel)?;
    }
    if !channels.held.is_empty() {
        writeln!(out)?;
        writeln!(out, "held off")?;
        for held in &channels.held {
            self::held(out, held)?;
        }
    }
    signed_policies(out, &in_force.signed_policies)?;
    waiting(out, &channels.in_force)?;
    left_out(out, &in_force.unknown_keys, &channels.in_force)
}

/// Each key of `keys`, which the policy that acceptance was read from was
/// read without, and each that a channel's counted policy, an earlier one,
/// was, once for every channel that it counts for
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
fn left_out(
    out: &mut dyn Write,
    keys: &[UnknownKey],
    channels: &[ChannelInForce],
) -> io::Result<()> {
    let mut keys = keys.to_vec();
    for counted in channels.iter().filter_map(|c| c.counted.as_ref().ok()) {
        also(&mut keys, counted.unknown_keys.clone());
    }
    if !keys.is_empty() {
        writeln!(out)?;
    }
    render::left_out(out, "", &keys)
}

/// How the drive store's signed policies were read, where it is not from the
/// source: as last read, saying when, with the drive store's words, or the
/// answer that was not one
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
fn signed_policies(out: &mut dyn Write, read: &SeamResult<Read>) -> io::Result<()> {
    match read {
        Ok(Read::Source) => Ok(()),
        Ok(Read::Kept { at, said } | Read::Merged { at, said }) => {
            writeln!(out)?;
            writeln!(out, "signed policies as last read {}", render::utc(*at))?;
            writeln!(out, "  {said}")
        }
        Err(not) => {
            writeln!(out)?;
            writeln!(out, "signed policies")?;
            render::not(out, "  ", not)
        }
    }
}

/// Each change of a channel's approvers that waits, by the head's
/// revision and the policy's digest there, and for each channel what it
/// adds, removes or changes and who may sign it
/// (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
fn waiting(out: &mut dyn Write, channels: &[ChannelInForce]) -> io::Result<()> {
    let mut heads: Vec<(&Waits, Vec<(&ChannelId, &Waits)>)> = Vec::new();
    for channel in channels {
        let Some(waits) = channel.counted.as_ref().ok().and_then(|c| c.waits.as_ref()) else {
            continue;
        };
        let at = (&waits.revision, &waits.over.policy);
        match heads
            .iter_mut()
            .find(|(head, _)| (&head.revision, &head.over.policy) == at)
        {
            Some((_, each)) => each.push((&channel.channel.channel, waits)),
            None => heads.push((waits, vec![(&channel.channel.channel, waits)])),
        }
    }
    for (head, each) in heads {
        writeln!(out)?;
        writeln!(
            out,
            "changes that wait at {}, the policy {}",
            head.revision, head.over.policy
        )?;
        for (channel, waits) in each {
            writeln!(out, "  {channel} {}", render::changed(waits))?;
        }
    }
    Ok(())
}

/// What starts a publish: a CI service, a kind or a scheduler by its name,
/// `codebuild` with its project and its region; or that the policy names
/// nothing, and what then runs `timber publish`; or the answer that was not
/// one (a-publish-names-what-runs-it-as-an-apply-does).
fn release(out: &mut dyn Write, answer: &SeamResult<ReleaseBinding>) -> io::Result<()> {
    let release = match answer {
        Ok(release) => release,
        Err(not) => {
            writeln!(out, "what starts a publish")?;
            return render::not(out, "  ", not);
        }
    };
    let started_by = match &release.publish {
        None => {
            return writeln!(
                out,
                "names nothing that starts a publish: a workflow of the repository, a scheduler or a person runs timber publish"
            )
        }
        Some(StartedBy::Ci(service)) => match &release.codebuild {
            Some(build) if service == CODEBUILD => format!(
                "the CI service {service}, the project {} in {}",
                build.project, build.region
            ),
            _ => format!("the CI service {service}"),
        },
        Some(StartedBy::Kind(kind)) => format!("the kind {kind}"),
        Some(StartedBy::Schedule(scheduler)) => format!("the scheduler {scheduler}"),
    };
    writeln!(out, "a publish is started by {started_by}")
}

/// How long cache entries are kept from their push, and whether the
/// givens or the file says so; or the answer that was not one
/// (absent-refused-and-unreadable-are-three-answers,
/// prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn cache(out: &mut dyn Write, answer: &SeamResult<Keeping>) -> io::Result<()> {
    match answer {
        Ok(keeping) => render::kept(out, keeping),
        Err(not) => {
            writeln!(out, "cache entries")?;
            render::not(out, "  ", not)
        }
    }
}

/// Each trust domain the policy pins, by the root that pins it, as
/// `local pins sha256:9be0…`, and beneath it each signer of `layout`'s
/// answer that names every machine of it, as `every machine of it reports
/// through machines`, since the layout's text names its signers by their
/// names alone; or that it pins none; or the answer that was not one
/// (a-policy-pins-its-trust-domain-by-its-first-entry,
/// a-policy-signer-names-every-machine-of-its-domain-for-reports).
fn domains(
    out: &mut dyn Write,
    answer: &SeamResult<Vec<PinnedDomain>>,
    layout: &SeamResult<Required>,
) -> io::Result<()> {
    let signers = match layout {
        Ok(Required::Layout { signers, .. }) => signers.as_slice(),
        _ => &[],
    };
    match answer {
        Ok(pinned) if pinned.is_empty() => writeln!(out, "pins no trust domain"),
        Ok(pinned) => {
            writeln!(out, "trust domains")?;
            for pin in pinned {
                writeln!(out, "  {} pins {}", pin.root, pin.domain)?;
                let every = signers.iter().filter(|signer| {
                    signer
                        .machines
                        .as_ref()
                        .is_some_and(|machines| machines.root == pin.root)
                });
                for signer in every {
                    writeln!(out, "    every machine of it reports through {}", signer.id)?;
                }
            }
            Ok(())
        }
        Err(not) => {
            writeln!(out, "trust domains")?;
            render::not(out, "  ", not)
        }
    }
}

/// How a channel moves, or would once switched on, in the words the
/// channels are shown with, the gate's: its policy, then `bound to
/// <channel>` where it is bound, then `prereleases too` where it takes
/// them, as `auto`, `manual, bound to beta` or `auto, prereleases too`
/// (every-tools-policy-spells-a-gate-with-require-policy-and-approvers).
fn moves(channel: &DeclaredChannel) -> String {
    let mut words = channel.policy.to_string();
    if let Some(to) = &channel.promotes_from {
        words.push_str(&format!(", bound to {to}"));
    }
    if channel.prereleases {
        words.push_str(", prereleases too");
    }
    words
}

/// One given held off, spelled, how it would move, and the line that
/// switches it on, as the policy words it.
fn held(out: &mut dyn Write, held: &HeldChannel) -> io::Result<()> {
    writeln!(
        out,
        "  {}, {}, switch on with {}",
        held.channel.channel,
        moves(&held.channel),
        held.switch
    )
}

/// The claims an audience requires, by kind, its check and its signers,
/// in the order the verdict reads them; or its own answer
/// (absent-refused-and-unreadable-are-three-answers).
fn required(out: &mut dyn Write, answer: &SeamResult<Required>) -> io::Result<()> {
    match answer {
        Ok(required) if required.claims().is_empty() => writeln!(out, "  requires no claim"),
        Ok(required) => {
            for required in required.claims() {
                writeln!(out, "  {}", claim(required))?;
            }
            Ok(())
        }
        Err(not) => render::not(out, "  ", not),
    }
}

/// One channel, spelled, and how it moves, its policy first; then the
/// claims its policy
/// requires, its promoters, who may sign the policy's move of it, and who
/// may sign a person's move of it: a member of the teams its counted
/// approvers name, which timber does not read, so no one counts
/// (a-gate-counts-an-approval-only-from-its-teams), or any member that
/// may claim a promotion where they name none
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// only-the-gate-accepts-or-promotes,
/// a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it),
/// or its policy's or its counted policy's own answer
/// (absent-refused-and-unreadable-are-three-answers).
fn channel(out: &mut dyn Write, channel: &ChannelInForce) -> io::Result<()> {
    writeln!(
        out,
        "  {}, {}",
        channel.channel.channel,
        moves(&channel.channel)
    )?;
    match &channel.required {
        Ok(policy) => {
            let claims: Vec<String> = policy.claims().iter().map(claim).collect();
            if claims.is_empty() {
                writeln!(out, "    requires no claim")?;
            } else {
                writeln!(out, "    requires {}", claims.join(", then "))?;
            }
            writeln!(out, "    promoted by {}", signers(policy.promoted_by()))?;
            let counted = match &channel.counted {
                Ok(counted) => counted,
                Err(not) => {
                    writeln!(out, "    signed for a person by")?;
                    return render::not(out, "      ", not);
                }
            };
            let approvers = match counted.approvers.named() {
                None | Some([]) => "any member that may claim a promotion".to_string(),
                Some(teams) => format!(
                    "a member of {}, and timber reads no team's members, so no one counts",
                    render::ids(teams)
                ),
            };
            writeln!(out, "    signed for a person by {approvers}")
        }
        Err(not) => render::not(out, "    ", not),
    }
}

/// One claim required, in its kind's words: a verdict of its check, a
/// test of its suite on its installation, each part where it names it, a
/// report of its installation, and a soak as `soak of <installation> for
/// <soak time>`; then the signers that may make it, and that it is asked
/// of built artifacts alone, or of the version once, where the policy says
/// so, nothing where it is asked of every artifact
/// (a-versions-notes-are-rendered-by-the-version-rules-tool,
/// a-soak-names-an-installation-and-a-duration-in-timber-and-weir).
fn claim(claim: &RequiredClaim) -> String {
    let asked = match claim.asked_of {
        AskedOf::Every => "",
        AskedOf::Built => ", of built artifacts alone",
        AskedOf::Version => ", of the version once",
    };
    format!("{} by {}{asked}", claim.words(), signers(&claim.signers))
}

/// Signers by their names, or no signer.
fn signers(signers: &[NamedSigner]) -> String {
    if signers.is_empty() {
        return "no signer".into();
    }
    signers
        .iter()
        .map(|s| s.id.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use serde_json::{json, Value};
    use timber_core::ChannelsInForce;
    use timber_seams::{Audience, ChannelId, ChannelName, Revision, Seam, Source};
    use timber_verify::profiles::signer::host_key::pae;

    use super::*;
    use crate::commands::command_line::{acme, alice_waits, signed_file, Host, ALICE, MEMBER};

    fn shown(cache: SeamResult<Keeping>) -> String {
        shown_with(cache, Ok(vec![]))
    }

    fn shown_with(cache: SeamResult<Keeping>, domains: SeamResult<Vec<PinnedDomain>>) -> String {
        text_of(&in_force(cache, domains))
    }

    fn shown_judged(
        cache: SeamResult<Keeping>,
        acceptance_at: &str,
        claims: Vec<RequiredClaim>,
    ) -> String {
        shown_without(cache, acceptance_at, claims, vec![])
    }

    /// The policy at `4f2a9c1`, acceptance requiring `claims` as read at
    /// `acceptance_at` without `keys`.
    fn shown_without(
        cache: SeamResult<Keeping>,
        acceptance_at: &str,
        claims: Vec<RequiredClaim>,
        unknown_keys: Vec<UnknownKey>,
    ) -> String {
        text_of(&InForce {
            acceptance_at: Revision::new(acceptance_at),
            acceptance: Ok(Required::Acceptance { claims }),
            unknown_keys,
            ..in_force(cache, Ok(vec![]))
        })
    }

    /// The policy in force pinning `domains`, its layout carrying
    /// `signers`.
    fn laid_out(domains: Vec<PinnedDomain>, signers: Vec<NamedSigner>) -> InForce {
        InForce {
            layout: Ok(Required::Layout {
                claims: vec![],
                given: true,
                signers,
            }),
            ..in_force(kept(), Ok(domains))
        }
    }

    fn text_of(in_force: &InForce) -> String {
        let mut out = Vec::new();
        text(&mut out, in_force).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn in_force(cache: SeamResult<Keeping>, domains: SeamResult<Vec<PinnedDomain>>) -> InForce {
        InForce {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            acceptance_at: Revision::new("4f2a9c1"),
            acceptance: Ok(Required::Acceptance { claims: vec![] }),
            layout: Err(SeamError::absent(
                &Source::new(Seam::Policy, "policy file"),
                "policy for layout in .config/timber.toml",
            )),
            release: Ok(ReleaseBinding::default()),
            cache,
            domains,
            channels: Ok(ChannelsInForce {
                in_force: vec![],
                held: vec![],
            }),
            signed_policies: Ok(timber_seams::Read::Source),
            unknown_keys: vec![],
        }
    }

    fn kept() -> SeamResult<Keeping> {
        Ok(Keeping {
            seconds: 2_592_000,
            given: true,
        })
    }

    // Requirement: timber policy shows what starts a publish

    /// The policy in force naming `publish`, with a build in AWS named
    /// beside it; its text and its JSON.
    fn releasing(publish: Option<StartedBy>) -> (String, Value) {
        let answer = InForce {
            release: Ok(ReleaseBinding {
                publish,
                codebuild: Some(timber_seams::CodeBuild {
                    project: "acme-pool-release".into(),
                    region: "us-west-2".into(),
                }),
            }),
            ..in_force(kept(), Ok(vec![]))
        };
        let text = text_of(&answer);
        (text, timber_core::answer_json(&Ok::<_, SeamError>(answer)))
    }

    /// A build in AWS is shown with its project and its region, and the
    /// JSON's `publish` is the file's own form.
    #[test]
    fn release_by_a_build_in_aws_is_shown_with_its_project() {
        let (text, json) = releasing(Some(StartedBy::Ci("codebuild".into())));
        insta::assert_snapshot!(text, @r"
        main at 4f2a9c1

        acceptance
          requires no claim
        layout
          the policy (policy file) holds no policy for layout in .config/timber.toml
        a publish is started by the CI service codebuild, the project acme-pool-release in us-west-2
        cache entries are kept 30d from their push (given)
        pins no trust domain

        channels
        ");
        insta::assert_snapshot!(json["value"]["publish"], @r#"{"ci":"codebuild"}"#);
    }

    /// Every other binding is shown by its name alone.
    #[test]
    fn release_by_each_other_binding_is_shown_by_its_name() {
        let shown = [
            StartedBy::Ci("github-actions".into()),
            StartedBy::Kind("timber/publish".into()),
            StartedBy::Schedule("launchd".into()),
        ]
        .map(|publish| {
            let (text, json) = releasing(Some(publish));
            let line = text
                .lines()
                .find(|line| line.starts_with("a publish is started by"))
                .expect("a line of what starts a publish");
            format!("{line}\n{}", json["value"]["publish"])
        });
        insta::assert_snapshot!(shown.join("\n"), @r#"
        a publish is started by the CI service github-actions
        {"ci":"github-actions"}
        a publish is started by the kind timber/publish
        {"kind":"timber/publish"}
        a publish is started by the scheduler launchd
        {"schedule":"launchd"}
        "#);
    }

    /// A policy that names nothing says what runs `timber publish` then, and
    /// its JSON holds no `publish`.
    #[test]
    fn release_of_a_policy_that_names_nothing_says_so() {
        let (text, json) = releasing(None);
        insta::assert_snapshot!(text, @r"
        main at 4f2a9c1

        acceptance
          requires no claim
        layout
          the policy (policy file) holds no policy for layout in .config/timber.toml
        names nothing that starts a publish: a workflow of the repository, a scheduler or a person runs timber publish
        cache entries are kept 30d from their push (given)
        pins no trust domain

        channels
        ");
        assert_eq!(json["value"].get("publish"), None, "{json}");
    }

    /// The answer that was not one is shown in its own words, and stands as
    /// `publish` in the JSON.
    #[test]
    fn release_that_cannot_be_read_is_shown_in_its_words() {
        let not = SeamError::unreadable(
            &Source::new(Seam::Policy, "policy file"),
            ".config/timber.toml at 4f2a9c1",
            Some("[publish] names no runs".into()),
        );
        let answer = InForce {
            release: Err(not),
            ..in_force(kept(), Ok(vec![]))
        };
        let text = text_of(&answer);
        assert!(text.contains("\nwhat starts a publish\n"), "{text}");
        assert!(text.contains("[publish] names no runs"), "{text}");
        let json = timber_core::answer_json(&Ok::<_, SeamError>(answer));
        let error = &json["value"]["publish"]["error"];
        assert_eq!(error["kind"], "unreadable", "{json}");
        assert_eq!(error["said"], "[publish] names no runs", "{json}");
    }

    #[test]
    fn acceptance_names_the_revision_that_judged_the_head() {
        let shown = shown_judged(kept(), "7b0e3d9", vec![]);
        assert!(
            shown.contains("\nacceptance, read at 7b0e3d9, which judged 4f2a9c1\n"),
            "{shown}"
        );
    }

    #[test]
    fn unknown_key_at_the_revision_that_judged_the_head_is_a_line() {
        let key = UnknownKey {
            revision: Revision::new("7b0e3d9"),
            table: Some("[acceptance]".into()),
            key: "requir".into(),
            instead: Some("require".into()),
        };
        let shown = shown_without(kept(), "7b0e3d9", vec![], vec![key]);
        assert!(
            shown.ends_with(
                "\n\nleft out of the policy at 7b0e3d9: [acceptance] requir, which timber does \
                 not know (require is the closest)\n"
            ),
            "{shown}"
        );
    }

    #[test]
    fn acceptance_at_the_heads_own_revision_is_shown_as_before() {
        let shown = shown_judged(kept(), "4f2a9c1", vec![]);
        assert!(
            shown.contains("\nacceptance\n  requires no claim\n"),
            "{shown}"
        );
    }

    #[test]
    fn acceptance_shows_a_claim_with_no_signer_left() {
        let provenance = RequiredClaim {
            kind: timber_seams::ClaimKind::Provenance,
            check: None,
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![],
            asked_of: AskedOf::Every,
        };
        let shown = shown_judged(kept(), "7b0e3d9", vec![provenance]);
        assert!(shown.contains("\n  provenance by no signer\n"), "{shown}");
    }

    #[test]
    fn length_of_time_keeping_is_in_the_text_beside_who_says_it() {
        let given = shown(Ok(Keeping {
            seconds: 2_592_000,
            given: true,
        }));
        let (above, below) = given
            .split_once("cache entries are kept 30d from their push (given)\n")
            .expect(&given);
        assert!(
            above.contains("acceptance") && above.contains("layout"),
            "{given}"
        );
        assert!(below.contains("channels"), "{given}");

        let written = shown(Ok(Keeping {
            seconds: 129_600,
            given: false,
        }));
        assert!(
            written.contains("cache entries are kept 36h from their push (written)\n"),
            "{written}"
        );

        let not = SeamError::unreadable(
            &Source::new(Seam::Policy, "policy file"),
            ".config/timber.toml at 4f2a9c1",
            Some("[cache] names keep, and [cache] holds expire_after alone".into()),
        );
        let unread = shown(Err(not.clone()));
        let mut words = Vec::new();
        render::not(&mut words, "  ", &not).unwrap();
        let words = String::from_utf8(words).unwrap();
        assert!(
            unread.contains(&format!("cache entries\n{words}")),
            "{unread}"
        );
    }

    const LOCAL: &str = "sha256:9be0c1a4e1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100ffee";

    fn local() -> PinnedDomain {
        PinnedDomain {
            root: "local".into(),
            domain: timber_seams::Digest::parse(LOCAL).unwrap(),
        }
    }

    /// Beneath the keeping time, each root that pins a trust domain with
    /// its digest, and the JSON's `domains` the core's answer value for
    /// value (command-line: Policy shows the trust domains it pins).
    #[test]
    fn a_pinned_domain_is_shown_beneath_the_keeping_time() {
        let shown = shown_with(kept(), Ok(vec![local()]));
        let (_, below) = shown
            .split_once("cache entries are kept 30d from their push (given)\n")
            .expect(&shown);
        assert!(
            below.starts_with(&format!("trust domains\n  local pins {LOCAL}\n")),
            "{shown}"
        );

        let answer = in_force(kept(), Ok(vec![local()]));
        let json = timber_core::answer_json(&Ok::<_, SeamError>(answer));
        assert_eq!(
            json["value"]["domains"],
            serde_json::json!({ "answer": "ok", "value": [{ "root": "local", "domain": LOCAL }] }),
            "{json}"
        );
    }

    /// A policy that pins no trust domain says so, and its JSON's
    /// `domains` is an empty list (command-line: Policy shows the trust
    /// domains it pins).
    #[test]
    fn a_policy_that_pins_no_domain_says_so() {
        let shown = shown_with(kept(), Ok(vec![]));
        assert!(
            shown.contains(
                "cache entries are kept 30d from their push (given)\npins no trust domain\n"
            ),
            "{shown}"
        );
        let json = timber_core::answer_json(&Ok::<_, SeamError>(in_force(kept(), Ok(vec![]))));
        assert_eq!(
            json["value"]["domains"],
            serde_json::json!({ "answer": "ok", "value": [] }),
            "{json}"
        );

        let not = SeamError::unreadable(
            &Source::new(Seam::Policy, "policy file"),
            ".config/timber.toml at 4f2a9c1",
            Some("[roots.local] names both trusted_root and domain".into()),
        );
        let unread = shown_with(kept(), Err(not.clone()));
        let mut words = Vec::new();
        render::not(&mut words, "  ", &not).unwrap();
        let words = String::from_utf8(words).unwrap();
        assert!(
            unread.contains(&format!("trust domains\n{words}")),
            "{unread}"
        );
    }

    /// The signer of every machine of the root `local`.
    fn every_machine() -> NamedSigner {
        NamedSigner {
            id: timber_seams::SignerId::new("machines"),
            verified_by: "local".into(),
            kinds: vec![timber_seams::ClaimKind::Report],
            checks: vec![],
            root: None,
            machines: Some(timber_seams::Machines {
                root: "local".into(),
                domain: timber_seams::Digest::parse(LOCAL).unwrap(),
                machine: None,
            }),
            installations: None,
        }
    }

    /// A host key's listing that may report.
    fn deployer() -> NamedSigner {
        NamedSigner {
            id: timber_seams::SignerId::new("deployer"),
            verified_by: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDep deployer@box".into(),
            kinds: vec![timber_seams::ClaimKind::Report],
            checks: vec![],
            root: None,
            machines: None,
            installations: None,
        }
    }

    /// Beneath the root `local`, every machine of its domain reporting
    /// through `machines`, and the JSON's layout signer `machines` naming
    /// the root and the digest, the core's answer value for value
    /// (command-line: Policy shows each signer of every machine under its
    /// root).
    #[test]
    fn policy_shows_every_machine_of_a_root_beneath_it() {
        let home = PinnedDomain {
            root: "home".into(),
            domain: timber_seams::Digest::of(b"home's first entry"),
        };
        let answer = laid_out(
            vec![home.clone(), local()],
            vec![deployer(), every_machine()],
        );
        let shown = text_of(&answer);
        assert!(
            shown.contains(&format!(
                "trust domains\n  home pins {}\n  local pins {LOCAL}\n    every machine of it reports through machines\n\n",
                home.domain
            )),
            "{shown}"
        );
        let json = timber_core::answer_json(&Ok::<_, SeamError>(answer));
        let signers = &json["value"]["layout"]["value"]["layout"]["signers"];
        assert_eq!(
            signers[1]["machines"],
            serde_json::json!({ "root": "local", "domain": LOCAL }),
            "{json}"
        );
        assert_eq!(signers[0].get("machines"), None, "{json}");
    }

    /// A root that no signer of every machine names shows nothing beneath
    /// it, as before (command-line: Policy shows each signer of every
    /// machine under its root).
    #[test]
    fn policy_shows_nothing_beneath_a_root_no_signer_of_every_machine_names() {
        let shown = text_of(&laid_out(vec![local()], vec![deployer()]));
        assert!(
            shown.contains(&format!(
                "trust domains\n  local pins {LOCAL}\n\nchannels\n"
            )),
            "{shown}"
        );
    }

    // Requirement: Policy records a signed policy given as a DSSE envelope

    /// The policy at `head`, whose signature is about `over`, signed by the key
    /// of the person whose principal is `principal`, as the cloud's page writes
    /// it; its path.
    fn signed_policy(
        host: &Host,
        head: &Revision,
        over: &timber_seams::SignedOver,
        principal: &str,
    ) -> PathBuf {
        let origin = timber_seams::Origin {
            address: Some(timber_fakes::address()),
            branch: None,
        };
        let statement = counted::statement(head, over, &origin);
        signed_file(host, &statement.payload, principal)
    }

    /// `casey`, `stable`'s counted approver, signed the policy at the head
    /// adding `alice`: `timber policy --signed` prints the head's revision,
    /// the policy's digest, `casey` and `stable`, the drive store holds it, and
    /// the exit is 0.
    #[test]
    fn policy_signed_records_a_counted_approvers_signed_policy_and_exits_0() {
        let host = Host::new();
        let (head, over) = alice_waits(&host);
        let path = signed_policy(&host, &head, &over, MEMBER);
        let (code, printed) = host.run(&["policy", "--signed", path.to_str().unwrap()]);
        assert_eq!(code, 0, "{printed}");
        for named in [
            head.as_str(),
            over.policy.as_str(),
            "signed by casey",
            "it counts for stable",
            "it counts for good, at the ledger's entry",
        ] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        assert_eq!(host.fakes.drive_store.signed_recorded().len(), 1);
        let (code, printed) = host.run(&["policy"]);
        assert_eq!(code, 0, "{printed}");
        assert!(
            !printed.contains("changes that wait"),
            "a change still waits: {printed}"
        );
    }

    /// `alice`, who is no counted approver, signed it: refused, exit 1,
    /// naming her and, for `stable`, `casey` as who may sign; nothing held.
    #[test]
    fn policy_signed_by_a_signer_who_is_no_counted_approver_exits_1_naming_who_may_sign() {
        let host = Host::new();
        let (head, over) = alice_waits(&host);
        let member = timber_fakes::person(ALICE);
        host.fakes
            .member(&timber_seams::SignerId::new("alice"), &member, &acme());
        let path = signed_policy(&host, &head, &over, ALICE);
        let (code, printed) = host.run(&["policy", "--signed", path.to_str().unwrap()]);
        assert_eq!(code, 1, "{printed}");
        assert!(
            printed.contains("alice's signed policy counts for no channel"),
            "{printed}"
        );
        assert!(
            printed.contains("the change of stable waits for one of casey to sign it"),
            "{printed}"
        );
        assert_eq!(host.fakes.drive_store.signed_recorded(), vec![]);
    }

    /// A file that is no DSSE envelope: exit 3 naming it with the parser's
    /// words, and the core is not asked.
    #[test]
    fn policy_signed_given_a_file_that_is_no_envelope_exits_3_naming_it() {
        let host = Host::new();
        let path = host.root().join("notes.txt");
        fs::write(&path, "a release's notes, and no envelope").unwrap();
        let (drive_store, policy) = (
            host.fakes.drive_store.calls().len(),
            host.fakes.policy.calls().len(),
        );
        let (code, printed) = host.run(&["policy", "--signed", path.to_str().unwrap()]);
        assert_eq!(code, 3, "{printed}");
        assert!(printed.contains("notes.txt"), "{printed}");
        assert_eq!(
            host.fakes.drive_store.calls().len(),
            drive_store,
            "the drive store was asked"
        );
        assert_eq!(
            host.fakes.policy.calls().len(),
            policy,
            "the core was asked"
        );
    }

    /// Each change that waits gives beside its statement the bytes a person's
    /// key signs: DSSE's encoding of the statement, in base64.
    #[test]
    fn each_change_that_waits_gives_the_bytes_to_sign() {
        let host = Host::new();
        alice_waits(&host);
        let (code, printed) = host.run(&["policy", "--json"]);
        assert_eq!(code, 0, "{printed}");
        let printed: serde_json::Value = serde_json::from_str(&printed).unwrap();
        let channels = &printed["value"]["channels"]["value"]["in_force"];
        let waits = &channels[0]["counted"]["value"]["waits"];
        let payload = waits["statement"]["payload"]
            .as_str()
            .expect("the statement");
        assert_eq!(
            STANDARD
                .decode(waits["signs"].as_str().expect("the bytes"))
                .unwrap(),
            pae(timber_seams::IN_TOTO, payload.as_bytes())
        );
    }

    /// A signed policy that no head holds is held, says it waits, and exits 0;
    /// one whose key was revoked is refused naming the entry, and not held.
    #[test]
    fn a_signed_policy_says_that_it_waits_and_a_revoked_keys_is_refused() {
        let host = Host::new();
        let (head, over) = alice_waits(&host);
        let path = signed_policy(&host, &head, &over, MEMBER);
        let given = || host.run(&["policy", "--signed", path.to_str().unwrap()]);
        let key = timber_fakes::person(MEMBER).key;
        host.fakes.keys.revokes(&acme().domain, &key, 35);
        let (code, printed) = given();
        assert_eq!(code, 1, "{printed}");
        assert!(printed.contains("entry 35"), "{printed}");
        assert_eq!(host.fakes.drive_store.signed_recorded(), vec![]);

        let act = crate::commands::signed_file::read(&path).unwrap().digest();
        host.fakes
            .keys
            .holds(&acme().domain, &timber_fakes::person(MEMBER), 12);
        host.fakes
            .keys
            .stands(&act, timber_seams::keys::Standing::Waits);
        let (code, printed) = given();
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.contains("signed by casey, held")
                && printed.contains("it waits for a head of the store"),
            "{printed}"
        );
    }

    // Requirement: An answer names each key left out of the policy it read

    /// `casey` signed the policy that adds `alice`, and a later commit that
    /// keeps `alice` is the head: the older policy signed, and its path as a bundle.
    fn an_older_policy_signed(host: &Host) -> (Revision, PathBuf) {
        let (older, over) = alice_waits(host);
        fs::write(host.repo.join("site/index.html"), "<p>later</p>").unwrap();
        let head = host.commit_all("chore: a later head");
        host.fakes.landing.land(&Branch::new("main"), &head);
        let stable = Audience::Channel(ChannelId::new(None, ChannelName::new("stable")));
        let policy = &host.fakes.policy;
        let kept = timber_seams::Policy::policy_for(policy, &older, &stable).unwrap();
        policy.require_at(&head, stable, kept);
        policy.signs_over(&head, over.clone());
        let path = signed_policy(host, &older, &over, MEMBER);
        (older, path)
    }

    /// The older policy signed holds `aprovers`: `timber policy --signed` holds
    /// it, and names the key left out in its text and in its JSON.
    #[test]
    fn unknown_key_answer_of_a_signed_older_policy_names_the_key() {
        let signed = |args: &[&str]| {
            let host = Host::new();
            let (older, path) = an_older_policy_signed(&host);
            host.fakes.policy.unknown_at(
                &older,
                &[(Some("[channels.stable]"), "aprovers", Some("approvers"))],
            );
            let args = [&["policy", "--signed", path.to_str().unwrap()], args].concat();
            let (code, printed) = host.run(&args);
            assert_eq!(code, 0, "{printed}");
            assert_eq!(host.fakes.drive_store.signed_recorded().len(), 1);
            (older, printed)
        };
        let (older, text) = signed(&[]);
        let line = format!(
            "left out of the policy at {older}: [channels.stable] aprovers, which timber does not \
             know (approvers is the closest)"
        );
        assert_eq!(text.lines().filter(|l| *l == line).count(), 1, "{text}");

        let (older, json) = signed(&["--json"]);
        let json: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            json["value"]["unknown_keys"],
            json!([{
                "revision": older,
                "table": "[channels.stable]",
                "key": "aprovers",
                "instead": "approvers",
            }]),
            "{json}"
        );
    }

    /// The older policy signed holds no such key: the answer has no field and
    /// no line for one.
    #[test]
    fn unknown_key_answer_of_a_signed_older_policy_with_none_says_nothing() {
        let signed = |args: &[&str]| {
            let host = Host::new();
            let (_, path) = an_older_policy_signed(&host);
            let args = [&["policy", "--signed", path.to_str().unwrap()], args].concat();
            let (code, printed) = host.run(&args);
            assert_eq!(code, 0, "{printed}");
            printed
        };
        let text = signed(&[]);
        assert!(!text.contains("left out"), "{text}");
        let json: Value = serde_json::from_str(&signed(&["--json"])).unwrap();
        assert!(json["value"]["policy"].is_string(), "{json}");
        assert_eq!(json["value"].get("unknown_keys"), None, "{json}");
    }
}
