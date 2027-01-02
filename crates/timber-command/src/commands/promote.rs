//! `timber promote <version> --to <channel>`: a person's move of a channel
//! to a version of its component asked, checked as every check checks it
//! but for its signature, and answered for a member to sign on their own
//! device, nothing signed or appended
//! (a-yes-that-moves-a-channel-is-the-members-signed-ask); `--back` asks
//! the move to the version its head moved from. A move to a version that the
//! channel held before, by either, asks for a person's approval alone, and the
//! answer says so (offering-is-never-trusting,
//! a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved,
//! a-channel-moves-only-from-the-version-it-is-at,
//! a-channel-is-its-component-and-its-name,
//! a-promotion-is-appended-only-after-its-predecessor-is-the-head).
//!
//! `timber promote --signed <path>` records the move a member signed: the
//! file DSSE's JSON as the cloud's page writes it, holding the one signature
//! that the member's own key made ([`signed_file`]), read with no verifying;
//! the core checks it as every check does and appends it as made, and
//! nothing countersigns it
//! (a-yes-that-moves-a-channel-is-the-members-signed-ask,
//! timber-signs-only-what-its-own-party-observed). Each answer about a
//! person's move says whether it counts for good, with the ledger's entry,
//! or waits for its store's head, which the channel's name does too; a move
//! recorded that waits is recorded, and exits 0
//! (a-release-moves-only-on-a-yes-that-counts-for-good). It reads the asker's
//! time from the clock and hands it to the core, which reads none.
//!
//! The policy is the branch's newest landing's, as `timber follow` reads it.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::{ArgGroup, Args};
use timber_core::{
    promote_at, record_signed_at, takes_a_bolts_version, Asked, Followed, HeldBack, Mirrored,
    PromoteAsk, Promoted, RecordAsk, Stands, To, Waits,
};
use timber_seams::{
    Branch, ChannelId, ChannelName, Claim, ComponentName, Envelope, Moved, Promotion, SeamError,
    SeamResult, Version, REPOSITORY_COMPONENT,
};

use crate::commands::asked::{self, Moves};
use crate::commands::{now, signed_file};
use crate::{render, Binding};

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("where").required(true).args(["version", "back", "signed"])))]
pub struct PromoteArgs {
    /// The version to promote, bare of its component's prefix.
    #[arg(conflicts_with = "back")]
    pub version: Option<String>,
    /// The channel to move.
    #[arg(long, required_unless_present = "signed")]
    pub to: Option<String>,
    /// Move the channel back to the version its head moved from.
    #[arg(long)]
    pub back: bool,
    /// The version the channel is expected at; refused where it is
    /// elsewhere.
    #[arg(long)]
    pub from: Option<String>,
    /// The component the version is of; needed only where more than one
    /// is declared.
    #[arg(long)]
    pub component: Option<String>,
    /// Record the move a member signed: a DSSE envelope in JSON holding the
    /// move the ask answered and the signature of the member's key.
    #[arg(long, conflicts_with_all = ["version", "to", "back", "from", "component"])]
    pub signed: Option<PathBuf>,
    /// The branch whose newest landing holds the policy; another than the
    /// default one moves its own channel alone.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The drive whose store this command reads and records in; by
    /// default the drive `TIMBER_DRIVE` names, else the one that keeps
    /// this repository, else this computer's default drive.
    #[arg(long)]
    pub drive: Option<String>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

pub fn run(
    args: &PromoteArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let drive = binding.as_ref().ok().map(|b| &b.drive);
    let mut said = Vec::new();
    if let Some(path) = &args.signed {
        let answer = signed_file::read(path)
            .and_then(|envelope| record(args, binding, at, envelope, &mut said));
        let warnings = [said, render::warnings_of(binding)].concat();
        let _ = if args.json {
            render::json_warned(out, &answer, drive, &warnings)
        } else {
            text(out, &answer)
                .and_then(|()| render::warning_lines(out, &warnings))
                .and_then(|()| render::drive_line(out, drive))
        };
        return render::exit(&answer);
    }
    let answer = ask(args, binding, at, &mut said);
    let warnings = [said, render::warnings_of(binding)].concat();
    let _ = if args.json {
        render::json_warned(out, &answer, drive, &warnings)
    } else {
        asked_text(out, &answer)
            .and_then(|()| render::warning_lines(out, &warnings))
            .and_then(|()| render::drive_line(out, drive))
    };
    render::exit(&answer)
}

/// The move a member signed, `envelope`, recorded on the branch `args`
/// names, and to `said` as of when its policy is known, where the landing's
/// remote does not answer.
fn record(
    args: &PromoteArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    envelope: Envelope,
    said: &mut Vec<String>,
) -> SeamResult<Promoted> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let branch = Branch::new(&args.branch);
    let newest = asked::newest(binding, &history, &branch, said);
    // One that holds no move is the core's to refuse.
    let signed = Claim::from_envelope(&envelope).and_then(|c| Promotion::of(&c));
    if let (Some(signed), Ok(landed)) = (signed, &newest) {
        let moves = Moves {
            component: Some(&signed.component),
            channel: Some(&signed.channel),
            version: Some(&signed.to.version),
            policy_at: Some(landed.revision()),
        };
        asked::moves(binding, &history, &branch, moves)?;
    }
    record_signed_at(
        &binding.seams,
        &history,
        &RecordAsk {
            branch,
            envelope,
            at: now(),
        },
        newest,
    )
}

