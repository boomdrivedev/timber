//! `timber policy`: the policy in force at the governed branch's landed
//! head, the one table the givens and the repository's file make, as the
//! policy seam answers it: what acceptance and a layout require, and
//! every channel, the givens beside the repository's own, with how each
//! moves, whether a following one takes prereleases, the claims it
//! requires, its promoters and who may ask for it; and beneath them each
//! given held off, with how it would move and the line that switches it
//! on, from the same channels answer
//! (a-channel-is-its-component-and-its-name,
//! offering-is-never-trusting). Beneath what acceptance and a layout
//! require it says how long cache entries are kept from their push, and
//! whether that is the givens' time or the file's, or the answer that
//! was not one
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed). A
//! claim asked of built artifacts alone is shown so
//! (a-versions-notes-are-rendered-by-the-version-rules-tool). Who signs
//! a person's move of each channel is its counted approvers, and beneath
//! the channels each change of them that waits is shown with who may sign
//! it, the statement to sign in its JSON
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
//! It is bound as status is, to the landing, the policy and the drive store's
//! signed policies, shown as last read where the drive store answers them so,
//! every signer profile verify-only to tell them; it binds no store, signs
//! nothing and writes nothing
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).
//!
//! `timber policy --signed <path>` records a member's signed policy: the
//! file a Sigstore bundle holding it as a DSSE envelope, read as `timber
//! promote --signed` reads a signed move, and handed to the core, which
//! holds it through the drive store only where it would count; a file that is
//! no such bundle is unreadable naming it, and the core is not asked
//! (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
//! It reads the asker's time from the clock and hands it to the core.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Args;
use timber_core::counted::{self, PolicyHeld, SignedPolicyAsk};
use timber_core::{also, in_force, ChannelInForce, InForce, InForceAsk, Waits};
use timber_seams::{
    AskedOf, Branch, ChannelId, DeclaredChannel, HeldChannel, Keeping, NamedSigner, Read, Required,
    RequiredClaim, SeamError, SeamResult, UnknownKey,
};

use crate::commands::bundle::read_bundle;
use crate::commands::now;
use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct PolicyArgs {
    /// The branch whose landed head holds the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// Record the policy a member signed: a Sigstore bundle holding the
    /// signed policy `timber policy --json` answered as a DSSE envelope.
    #[arg(long)]
    pub signed: Option<PathBuf>,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else `local`.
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
        let answer = read_bundle(path).and_then(|envelope| record(args, binding, at, envelope));
        let _ = if args.json {
            render::json_in(out, &answer, drive)
        } else {
            held_text(out, &answer).and_then(|()| render::drive_line(out, drive))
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
/// it counts for, then each key that a policy it rests on was read without;
/// or its refusal, naming who may sign each change that waits.
fn held_text(out: &mut dyn Write, answer: &SeamResult<PolicyHeld>) -> io::Result<()> {
    match answer {
        Ok(held) => {
            writeln!(
                out,
                "the policy at {}, {}, signed by {}, held: it counts for {}",
                held.revision,
                held.policy,
                held.signer,
                held.channels
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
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
    cache(out, &in_force.cache)?;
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
        Ok(Read::Kept { at, said }) => {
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

/// How long cache entries are kept from their push, and whether the
/// givens or the file says so; or the answer that was not one
/// (absent-refused-and-unreadable-are-three-answers,
/// prune-removes-each-cache-entry-once-its-keeping-time-has-passed).
fn cache(out: &mut dyn Write, answer: &SeamResult<Keeping>) -> io::Result<()> {
    match answer {
        Ok(Keeping { days, given }) => writeln!(
            out,
            "cache entries are kept {days} {} from their push ({})",
            if *days == 1 { "day" } else { "days" },
            if *given { "given" } else { "written" }
        ),
        Err(not) => {
            writeln!(out, "cache entries")?;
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
    if let Some(to) = &channel.bound_to {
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
    use timber_core::ChannelsInForce;
    use timber_seams::{Revision, Seam, Source};

    use super::*;

    fn shown(cache: SeamResult<Keeping>) -> String {
        shown_judged(cache, "4f2a9c1", vec![])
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
        keys: Vec<UnknownKey>,
    ) -> String {
        let in_force = InForce {
            branch: Branch::new("main"),
            revision: Revision::new("4f2a9c1"),
            acceptance_at: Revision::new(acceptance_at),
            acceptance: Ok(Required::Acceptance { claims }),
            layout: Err(SeamError::absent(
                &Source::new(Seam::Policy, "policy file"),
                "policy for layout in .config/timber.toml",
            )),
            cache,
            channels: Ok(ChannelsInForce {
                in_force: vec![],
                held: vec![],
            }),
            signed_policies: Ok(timber_seams::Read::Source),
            unknown_keys: keys,
        };
        let mut out = Vec::new();
        text(&mut out, &in_force).unwrap();
        String::from_utf8(out).unwrap()
    }

    fn kept() -> SeamResult<Keeping> {
        Ok(Keeping {
            days: 30,
            given: true,
        })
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
    fn the_text_says_how_long_cache_entries_are_kept() {
        let given = shown(Ok(Keeping {
            days: 30,
            given: true,
        }));
        let (above, below) = given
            .split_once("cache entries are kept 30 days from their push (given)\n")
            .expect(&given);
        assert!(
            above.contains("acceptance") && above.contains("layout"),
            "{given}"
        );
        assert!(below.contains("channels"), "{given}");

        let written = shown(Ok(Keeping {
            days: 1,
            given: false,
        }));
        assert!(
            written.contains("cache entries are kept 1 day from their push (written)\n"),
            "{written}"
        );

        let not = SeamError::unreadable(
            &Source::new(Seam::Policy, "policy file"),
            ".config/timber.toml at 4f2a9c1",
            Some("[cache] names keep, and [cache] holds keep_days alone".into()),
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
}
