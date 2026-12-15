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
//! (prune-removes-each-cache-entry-once-its-keeping-time-has-passed), and
//! beneath that each trust domain the policy pins, by the root that pins
//! it, with each signer of every machine of it beneath, or that it pins
//! none (a-policy-pins-its-trust-domain-by-its-first-entry,
//! a-policy-signer-names-every-machine-of-its-domain-for-reports). A
//! claim asked of built artifacts alone is shown so
//! (a-versions-notes-are-rendered-by-the-version-rules-tool). It is
//! bound as status is, to the landing and the policy, binds no store and
//! no signer, and writes nothing
//! (a-read-of-what-timber-holds-reaches-no-signer-and-no-target).

use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::{in_force, ChannelInForce, InForce, InForceAsk};
use timber_seams::{
    Approvers, AskedOf, Branch, DeclaredChannel, HeldChannel, Keeping, NamedSigner, PinnedDomain,
    Required, RequiredClaim, SeamError, SeamResult,
};

use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct PolicyArgs {
    /// The branch whose landed head holds the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// The policy in force asked over `binding` in the repository at `at`:
/// exit 0 whenever an answer is made, each part carrying its own, and the
/// answer's own code where the branch's head cannot be read or has not
/// landed.
pub fn run(
    args: &PolicyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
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

fn text(out: &mut dyn Write, in_force: &InForce) -> io::Result<()> {
    writeln!(out, "{} at {}", in_force.branch, in_force.revision)?;
    writeln!(out)?;
    writeln!(out, "acceptance")?;
    required(out, &in_force.acceptance)?;
    writeln!(out, "layout")?;
    required(out, &in_force.layout)?;
    cache(out, &in_force.cache)?;
    domains(out, &in_force.domains, &in_force.layout)?;
    writeln!(out)?;
    writeln!(out, "channels")?;
    match &in_force.channels {
        Ok(channels) => {
            for channel in &channels.in_force {
                self::channel(out, channel)?;
            }
            if channels.held.is_empty() {
                return Ok(());
            }
            writeln!(out)?;
            writeln!(out, "held off")?;
            for held in &channels.held {
                self::held(out, held)?;
            }
            Ok(())
        }
        Err(not) => render::not(out, "  ", not),
    }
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
/// may sign a person's move of it, each a member under its root, any
/// member that may claim a promotion where it names no approvers
/// (a-channel-move-is-signed-by-whoever-makes-it,
/// only-the-gate-accepts-or-promotes), or its policy's own answer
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
            let approvers = match policy.approvers().and_then(Approvers::named) {
                None | Some([]) => "any member that may claim a promotion".to_string(),
                Some(approvers) => members(approvers),
            };
            writeln!(out, "    signed for a person by {approvers}")
        }
        Err(not) => render::not(out, "    ", not),
    }
}

/// One claim required: its kind, its check where it is a verdict, the
/// signers that may make it, and that it is asked of built artifacts
/// alone where the policy says so, nothing where it is asked of every
/// artifact (a-versions-notes-are-rendered-by-the-version-rules-tool).
fn claim(claim: &RequiredClaim) -> String {
    let check = claim
        .check
        .as_ref()
        .map_or_else(String::new, |c| format!(" of {c}"));
    let asked = match claim.asked_of {
        AskedOf::Every => "",
        AskedOf::Built => ", of built artifacts alone",
    };
    format!(
        "{}{check} by {}{asked}",
        claim.kind.name(),
        signers(&claim.signers)
    )
}

/// Approvers by their names, each member with its member id and the root
/// it is listed under, as `chuck (member mbr_7Q2 under acme)` (143).
fn members(approvers: &[NamedSigner]) -> String {
    approvers
        .iter()
        .map(|s| match &s.root {
            Some(root) => {
                let member = s
                    .verified_by
                    .strip_suffix(&format!("@{}", root.name))
                    .unwrap_or(&s.verified_by);
                format!("{} (member {member} under {})", s.id, root.name)
            }
            None => s.id.to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ")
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
        shown_with(cache, Ok(vec![]))
    }

    fn shown_with(cache: SeamResult<Keeping>, domains: SeamResult<Vec<PinnedDomain>>) -> String {
        text_of(&in_force(cache, domains))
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
            acceptance: Ok(Required::Acceptance { claims: vec![] }),
            layout: Err(SeamError::absent(
                &Source::new(Seam::Policy, "policy file"),
                "policy for layout in .config/timber.toml",
            )),
            cache,
            domains,
            channels: Ok(ChannelsInForce {
                in_force: vec![],
                held: vec![],
            }),
        }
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

    const LOCAL: &str = "sha256:9be0c1a4e1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100ffee";

    fn kept() -> SeamResult<Keeping> {
        Ok(Keeping {
            days: 30,
            given: true,
        })
    }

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
            .split_once("cache entries are kept 30 days from their push (given)\n")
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
                "cache entries are kept 30 days from their push (given)\npins no trust domain\n"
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
}