/// The move that `args` ask, `said` as [`record`] fills it, and with one line
/// where the move takes a bolt's version to a channel of the default branch's
/// ([`takes_a_bolts_version`]), before a person signs it.
fn ask(
    args: &PromoteArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    said: &mut Vec<String>,
) -> SeamResult<Asked> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let ask = PromoteAsk {
        branch: Branch::new(&args.branch),
        component: args.component.as_ref().map(ComponentName::new),
        channel: ChannelName::new(args.to.as_deref().unwrap_or_default()),
        to: args
            .version
            .as_ref()
            .map_or(To::Back, |v| To::Version(Version::new(v))),
        from: args.from.as_ref().map(Version::new),
        at: now(),
    };
    let newest = asked::newest(binding, &history, &ask.branch, said);
    if let Ok(landed) = &newest {
        let moves = Moves {
            component: ask.component.as_ref(),
            channel: Some(&ask.channel),
            version: match &ask.to {
                To::Version(version) => Some(version),
                To::Back => None,
            },
            policy_at: Some(landed.revision()),
        };
        asked::moves(binding, &history, &ask.branch, moves)?;
    }
    let at_head = newest.clone();
    let asked = promote_at(&binding.seams, &history, &ask, newest)?;
    if let (
        Ok(at_head),
        Asked::Move {
            channel,
            component,
            to,
            ..
        },
    ) = (&at_head, &asked)
    {
        let component = (component.as_str() != REPOSITORY_COMPONENT).then(|| component.clone());
        let channel = ChannelId::new(component, channel.clone());
        let of_a_bolt = takes_a_bolts_version(&binding.seams, at_head, &channel, &to.version);
        said.extend(of_a_bolt);
    }
    Ok(asked)
}

/// A person's move asked, as a person reads it: the move a member signs,
/// or the channel at the version already.
fn asked_text(out: &mut dyn Write, answer: &SeamResult<Asked>) -> io::Result<()> {
    match answer {
        Err(not) => render::not(out, "", not),
        Ok(Asked::Move {
            channel,
            to,
            from,
            predecessor,
            policy,
            held_before,
            waits,
            unknown_keys,
            ..
        }) => {
            match (from, predecessor) {
                (Some(from), Some(predecessor)) => writeln!(
                    out,
                    "{channel} asked from {} to {}, after {predecessor}, under the policy at {}",
                    self::moved(from),
                    self::moved(to),
                    policy.revision
                )?,
                _ => writeln!(
                    out,
                    "{channel} asked to {}, its first promotion, under the policy at {}",
                    self::moved(to),
                    policy.revision
                )?,
            }
            if let Some(held) = held_before {
                writeln!(
                    out,
                    "  {channel} held {} before, since {}, so no soak and no check is asked again",
                    to.version,
                    render::utc(held.at)
                )?;
            }
            self::waits(out, channel, waits.as_ref())?;
            render::left_out(out, "  ", unknown_keys)?;
            writeln!(
                out,
                "a member signs the move with their own key, and timber promote --signed records it"
            )
        }
        Ok(Asked::There {
            channel,
            at,
            store,
            waits,
            stands,
            unknown_keys,
            ..
        }) => {
            there(out, channel, at, store, waits.as_ref(), stands.as_ref())?;
            render::left_out(out, "  ", unknown_keys)
        }
    }
}

/// The channel at a version already, how the store follows it, and how its
/// head stands where it is a person's move.
fn there(
    out: &mut dyn Write,
    channel: &ChannelName,
    at: &Moved,
    mirrored: &SeamResult<Mirrored>,
    waits: Option<&Waits>,
    stands: Option<&Stands>,
) -> io::Result<()> {
    write!(out, "{channel} is at {} already; ", moved(at))?;
    store(out, mirrored, stands)?;
    self::waits(out, channel, waits)
}

/// The change of who signs `channel` that waits, where one does.
fn waits(out: &mut dyn Write, channel: &ChannelName, waits: Option<&Waits>) -> io::Result<()> {
    waits.map_or(Ok(()), |waits| render::waits(out, "  ", channel, waits))
}

fn moved(moved: &Moved) -> String {
    format!("{} ({})", moved.version, moved.index)
}

/// How the store followed the promotion chain, or its own answer where it
/// did not; then how the person's move at the chain's head stands, each
/// other move the store holds back, with why
/// (a-release-moves-only-on-a-yes-that-counts-for-good), and the refusal of an
/// earlier version's own store, where that took no claim.
fn store(
    out: &mut dyn Write,
    store: &SeamResult<Mirrored>,
    stands: Option<&Stands>,
) -> io::Result<()> {
    match store {
        Ok(mirrored) => {
            let name = match &mirrored.name {
                Some(Followed::Moved { .. }) => "the store followed".to_string(),
                Some(Followed::There { .. }) => "the store held it already".to_string(),
                Some(Followed::LostRace { found, to }) if found.as_ref() == Some(to) => format!(
                    "this move lost the race for the channel's name: a later move had taken it to {to}, and the store was left there"
                ),
                Some(Followed::LostRace { found, .. }) => format!(
                    "the store followed, moving the channel's name back from {}, where another writer had moved it",
                    found
                        .as_ref()
                        .map_or_else(|| "nothing".to_string(), ToString::to_string)
                ),
                None => "the channel's name in the store moves once the move counts for good"
                    .to_string(),
            };
            write!(out, "{name}")?;
            if !mirrored.attached.is_empty() {
                let attached: Vec<String> =
                    mirrored.attached.iter().map(ToString::to_string).collect();
                write!(out, ", attaching {}", attached.join(", "))?;
            }
            writeln!(out)?;
        }
        Err(not) => {
            writeln!(
                out,
                "the promotion chain holds the move, and the store did not follow:"
            )?;
            render::not(out, "  ", not)?;
        }
    }
    if let Some(stands) = stands {
        writeln!(out, "  {stands}")?;
    }
    let held_back = store.iter().flat_map(|mirrored| &mirrored.held_back);
    for HeldBack { claim, why } in held_back.filter(|held| !said(held, stands)) {
        writeln!(out, "  the store holds back the move {claim}:")?;
        render::not(out, "    ", why)?;
    }
    if let Some(not) = store.iter().find_map(|mirrored| mirrored.refused.as_ref()) {
        writeln!(
            out,
            "  the store of an earlier version took no copy of its move:"
        )?;
        render::not(out, "    ", not)?;
    }
    Ok(())
}

/// Whether `stands`, already printed, says why the store holds `held` back:
/// it is the same act, and does not itself count for good.
fn said(held: &HeldBack, stands: Option<&Stands>) -> bool {
    stands.is_some_and(|stands| stands.act == held.claim && stands.for_good().is_err())
}

/// A promotion's answer as a person reads it, the policy's move that
/// `timber follow` makes among them; a person's move names who signed it.
pub(crate) fn text(out: &mut dyn Write, answer: &SeamResult<Promoted>) -> io::Result<()> {
    match answer {
        Err(not) => render::not(out, "", not),
        Ok(Promoted::Moved {
            channel,
            to,
            from,
            claim,
            predecessor,
            store,
            waits,
            stands,
            unknown_keys,
            ..
        }) => {
            let by = stands
                .as_ref()
                .map_or_else(String::new, |s| format!(", signed by {}", s.signer));
            // A person's move that waits is in the chain, and moves no name.
            let moved = match stands.as_ref().map(Stands::for_good) {
                Some(Err(_)) => format!("{channel}'s move is recorded,"),
                _ => format!("{channel} moved"),
            };
            match (from, predecessor) {
                (Some(from), Some(predecessor)) => write!(
                    out,
                    "{moved} from {} to {}: claim {claim} after {predecessor}{by}; ",
                    self::moved(from),
                    self::moved(to)
                )?,
                _ => write!(
                    out,
                    "{moved} to {}, its first promotion: claim {claim}{by}; ",
                    self::moved(to)
                )?,
            }
            self::store(out, store, stands.as_ref())?;
            self::waits(out, channel, waits.as_ref())?;
            render::left_out(out, "  ", unknown_keys)
        }
        Ok(Promoted::There {
            channel,
            at,
            store,
            waits,
            stands,
            unknown_keys,
            ..
        }) => {
            there(out, channel, at, store, waits.as_ref(), stands.as_ref())?;
            render::left_out(out, "  ", unknown_keys)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use clap::Parser;
    use serde_json::{json, Value};
    use timber_core::{answer_json, promote};
    use timber_fakes::{Fault, StoreOp, Times};
    use timber_seams::keys::Standing;
    use timber_seams::Store;
    use timber_verify::profiles::signer::host_key::pae;

    use super::*;
    use crate::commands::command_line::{
        acme, as_last_read, built, casey_moves, fakes_at, grown, kept_in, promotable,
        promotable_while_alice_waits, published_on, signed_file, stable, stable_to, Host, MEMBER,
        UNREACHABLE,
    };
    use crate::Cli;

    /// The move `asked` answered, signed by `casey`'s key as the cloud's page
    /// writes it; its path.
    fn caseys(host: &Host, asked: &Asked) -> PathBuf {
        let Asked::Move { statement, .. } = asked else {
            panic!("the ask answered no move to sign: {asked:?}")
        };
        signed_file(host, &statement.payload, MEMBER)
    }

    #[test]
    fn promote_asks_in_text_naming_the_move_and_moves_nothing() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        let first = casey_moves(&host, &host.fakes, &stable_to("0.1.0", 1_793_000_000));
        let Ok(timber_core::Promoted::Moved { claim, to: at, .. }) = first else {
            panic!("stable to 0.1.0 answered {first:?}")
        };
        let chain = timber_seams::DriveStore::chain(&host.fakes.drive_store, &stable()).unwrap();
        let (code, printed) = host.run(&["promote", "0.2.0", "--to", "stable"]);
        assert_eq!(code, 0, "{printed}");
        for named in [
            "stable asked from 0.1.0 (",
            &at.index.to_string(),
            "to 0.2.0 (sha256:",
            &format!("after {claim}"),
            &format!("under the policy at {second}"),
        ] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        assert_eq!(
            timber_seams::DriveStore::chain(&host.fakes.drive_store, &stable()).unwrap(),
            chain,
            "the ask appended to stable's chain"
        );
    }

    // Requirement: A move back says what it does not ask again

    /// Back, and the version by its name, answer one sentence each: that the
    /// channel held the version, since its first move to it. A version that it
    /// never held has none.
    #[test]
    fn promote_back_says_that_the_channel_held_the_version_and_since_when() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        let since = 1_793_000_000;
        for (version, at) in [("0.1.0", since), ("0.2.0", since + 60)] {
            let (code, printed) = host.run(&["promote", version, "--to", "stable"]);
            assert_eq!(code, 0, "{printed}");
            assert!(!printed.contains("before, since"), "{printed}");
            let moved = casey_moves(&host, &host.fakes, &stable_to(version, at));
            assert!(moved.is_ok(), "{moved:?}");
        }
        let says = format!(
            "  stable held 0.1.0 before, since {}, so no soak and no check is asked again\n",
            timber_seams::utc(since)
        );
        for where_to in ["--back", "0.1.0"] {
            let (code, printed) = host.run(&["promote", where_to, "--to", "stable"]);
            assert_eq!(code, 0, "{printed}");
            assert_eq!(printed.matches(&says).count(), 1, "{printed}");
            let ask = ["promote", where_to, "--to", "stable", "--json"];
            let printed: Value = serde_json::from_str(&host.run(&ask).1).unwrap();
            let held = &printed["value"]["held_before"];
            assert_eq!(held["moved_at"], timber_seams::utc(since), "{printed}");
        }
    }

    // Requirement: A move of a channel to a bolt's version says so before it is
    // signed

    #[test]
    fn promote_of_a_bolts_version_to_mains_channel_says_so_in_one_line() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        let ask = ["promote", "0.2.0", "--to", "stable"];
        let (code, printed) = host.run(&ask);
        assert_eq!(code, 0, "{printed}");
        assert!(!printed.contains("warning:"), "{printed}");

        fs::write(host.repo.join("site/index.html"), "<p>of the bolt</p>").unwrap();
        let bolts = host.commit_all("feat: the bolt's page");
        let bolt = Branch::new("bolt/x");
        for landed in [&host.head, &second, &bolts] {
            host.fakes.landing.land(&bolt, landed);
        }
        built(&host.fakes, &bolts);
        published_on(&host, &host.fakes, &bolt, &bolts);
        host.fakes.landing.land(&Branch::new("main"), &bolts);

        let ask = ["promote", "0.3.0-bolt.x.1", "--to", "stable"];
        let says = "0.3.0-bolt.x.1 is a version of the bolt x, and stable is main's channel: this \
                    move gives each installation that follows stable what that bolt built";
        let (code, printed) = host.run(&ask);
        assert_eq!(code, 0, "{printed}");
        let line = format!("warning: {says}\n");
        assert_eq!(printed.matches(&line).count(), 1, "{printed}");
        let (code, printed) = host.run(&[&ask[..], &["--json"]].concat());
        assert_eq!(code, 0, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed["warnings"], json!([says]), "{printed}");
    }

    // Requirement: A move is judged by the newest landing that is known

    /// The merge that this checkout's `main` lacks holds the policy that the
    /// ask and the record are judged by, with the remote's answer and, as of
    /// when, without it.
    #[test]
    fn promote_behind_another_clones_merge_reads_the_policy_there() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        host.falls_behind();
        let under = format!("under the policy at {second}");
        let ask = ["promote", "0.2.0", "--to", "stable"];
        let (code, printed) = host.run(&ask);
        assert_eq!(code, 0, "{printed}");
        assert!(printed.contains(&under), "{printed}");
        assert!(!printed.contains("warning:"), "{printed}");

        host.fakes.landing.unreachable(UNREACHABLE);
        let lines = as_last_read(&second);
        let said = |printed: &str| {
            for line in &lines {
                let line = format!("warning: {line}\n");
                assert_eq!(printed.matches(&line).count(), 1, "{printed}");
            }
        };
        let (code, printed) = host.run(&ask);
        assert_eq!(code, 0, "{printed}");
        assert!(printed.contains(&under), "{printed}");
        said(&printed);
        let (code, printed) = host.run(&[&ask[..], &["--json"]].concat());
        assert_eq!(code, 0, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed["warnings"], json!(lines), "{printed}");

        let asked = promote(
            &host.fakes.seams(),
            &host.history(),
            &stable_to("0.2.0", 1_793_000_000),
        );
        let signed = caseys(&host, &asked.unwrap());
        let (code, printed) = host.run(&["promote", "--signed", signed.to_str().unwrap()]);
        assert_eq!(code, 0, "{printed}");
        said(&printed);
    }

    #[test]
    fn promote_asks_in_json_the_cores_answer_value_for_value_with_its_statement() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        let (code, printed) = host.run(&["promote", "0.2.0", "--to", "stable", "--json"]);
        assert_eq!(code, 0, "{printed}");
        let mut printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(kept_in(&mut printed), [Some(json!("local")), None]);
        assert_eq!(printed["value"]["asked"], "move", "{printed}");
        assert_eq!(
            printed["value"]["statement"]["payload_type"],
            timber_seams::IN_TOTO
        );
        let signs = STANDARD
            .decode(
                printed["value"]["signs"]
                    .as_str()
                    .expect("the bytes to sign"),
            )
            .unwrap();
        assert_eq!(
            signs,
            pae(
                timber_seams::IN_TOTO,
                printed["value"]["statement"]["payload"]
                    .as_str()
                    .unwrap()
                    .as_bytes()
            ),
            "the bytes are not DSSE's encoding of the statement"
        );
        assert!(
            matches!(
                timber_seams::DriveStore::chain(&host.fakes.drive_store, &stable()),
                Err(timber_seams::SeamError::Absent(_))
            ),
            "the ask appended to stable's chain"
        );

        // The same question over an identical binding, at the moment the
        // command asked it.
        let at = printed["value"]["promotion"]["moved_at"]
            .as_str()
            .and_then(timber_seams::utc_seconds)
            .expect("the moment asked");
        let other = fakes_at(&host.head);
        promotable(&host, &other, &second);
        let core = promote(&other.seams(), &host.history(), &stable_to("0.2.0", at));
        assert_eq!(printed, answer_json(&core));
        assert_eq!(printed["value"]["to"]["version"], "0.2.0");
    }

    #[test]
    fn promote_signed_records_caseys_move_and_prints_the_cores_answer() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        let asked = promote(
            &host.fakes.seams(),
            &host.history(),
            &stable_to("0.2.0", 1_793_000_000),
        )
        .unwrap();
        let path = caseys(&host, &asked);
        let read = crate::commands::signed_file::read(&path).unwrap();
        let path = path.to_str().unwrap();
        let (code, printed) = host.run(&["promote", "--signed", path, "--json"]);
        assert_eq!(code, 0, "{printed}");
        let mut printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(kept_in(&mut printed), [Some(json!("local")), None]);
        assert_eq!(printed["value"]["promoted"], "moved", "{printed}");
        assert_eq!(printed["value"]["claim"], read.digest().as_str());
        let chain = timber_seams::DriveStore::chain(&host.fakes.drive_store, &stable()).unwrap();
        assert_eq!(
            chain.claims.last(),
            Some(&read),
            "the head is not casey's move as given"
        );
    }

    #[test]
    fn promote_signed_given_a_file_that_is_no_envelope_exits_3_and_asks_no_core() {
        let host = Host::new();
        let bundle = json!({
            "mediaType": "application/vnd.dev.sigstore.bundle.v0.3+json",
            "verificationMaterial": {},
            "dsseEnvelope": {},
        });
        for (name, text, said) in [
            ("notes.txt", "a release's notes".to_string(), "line 1"),
            (
                "yes.sigstore.json",
                bundle.to_string(),
                "a signed move is a DSSE envelope",
            ),
        ] {
            let path = host.root().join(name);
            fs::write(&path, text).unwrap();
            let (code, printed) = host.run(&["promote", "--signed", path.to_str().unwrap()]);
            assert_eq!(code, 3, "{printed}");
            assert!(
                printed.contains(name) && printed.contains(said),
                "{printed}"
            );
        }
        assert_eq!(
            host.fakes.drive_store.calls().len(),
            0,
            "the core was asked"
        );
    }

    #[test]
    fn promote_signed_prints_the_move_its_member_and_the_stores_answer_where_it_did_not_follow() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        let first = casey_moves(&host, &host.fakes, &stable_to("0.1.0", 1_793_000_000));
        let Ok(timber_core::Promoted::Moved { claim: before, .. }) = first else {
            panic!("stable to 0.1.0 answered {first:?}")
        };
        let asked = promote(
            &host.fakes.seams(),
            &host.history(),
            &stable_to("0.2.0", 1_793_000_060),
        )
        .unwrap();
        let path = caseys(&host, &asked);
        let read = crate::commands::signed_file::read(&path).unwrap();
        host.fakes.store.fault(
            StoreOp::Attach,
            Fault::Unreadable("503 Service Unavailable".into()),
            Times::Once,
        );
        let (code, printed) = host.run(&["promote", "--signed", path.to_str().unwrap()]);
        assert_eq!(code, 0, "{printed}");
        for named in [
            "stable moved from 0.1.0 (",
            "to 0.2.0 (sha256:",
            &format!("claim {} after {before}", read.digest()),
            "signed by casey",
            "the store did not follow",
            "503 Service Unavailable",
        ] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
    }

    /// The ask of `stable` while `alice`'s addition waits prints the change
    /// beneath its first line, and its JSON carries it.
    #[test]
    fn promote_asks_naming_the_change_that_waits_beneath_its_first_line() {
        let host = Host::new();
        let second = promotable_while_alice_waits(&host);
        let (code, printed) = host.run(&["promote", "0.2.0", "--to", "stable"]);
        assert_eq!(code, 0, "{printed}");
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(
        lines[1],
        format!(
            "  a change of who signs stable waits at {second}, the policy {}: adds alice; signed by one of casey",
            timber_seams::SignedOver::nothing().policy
        ),
        "{printed}"
    );
        let (code, printed) = host.run(&["promote", "0.2.0", "--to", "stable", "--json"]);
        assert_eq!(code, 0, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(
            printed["value"]["waits"]["revision"],
            second.as_str(),
            "{printed}"
        );
    }

    /// `casey`'s move recorded while `alice`'s addition waits prints the
    /// change beneath the move, and its JSON carries it.
    #[test]
    fn promote_signed_names_the_change_that_waits_beneath_the_move() {
        let host = Host::new();
        let second = promotable_while_alice_waits(&host);
        let asked = promote(
            &host.fakes.seams(),
            &host.history(),
            &stable_to("0.2.0", 1_793_000_000),
        )
        .unwrap();
        let path = caseys(&host, &asked);
        let (code, printed) = host.run(&["promote", "--signed", path.to_str().unwrap()]);
        assert_eq!(code, 0, "{printed}");
        assert!(
        printed.lines().any(|l| l
            == format!(
                "  a change of who signs stable waits at {second}, the policy {}: adds alice; signed by one of casey",
                timber_seams::SignedOver::nothing().policy
            )),
        "{printed}"
    );
    }

    #[test]
    fn a_signed_move_and_a_version_are_not_taken_together() {
        let args = ["timber", "promote", "0.2.0", "--signed", "yes.json"];
        let not =
            Cli::try_parse_from(args).expect_err("a version and --signed were taken together");
        assert_eq!(not.exit_code(), 2);
        let words = not.to_string();
        assert!(
            words.contains("--signed") && words.contains("[VERSION]"),
            "{words}"
        );
    }

    /// `casey`'s move, which no head in the ledger holds: recorded, printed
    /// as recorded and waiting for its store's head, exit 0, `stable`'s name
    /// not moved. Given again once a head holds it, and asked again, it says so
    /// with the ledger's entry.
    #[test]
    fn a_recorded_move_says_it_waits_and_then_the_entry_it_counts_for_good_at() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        let asked = promote(
            &host.fakes.seams(),
            &host.history(),
            &stable_to("0.2.0", 1_793_000_000),
        )
        .unwrap();
        let path = caseys(&host, &asked);
        let act = crate::commands::signed_file::read(&path).unwrap().digest();
        let recorded = |flag: &[&str]| {
            host.run(&[&["promote", "--signed", path.to_str().unwrap()], flag].concat())
        };
        host.fakes.keys.stands(&act, Standing::Waits);
        let (code, printed) = recorded(&[]);
        assert_eq!(code, 0, "{printed}");
        for named in [
            "stable's move is recorded, to 0.2.0 (",
            "signed by casey",
            "it waits for a head of the store ",
            "the channel's name in the store moves once the move counts for good",
        ] {
            assert!(printed.contains(named), "{named} is not in {printed}");
        }
        assert!(!printed.contains("holds back"), "{printed}");
        let name = timber_seams::channel_name(&stable());
        assert!(host.fakes.store.resolve(&name).is_err(), "stable moved");

        host.fakes
            .keys
            .stands(&act, Standing::ForGood { entry: 31 });
        let (code, printed) = recorded(&["--json"]);
        assert_eq!(code, 0, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed["value"]["promoted"], "there", "{printed}");
        assert_eq!(
            printed["value"]["stands"]["standing"],
            json!(Standing::ForGood { entry: 31 }),
            "{printed}"
        );
        assert!(host.fakes.store.resolve(&name).is_ok(), "stable is unmoved");
        let (code, printed) = host.run(&["promote", "0.2.0", "--to", "stable"]);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.contains("stable is at 0.2.0")
                && printed.contains("it counts for good, at the ledger's entry 31"),
            "{printed}"
        );
    }

    /// A move whose key was revoked: refused, exit 1, naming the key's
    /// fingerprint and the entry.
    #[test]
    fn a_move_of_a_revoked_key_exits_1_naming_the_entry() {
        let host = Host::new();
        let second = grown(&host);
        promotable(&host, &host.fakes, &second);
        let asked = promote(
            &host.fakes.seams(),
            &host.history(),
            &stable_to("0.2.0", 1_793_000_000),
        )
        .unwrap();
        let path = caseys(&host, &asked);
        let key = timber_fakes::person(MEMBER).key;
        host.fakes.keys.revokes(&acme().domain, &key, 35);
        let (code, printed) = host.run(&["promote", "--signed", path.to_str().unwrap()]);
        assert_eq!(code, 1, "{printed}");
        assert!(
            printed.contains(&timber_core::domain::fingerprint(&key))
                && printed.contains("entry 35"),
            "{printed}"
        );
    }
}
