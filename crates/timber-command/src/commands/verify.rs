//! `timber verify <version>`: which signer the policy names made each
//! attestation on a version, and whether each counts
//! (a-lapsed-signers-signature-is-made-and-expired,
//! a-claim-counts-only-through-a-signer-the-policy-names), and the
//! notes it carries
//! (a-versions-notes-are-rendered-by-the-version-rules-tool).
//!
//! `timber verify --export <folder> --trust <file>`: a drive's export,
//! one JSON document for each store, checked by the core's one check of
//! an export under the trusted root that the file gives and nothing else:
//! no bindings file, store, landing, policy or service
//! (a-drives-export-is-verified-by-timbers-verify,
//! a-bundle-is-verified-under-a-given-root-with-no-service). The trusted
//! root gives the head keys, the signers and the Sigstore instance, and
//! the signer profiles are built verify-only under it, reaching no
//! service. It exits by the worst of its stores.
//!
//! `timber verify --proof <file>`: the proof of a version, which a deploy tool
//! was handed or a GitHub release carries, checked with the reader's own
//! policy file or signer, repository, component and channel, on any host
//! ([`proof`]).

pub mod proof;

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::Args;
use timber_core::export::{Answer, Steps};
use timber_core::{
    verify, verify_export, ExportDocument, ExportVerified, HeadKey, StoreVerified, Verified,
    VerifyAsk,
};
use timber_seams::{
    printable, Address, Audience, Branch, ChannelId, ChannelName, ComponentName, Digest,
    NamedSigner, SeamError, SeamResult, Signer, Source, Version,
};

use timber_verify::profiles::signer::workflow::Root;

use crate::bindings::unreadable;
use crate::profiles::repository_address;
use crate::profiles::signer::{instance, unreaching};
use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct VerifyArgs {
    /// The version to verify, bare of its component's prefix.
    #[arg(required_unless_present_any = ["export", "proof"])]
    pub version: Option<String>,
    /// The component it is a version of; needed only where more than one
    /// is declared, and with --proof.
    #[arg(long, conflicts_with = "export")]
    pub component: Option<String>,
    /// The branch whose landed revisions hold the policy.
    #[arg(long, default_value = "main", conflicts_with = "export")]
    pub branch: String,
    /// The audience whose policy names the signers: `acceptance`,
    /// `layout` or `channel:<name>`; with --proof, the channel whose moves
    /// the proof holds.
    #[arg(long, default_value = "acceptance", value_parser = audience, conflicts_with = "export")]
    pub policy: Audience,
    /// A drive's export to check in place of a version: a folder of one
    /// JSON document for each store, checked under --trust alone.
    #[arg(
        long,
        value_name = "FOLDER",
        requires = "trust",
        conflicts_with_all = ["version", "proof"]
    )]
    pub export: Option<PathBuf>,
    /// The trusted root an export is checked under: the keys that sign
    /// tree heads, the signers of steps and the Sigstore instance.
    #[arg(long, value_name = "FILE", requires = "export")]
    pub trust: Option<PathBuf>,
    /// The proof of a version to check in place of one in the store: the
    /// timber-proof.json of a GitHub release, or the file that TIMBER_PROOF
    /// names for a deploy tool. It is checked with --policy-file or --signer,
    /// --policy channel:<name>, --repository, --component, and --from or
    /// --first alone, each yours and never from whoever gave you the proof. No
    /// store, checkout, bindings file or service is read.
    #[arg(
        long,
        value_name = "FILE",
        requires_all = ["repository", "component"],
        conflicts_with = "version"
    )]
    pub proof: Option<PathBuf>,
    /// The policy file that a proof is checked by. Each root file that it
    /// names is read from the folder that it is in.
    #[arg(long, value_name = "FILE", requires = "proof")]
    pub policy_file: Option<PathBuf>,
    /// The one signer that you trust, in place of --policy-file: a workflow's
    /// identity with its branch, https://github.com/<owner>/<repository>/
    /// .github/workflows/<file>@refs/heads/<branch>, or a file that holds a
    /// public key, a P-256 key in PEM or an SSH key's .pub file. The project's
    /// own page gives it, and there is no default. A key given so shows no
    /// merge, so its answer is never yes; a policy file can take its word.
    #[arg(
        long,
        value_name = "IDENTITY OR FILE",
        requires = "proof",
        conflicts_with = "policy_file"
    )]
    pub signer: Option<String>,
    /// A file that you downloaded, compared with the version's file of its
    /// name; as many times as you have files.
    #[arg(long, value_name = "FILE", requires = "proof")]
    pub file: Vec<PathBuf>,
    /// The address of the repository that the proof has to be of:
    /// https://<host>/<path>.
    #[arg(long, value_name = "ADDRESS", requires = "proof", value_parser = address)]
    pub repository: Option<Address>,
    /// The digest of the move that you last took, which the proof has to
    /// hold: `move` in the answer to the proof before it.
    #[arg(long, value_name = "MOVE", requires = "proof", value_parser = digest)]
    pub from: Option<Digest>,
    /// Say, in place of --from, that you take your first move of this channel,
    /// or your first since the repository got a new address. An old proof
    /// passes then, so never give it for a memory that was lost.
    #[arg(long, requires = "proof", conflicts_with = "from")]
    pub first: bool,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// A repository's address as `--repository` gives it, in each way that git
/// writes one, an SSH address's host being the one that ssh says.
fn address(text: &str) -> Result<Address, String> {
    repository_address::of_text(text)?.ok_or_else(|| {
        format!("{text} is no repository's address, which is written https://<host>/<path>")
    })
}

fn digest(text: &str) -> Result<Digest, String> {
    Digest::parse(text).map_err(|bad| bad.to_string())
}

/// An audience as `--policy` names it.
fn audience(text: &str) -> Result<Audience, String> {
    match text {
        "acceptance" => Ok(Audience::Acceptance),
        "layout" => Ok(Audience::Layout),
        _ => match text.strip_prefix("channel:") {
            Some(channel) if !channel.is_empty() => Ok(Audience::Channel(ChannelId::new(
                None,
                ChannelName::new(channel),
            ))),
            _ => Err(format!(
                "{text} is no audience: acceptance, layout or channel:<name>"
            )),
        },
    }
}

pub fn run(
    args: &VerifyArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    if args.proof.is_some() {
        return proof::run(args, at, &Root::public_good(), out);
    }
    if let (Some(export), Some(trust)) = (&args.export, &args.trust) {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        return run_export(
            &at.join(export),
            &at.join(trust),
            home.as_deref(),
            args.json,
            out,
        );
    }
    let answer = ask(args, binding, at);
    let warnings = render::warnings_of(binding);
    let _ = if args.json {
        render::json_warned(out, &answer, None, &warnings)
    } else {
        text(out, &answer).and_then(|()| render::warning_lines(out, &warnings))
    };
    render::exit(&answer)
}

fn ask(args: &VerifyArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Verified> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let ask = VerifyAsk {
        branch: Branch::new(&args.branch),
        component: args.component.as_ref().map(ComponentName::new),
        version: Version::new(
            args.version
                .as_deref()
                .expect("clap takes a version wherever no export or proof is given"),
        ),
        audience: args.policy.clone(),
    };
    verify(&binding.seams, &history, &ask)
}

fn text(out: &mut dyn Write, answer: &SeamResult<Verified>) -> io::Result<()> {
    let verified = match answer {
        Ok(verified) => verified,
        Err(not) => return render::not(out, "", not),
    };
    writeln!(
        out,
        "{} {} ({}) from {}: index {}, under the policy for {} at {}",
        verified.component,
        verified.version,
        verified.tag,
        verified.revision,
        verified.index,
        match &verified.audience {
            Audience::Acceptance => "acceptance".to_string(),
            Audience::Layout => "a layout".to_string(),
            Audience::Channel(channel) => format!("channel {channel}"),
            Audience::Upstream => "upstream packages".to_string(),
        },
        verified.policy_at
    )?;
    for told in &verified.claims {
        writeln!(out, "  {}", render::told(told))?;
    }
    match &verified.notes {
        Some(Ok(notes)) => {
            writeln!(out, "notes {}", notes.digest)?;
            for line in notes.text.lines() {
                writeln!(out, "{}", format!("  {line}").trim_end())?;
            }
        }
        Some(Err(not)) => {
            writeln!(out, "notes:")?;
            render::not(out, "  ", not)?;
        }
        None => {}
    }
    render::left_out(out, "", &verified.unknown_keys)
}

/// The export in `folder` checked under the trusted root at `trust`,
/// its `~/` paths expanded against `home`, the answer written to `out`;
/// answers the exit code, the worst of its stores': 0 where the export
/// holds, 1 where a check of a store fails or a head is unproved, 3 where a
/// document or the trusted root does not read, 4 where the folder is
/// absent or holds no document.
pub fn run_export(
    folder: &Path,
    trust: &Path,
    home: Option<&Path>,
    json: bool,
    out: &mut dyn Write,
) -> i32 {
    let answer = check_export(folder, trust, home);
    let _ = if json {
        render::json(out, &answer)
    } else {
        export_text(out, &answer)
    };
    match &answer {
        Err(not) => render::code(not),
        Ok(verified) => render::worst(verified.stores.iter().map(|part| match part {
            Err(not) => render::code(not),
            Ok(store) if store.holds => render::OK,
            Ok(_) => render::REFUSED,
        })),
    }
}

/// The export in `folder`, each `.json` document of it read in the order
/// of its file's name, checked under the trusted root at `trust`; absent
/// naming the folder where it is not there or holds no document, and
/// unreadable naming the trusted root where it does not read.
fn check_export(
    folder: &Path,
    trust_file: &Path,
    home: Option<&Path>,
) -> SeamResult<ExportVerified> {
    let trust = trust(trust_file, home)?;
    let source = Source::host(folder);
    let what = || format!("document of the export {}", folder.display());
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(SeamError::absent(&source, what()))
        }
        Err(e) => {
            return Err(SeamError::unreadable(
                &source,
                format!("the export {}", folder.display()),
                Some(e.to_string()),
            ))
        }
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|e| e == "json"))
        .filter_map(|path| Some((path.file_name()?.to_string_lossy().into_owned(), path)))
        .collect();
    files.sort();
    if files.is_empty() {
        return Err(SeamError::absent(&source, what()));
    }
    let documents: Vec<ExportDocument> = files
        .iter()
        .map(|(name, path)| match fs::read(path) {
            Ok(bytes) => ExportDocument::read(name, &bytes),
            Err(e) => ExportDocument {
                file: name.clone(),
                document: Err(e.to_string()),
            },
        })
        .collect();
    verify_export(&trust.profiles, &trust.signers, &documents, &trust.heads)
}

/// An export's answer as text: a line for each store, an indented line
/// for each check of it that does not hold, and for another tool's store
/// that its steps are not checked here; then whether the export holds.
fn export_text(out: &mut dyn Write, answer: &SeamResult<ExportVerified>) -> io::Result<()> {
    let verified = match answer {
        Ok(verified) => verified,
        Err(not) => return render::not(out, "", not),
    };
    for part in &verified.stores {
        match part {
            Ok(store) => store_text(out, store)?,
            Err(not) => render::not(out, "", not)?,
        }
    }
    if verified.holds {
        writeln!(out, "the export holds")
    } else {
        writeln!(out, "the export does not hold")
    }
}

fn store_text(out: &mut dyn Write, store: &StoreVerified) -> io::Result<()> {
    writeln!(
        out,
        "{}: {}",
        printable(&format!(
            "{} ({}, {})",
            store.store, store.class, store.file
        )),
        if store.holds {
            "holds"
        } else {
            "does not hold"
        }
    )?;
    if !store.chain.answer.holds() {
        let at = store
            .chain
            .at
            .map_or(String::new(), |at| format!(" at event {at}"));
        writeln!(out, "  chain{at}: {}", told(&store.chain.answer))?;
    }
    for (n, head) in store.heads.iter().enumerate() {
        if head.answer.holds() {
            continue;
        }
        let size = head
            .size
            .map_or(String::new(), |size| format!(" at size {size}"));
        writeln!(out, "  head {}{size}: {}", n + 1, told(&head.answer))?;
    }
    for alone in store.included.iter().filter(|i| !i.answer.holds()) {
        writeln!(
            out,
            "  event {} held alone at size {}: {}",
            alone.event,
            alone.size,
            told(&alone.answer)
        )?;
    }
    match &store.steps {
        Steps::Checked(steps) => {
            for step in steps.iter().filter(|s| !s.answer.holds()) {
                writeln!(
                    out,
                    "  step {} at event {}: {}",
                    printable(&step.name.to_string()),
                    step.event,
                    told(&step.answer)
                )?;
            }
        }
        Steps::NotCheckedHere => writeln!(out, "  its steps are not checked here")?,
    }
    Ok(())
}

/// A check's answer that does not hold, in words.
fn told(answer: &Answer) -> String {
    match answer {
        Answer::Holds => "holds".into(),
        Answer::Unproved(why) => format!("unproved: {}", printable(&why.to_string())),
        Answer::Fails(why) => format!("fails: {}", printable(&why.to_string())),
    }
}

/// The trusted root an export is checked under: the Ed25519 public key of
/// each stage that signs tree heads, the signers that may sign steps, and
/// the signer profiles, built verify-only under its Sigstore instance.
pub struct Trust {
    pub heads: Vec<HeadKey>,
    pub signers: Vec<NamedSigner>,
    pub profiles: Vec<Box<dyn Signer>>,
}

/// The trusted root at `file`, read by timber-verify's reader of a
/// trusted root from the file's text, each answer naming the file, its
/// `~/` paths expanded against `home`; and the signer profiles built
/// verify-only, as `status` builds them, under the Sigstore instance its
/// `[sigstore]` names, whose files are read here, or Sigstore's
/// public-good instance where it names none, reaching no service.
/// Unreadable naming the file where it cannot be read, and as the reader
/// answers where what it holds does not read.
pub fn trust(file: &Path, home: Option<&Path>) -> SeamResult<Trust> {
    let text = fs::read_to_string(file).map_err(|e| unreadable(file, None, e.to_string()))?;
    let read = timber_verify::trust::trust(&text, &file.display().to_string(), home)?;
    let instance = instance(file, read.sigstore.as_ref())?;
    Ok(Trust {
        heads: read.heads,
        signers: read.signers,
        profiles: unreaching(&instance),
    })
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;
    use crate::profiles::repository_address::tests::ssh_with;

    /// The trusted root `text`, written in a folder of its own, which is
    /// also the home its `~/` paths are under.
    fn written(text: &str) -> (TempDir, std::path::PathBuf) {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("trust.toml");
        fs::write(&file, text).unwrap();
        (dir, file)
    }

    /// The words of an unreadable answer, its file and what it names.
    fn unread(answer: SeamResult<Trust>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => (u.what, u.said.unwrap_or_default()),
            Err(other) => panic!("not unreadable: {other}"),
            Ok(_) => panic!("read"),
        }
    }

    /// The check of an export hashes each event's `args` as a JSON value, and
    /// the page runs the same check in a build of its own
    /// (the-check-of-a-drives-export-is-one-crate-that-the-binary-and-the-page-run).
    /// `serde_json`'s feature `raw_value`, turned on by any crate of this
    /// build, reads this object as the JSON in its member's text, `{"n":1}`.
    #[test]
    fn an_object_named_as_a_raw_value_reads_as_the_object_it_is() {
        let name = "$serde_json::private::RawValue";
        let text = format!(r#"{{"{name}":"{{\"n\":1}}"}}"#);
        let read: serde_json::Value = serde_json::from_str(&text).unwrap();
        let members: Vec<_> = read.as_object().unwrap().iter().collect();
        assert_eq!(
            members,
            [(&name.to_string(), &serde_json::json!(r#"{"n":1}"#))],
            "a crate of this build turns on serde_json's raw_value"
        );
    }

    #[test]
    fn root_names_the_files_of_its_sigstore_instance_and_binds_every_profile() {
        let (dir, file) = written(
            r#"
[signers.main]
workflow = "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main"
kinds = ["promotion", "link"]

[signers.ops]
ssh = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHuJ4N4H4v6m5mXv9i6k8jI9n3l2b0Q0E0b1Yt8f2m3S ops"
kinds = ["promotion", "report"]

[sigstore]
root = "~/sigstore/trusted_root.json"
signing = "~/sigstore/signing_config.json"
"#,
        );
        let at = dir.path().join("sigstore");
        fs::create_dir_all(&at).unwrap();
        fs::write(
            at.join("trusted_root.json"),
            sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT,
        )
        .unwrap();
        fs::write(
            at.join("signing_config.json"),
            sigstore_trust_root::SIGSTORE_PRODUCTION_SIGNING_CONFIG,
        )
        .unwrap();
        let trust = trust(&file, Some(dir.path())).unwrap();
        assert_eq!(trust.profiles.len(), 3);
        assert!(trust.profiles.iter().any(|p| p.reads(&trust.signers[0])));
        assert!(trust.profiles.iter().any(|p| p.reads(&trust.signers[1])));
        // A [sigstore] that names a file not there is unreadable.
        fs::remove_file(at.join("signing_config.json")).unwrap();
        let (what, _) = unread(super::trust(&file, Some(dir.path())));
        assert!(what.ends_with("[sigstore] signing"), "{what}");
    }

    #[test]
    fn root_file_that_does_not_read_is_unreadable_naming_it() {
        let dir = TempDir::new().unwrap();
        let missing = dir.path().join("trust.toml");
        let (what, said) = unread(trust(&missing, None));
        assert_eq!(what, missing.display().to_string());
        assert!(!said.is_empty());
        let (_dir, file) = written("[heads]\nkeys = [\"AAAA\"]\n");
        let (what, _) = unread(trust(&file, None));
        assert_eq!(what, format!("{}, [heads] keys", file.display()));
    }

    // Requirement: Verify checks a proof with what it is given alone

    /// The site's cases of a proof, right and wrong, whose keys are made for
    /// them, with the reader's policy.
    fn cases() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/public/examples/version-proof/cases")
    }

    /// What the cases' reader gives beside a proof.
    const READER: &[&str] = &[
        "--policy-file",
        "policy.toml",
        "--policy",
        "channel:beta",
        "--repository",
        "https://github.com/acme/shop",
        "--component",
        "shop",
    ];

    fn parsed(args: &[&str]) -> Result<crate::Cli, String> {
        use clap::Parser as _;
        let args = ["timber", "verify"].iter().chain(args).copied();
        crate::Cli::try_parse_from(args).map_err(|not| {
            assert_eq!(not.exit_code(), render::ARGUMENTS);
            not.to_string()
        })
    }

    /// `timber verify` with `args`, in `folder`, each workflow's signature
    /// told under the root that is kept beside the cases: its exit and text.
    fn proved(folder: &Path, args: &[&str]) -> (i32, String) {
        let cli = parsed(args).unwrap();
        let crate::Command::Verify(args) = &cli.command else {
            unreachable!("a verify was parsed");
        };
        let root = fs::read_to_string(cases().join("sigstore.json")).unwrap();
        let root = sigstore_trust_root::TrustedRoot::from_json(&root).unwrap();
        let mut out = Vec::new();
        let code = proof::run(args, folder, &Root::new(root, "the cases' root"), &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// The case's file `proof` checked as its reader checks it, with `more`,
    /// and as a first use where that names no move.
    fn case(proof: &str, more: &[&str]) -> (i32, String) {
        let mut args = [&["--proof", proof], READER, more].concat();
        if !more.contains(&"--from") {
            args.push("--first");
        }
        proved(&cases(), &args)
    }

    /// [`READER`] without `name` and its value.
    fn without(name: &str) -> Vec<&'static str> {
        let given = READER.chunks(2).filter(|given| given[0] != name);
        given.flatten().copied().collect()
    }

    #[test]
    fn proof_asked_without_what_its_reader_gives_names_it() {
        for lacks in ["--repository", "--component"] {
            let args = [&["--proof", "none.json"], &without(lacks)[..]].concat();
            let said = parsed(&args).unwrap_err();
            assert!(said.contains(lacks), "{lacks}: {said}");
        }
    }

    /// The proof is not there, and the exit is the arguments', so no file was
    /// read.
    #[test]
    fn proof_asked_for_no_channel_reads_no_file() {
        let none = [&["--proof", "none.json"], &without("--policy")[..]].concat();
        let acceptance = [&none[..], &["--policy", "acceptance"]].concat();
        for args in [none, acceptance] {
            assert_eq!(proved(&cases(), &args), (render::ARGUMENTS, String::new()));
        }
    }

    /// An old proof is true too, so the command takes none without a word on
    /// the move last taken, and reads no file.
    #[test]
    fn proof_asked_with_neither_a_move_nor_a_first_reads_no_file() {
        let args = [&["--proof", "none.json"], READER].concat();
        assert_eq!(proved(&cases(), &args), (render::ARGUMENTS, String::new()));
        let cli = parsed(&args).unwrap();
        let crate::Command::Verify(given) = &cli.command else {
            unreachable!("a verify was parsed");
        };
        let said = proof::last_taken(given).unwrap_err();
        assert!(said.contains("--from <move>") && said.contains("--first"));

        let digest = format!("sha256:{}", "a".repeat(64));
        let both = [&args[..], &["--from", &digest, "--first"]].concat();
        assert!(parsed(&both).unwrap_err().contains("--first"));
    }

    #[test]
    fn proof_asked_of_no_address_shows_the_form() {
        let mut args = [&["--proof", "none.json"], &without("--repository")[..]].concat();
        args.extend(["--repository", "acme/shop"]);
        let said = parsed(&args).unwrap_err();
        assert!(said.contains("https://<host>/<path>"), "{said}");
    }

    #[test]
    fn proof_asked_with_each_way_to_write_the_address_answers_the_same() {
        let _ssh = ssh_with(&[("gh-work", "github.com", 22)]);
        let expected = case("signed-by-a-workflow.json", &[]);
        assert_eq!(expected.0, render::OK);
        let counts = |answer: &(i32, String)| (answer.0, answer.1.lines().skip(1).count());
        for address in [
            "https://github.com/acme/shop.git",
            "https://github.com/Acme/Shop",
            "git@github.com:acme/shop.git",
            "git@gh-work:acme/shop.git",
        ] {
            let mut args = without("--repository");
            args.extend([
                "--proof",
                "signed-by-a-workflow.json",
                "--repository",
                address,
                "--first",
            ]);
            assert_eq!(
                counts(&proved(&cases(), &args)),
                counts(&expected),
                "{address}"
            );
        }
    }

    #[test]
    fn proof_asked_beside_a_version_or_an_export_is_refused() {
        for more in [
            &["1.2.0"][..],
            &["--export", "export", "--trust", "trust.toml"],
            &["--drive", "local"],
        ] {
            parsed(&[&["--proof", "none.json"], READER, more].concat()).unwrap_err();
        }
        for alone in [
            ["--repository", "https://github.com/acme/shop"],
            ["--policy-file", "policy.toml"],
            ["--signer", "host.pub"],
            ["--file", "web.tar.gz"],
        ] {
            let said = parsed(&[&["1.2.0"], &alone[..]].concat()).unwrap_err();
            assert!(said.contains("--proof"), "{said}");
        }
    }

    #[test]
    fn proof_asked_binds_nothing() {
        let cli = parsed(&[&["--proof", "none.json"], READER].concat()).unwrap();
        match cli.command.binding(&cases()) {
            Err(SeamError::Absent(absent)) => {
                assert!(absent.what.contains("verify of a proof"), "{absent:?}");
            }
            Err(other) => panic!("{other}"),
            Ok(_) => panic!("a binding was made"),
        }
    }

    // Requirement: Verify of a proof exits 0 only where all of it counts
    // Requirement: Verify of a proof says each answer apart

    const FIRST: &str = "proof of 1.0.0, index \
        sha256:229dd14212493783f06fe40def1e0d3fc313c82121a25cae7116e26da7898e0a, for shop of \
        https://github.com/acme/shop\n";
    const FILE: &str = "  file web.tar.gz  \
        sha256:949d285e57600d4732bb5546d45a376d6dfaf001d3ddab395e9c025649832140\n";

    /// The two last lines of the answer for the case's file `proof`: the
    /// digest of its last move's signed payload, and the day `at` of that move.
    fn last_of(proof: &str, at: &str) -> String {
        let proof = fs::read(cases().join(proof)).unwrap();
        let proof: timber_seams::Proof = serde_json::from_slice(&proof).unwrap();
        let last = proof.moves.last().unwrap().payload_digest();
        format!("last move {last}\nas of {at}T00:00:00Z\n")
    }

    #[test]
    fn proof_answer_that_counts_exits_0() {
        let (code, text) = case("signed-by-a-workflow.json", &[]);
        let start =
            "  starts at the channel's first move to 1.0.0, your first, compared with no move
";
        let rest = "  web.tar.gz  provenance by ci            counts
  web.tar.gz  verdict shop:test by queue  counts
  move to 1.0.0 by ci                     counts; landed by its run on main; no person's signature
";
        let last = last_of("signed-by-a-workflow.json", "2026-12-22");
        assert_eq!(
            (code, text),
            (render::OK, format!("{FIRST}{start}{FILE}{rest}{last}"))
        );
    }

    #[test]
    fn proof_answer_that_is_not_checked_exits_1_naming_each_thing() {
        let listed = fs::read(cases().join("cases.json")).unwrap();
        let listed: serde_json::Value = serde_json::from_slice(&listed).unwrap();
        let mut listed = listed["cases"].as_array().unwrap().iter();
        let back = listed.find(|case| case["case"] == "going-back").unwrap();
        let runs = back["from"].as_str().unwrap();
        let (code, text) = case("going-back.json", &["--from", runs]);
        let start = "  starts at the move to 1.1.0, holds the move given
";
        let rest = "  web.tar.gz  provenance by host          counts
  web.tar.gz  verdict shop:test by queue  counts
  move to 1.1.0 by host                   before the last, not judged
  move to 1.0.0 by ada                    not checked; a person's move, signed by ada
  not checked: whether the key of ada is a person's: the ledger of the trust domain says that, \
and the file holds none
  not checked: a landing's results: host signs by a key, and no file shows that what it signed \
landed on main
";
        let last = last_of("going-back.json", "2026-12-26");
        assert_eq!(
            (code, text),
            (render::REFUSED, format!("{FIRST}{start}{FILE}{rest}{last}"))
        );
    }

    #[test]
    fn proof_answer_that_is_refused_exits_1_with_the_reason() {
        let (code, text) = case("wrong-key.json", &[]);
        let start =
            "  starts at the channel's first move to 1.0.0, your first, compared with no move
";
        let rest = "  web.tar.gz  provenance by host                    counts
  web.tar.gz  verdict shop:test by queue            counts
  move to 1.0.0 by no signer that the policy tells  refused: it names host as its signer, and no \
signer that the policy lists made it; no person's signature
";
        let last = last_of("wrong-key.json", "2026-12-22");
        assert_eq!(
            (code, text),
            (render::REFUSED, format!("{FIRST}{start}{FILE}{rest}{last}"))
        );
    }

    #[test]
    fn proof_answer_names_the_repository_that_a_carried_result_is_of() {
        let (code, text) = case("another-repositorys-result.json", &[]);
        assert_eq!(code, render::REFUSED);
        let mut lines = text.lines();
        let result = lines.find(|line| line.contains("shop:test")).unwrap();
        let last = lines.find(|line| line.contains("move to 1.0.0")).unwrap();
        for line in [result, last] {
            assert!(line.contains("refused"), "{line}");
            assert!(line.contains("https://github.com/acme/site"), "{line}");
        }
    }

    #[test]
    fn proof_answer_as_json_has_three_values() {
        for (file, answer, holds, code) in [
            ("signed-by-a-workflow.json", "counts", true, render::OK),
            ("one-file.json", "not_checked", false, render::REFUSED),
            ("wrong-key.json", "refused", false, render::REFUSED),
        ] {
            let (exit, text) = case(file, &["--json"]);
            let json: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(json["answer"], "ok");
            let value = &json["value"];
            assert_eq!(value["last"]["answer"], answer, "{file}");
            assert!(value["move"].as_str().unwrap().starts_with("sha256:"));
            assert_eq!(value["last"]["why"].is_null(), holds, "{file}");
            assert_eq!(value["holds"], holds, "{file}");
            assert_eq!(exit, code, "{file}");
        }
    }

    /// The notes of a version and a record of a type that this timber does not
    /// know are named, and the exit is as without them.
    #[test]
    fn proof_answer_names_the_notes_and_each_record_of_an_unknown_type() {
        let file = cases().join("../proof.json");
        let mut proof: serde_json::Value =
            serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        let dir = TempDir::new().unwrap();
        fs::copy(cases().join("policy.toml"), dir.path().join("policy.toml")).unwrap();
        let answered = |proof: &serde_json::Value| {
            fs::write(dir.path().join("proof.json"), proof.to_string()).unwrap();
            let args = [&["--proof", "proof.json", "--first"], READER].concat();
            proved(dir.path(), &args)
        };
        let before = answered(&proof);
        assert!(before
            .1
            .contains("  notes, no file to install, manifest sha256:"));
        let unknown = timber_fakes::form::signed_by(
            "host",
            br#"{"predicateType":"https://later.example/withdrawn/v1"}"#.to_vec(),
        );
        let entry = {
            use base64::Engine as _;
            base64::engine::general_purpose::STANDARD.encode(unknown.written())
        };
        proof["claims"].as_array_mut().unwrap().push(entry.into());
        let after = answered(&proof);
        assert_eq!(after.0, before.0);
        let told = "  record https://later.example/withdrawn/v1  not checked: ";
        assert!(after.1.contains(told), "{}", after.1);
    }

    #[test]
    fn proof_answer_for_a_file_that_is_no_proof_exits_3_naming_it() {
        let (code, text) = case("policy.toml", &[]);
        assert_eq!(code, render::UNREADABLE);
        assert!(text.contains("policy.toml"), "{text}");
        // So does a policy file that is none.
        let mut args = without("--policy-file");
        args.extend([
            "--proof",
            "one-file.json",
            "--policy-file",
            "one-file.json",
            "--first",
        ]);
        let (code, text) = proved(&cases(), &args);
        assert_eq!(code, render::UNREADABLE);
        assert!(text.contains("one-file.json"), "{text}");
    }

    #[test]
    fn proof_answer_for_a_file_that_is_not_there_exits_4_naming_it() {
        let (code, text) = case("none.json", &[]);
        assert_eq!(code, render::ABSENT);
        assert!(text.contains("none.json"), "{text}");
        let mut args = without("--policy-file");
        args.extend([
            "--proof",
            "one-file.json",
            "--policy-file",
            "none.toml",
            "--first",
        ]);
        let (code, text) = proved(&cases(), &args);
        assert_eq!(code, render::ABSENT);
        assert!(text.contains("none.toml"), "{text}");
    }

    /// A root file that the policy names is read from the policy's own folder,
    /// and one that is not there is unreadable, naming it.
    #[test]
    fn proof_answer_reads_each_root_file_beside_the_policy() {
        let dir = TempDir::new().unwrap();
        let mine = dir.path().join("mine");
        fs::create_dir_all(mine.join("roots")).unwrap();
        fs::copy(
            cases().join("signed-by-a-workflow.json"),
            dir.path().join("proof.json"),
        )
        .unwrap();
        let policy = fs::read_to_string(cases().join("policy.toml")).unwrap();
        let named = format!("{policy}\n[roots.acme]\ntrusted_root = \"roots/acme.json\"\n");
        fs::write(mine.join("policy.toml"), named).unwrap();
        let mut args = without("--policy-file");
        args.extend([
            "--proof",
            "proof.json",
            "--policy-file",
            "mine/policy.toml",
            "--first",
        ]);

        let (code, text) = proved(dir.path(), &args);
        assert_eq!(code, render::UNREADABLE);
        assert!(text.contains("roots/acme.json"), "{text}");
        fs::copy(cases().join("sigstore.json"), mine.join("roots/acme.json")).unwrap();
        assert_eq!(proved(dir.path(), &args).0, render::OK);
    }
    // Requirement: The reader's own files are held to the proof
    // Requirement: A file that is not there is told apart from a wrong one

    /// The case that a workflow signed, whose last move counts, checked with
    /// the files `given`, each a name and its bytes, in a folder of their own.
    fn downloaded(given: &[(&str, &str)], more: &[&str]) -> (i32, String) {
        let dir = TempDir::new().unwrap();
        for (name, bytes) in given {
            fs::write(dir.path().join(name), bytes).unwrap();
        }
        let paths: Vec<PathBuf> = given
            .iter()
            .map(|(name, _)| dir.path().join(name))
            .collect();
        let mut args = more.to_vec();
        for path in &paths {
            args.extend(["--file", path.to_str().unwrap()]);
        }
        case("signed-by-a-workflow.json", &args)
    }

    /// The bytes of the version's one file.
    const WEB: (&str, &str) = ("web.tar.gz", "file web.tar.gz 1.0.0");

    #[test]
    fn proof_file_that_is_the_versions_exits_0() {
        let (code, text) = downloaded(&[WEB], &[]);
        assert_eq!(code, render::OK, "{text}");
        let line = "  your file web.tar.gz  matches the proof\n";
        assert!(text.contains(line), "{text}");
    }

    /// The move counts, and the exit is no yes.
    #[test]
    fn proof_file_that_was_changed_exits_1_naming_both_digests() {
        let (code, text) = downloaded(&[("web.tar.gz", "changed bytes")], &[]);
        let changed = Digest::of(b"changed bytes");
        let start =
            "  starts at the channel's first move to 1.0.0, your first, compared with no move
";
        let given = format!(
            "  your file web.tar.gz  refused: its SHA-256 is {}, and the proof gives \
             949d285e57600d4732bb5546d45a376d6dfaf001d3ddab395e9c025649832140 for web.tar.gz\n",
            changed.hex()
        );
        let rest = "  web.tar.gz  provenance by ci            counts
  web.tar.gz  verdict shop:test by queue  counts
  move to 1.0.0 by ci                     counts; landed by its run on main; no person's signature
";
        let last = last_of("signed-by-a-workflow.json", "2026-12-22");
        assert_eq!(
            (code, text),
            (
                render::REFUSED,
                format!("{FIRST}{start}{FILE}{given}{rest}{last}")
            )
        );
    }

    #[test]
    fn proof_file_beside_a_right_one_is_refused_alone_in_the_json() {
        let extra = ("extra.tar.gz", "changed bytes");
        let (code, text) = downloaded(&[WEB, extra], &["--json"]);
        assert_eq!(code, render::REFUSED);
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        let value = &json["value"];
        assert_eq!(value["given"][0]["answer"], "matches");
        assert_eq!(value["given"][1]["answer"], "refused");
        let why = value["given"][1]["why"].as_str().unwrap();
        assert_eq!(
            why,
            "the version has no file extra.tar.gz; it has web.tar.gz"
        );
        assert_eq!(value["last"]["answer"], "counts");
        assert_eq!(value["holds"], false);
    }

    #[test]
    fn proof_file_that_is_not_there_exits_4_naming_it_by_the_path_given() {
        let missing = ["--file", "downloads/web.tar.gz"];
        let (code, text) = case("signed-by-a-workflow.json", &missing);
        assert_eq!(code, render::ABSENT);
        assert!(text.contains("downloads/web.tar.gz"), "{text}");
        assert!(!text.contains("refused"), "{text}");
        // So does a proof that was not downloaded.
        let (code, text) = case("timber-proof.json", &[]);
        assert_eq!(code, render::ABSENT);
        assert!(text.contains("timber-proof.json"), "{text}");
    }

    // Requirement: A reader can name one signer in place of a policy file

    /// The proof `file` checked by a reader who names `signer` alone.
    fn by_one(file: &str, signer: &str) -> (i32, String) {
        let mut args = without("--policy-file");
        args.extend(["--proof", file, "--signer", signer, "--first"]);
        proved(&cases(), &args)
    }

    const MAIN: &str = "https://github.com/acme/shop/.github/workflows/timber.yml@refs/heads/main";

    #[test]
    fn proof_signer_that_is_the_workflow_on_main_exits_0() {
        let (code, text) = by_one("signed-by-a-workflow.json", MAIN);
        assert_eq!(code, render::OK, "{text}");
        assert!(text.contains("landed by its run on main"), "{text}");
        let other = MAIN.replace("timber.yml", "other.yml");
        assert_eq!(
            by_one("signed-by-a-workflow.json", &other).0,
            render::REFUSED
        );
    }

    #[test]
    fn proof_signer_that_is_a_key_leaves_the_landing_unchecked() {
        for (file, signer) in [
            ("signed-by-a-key-service.json", "acme-versions.pem"),
            ("one-file.json", "host.pub"),
        ] {
            let (code, text) = by_one(file, signer);
            assert_eq!(code, render::REFUSED, "{text}");
            let not_checked = text
                .lines()
                .filter(|line| line.starts_with("  not checked"));
            let not_checked: Vec<&str> = not_checked.collect();
            assert_eq!(not_checked.len(), 1, "{text}");
            assert!(not_checked[0].contains("a landing's results"), "{text}");
        }
        let (code, text) = by_one("one-file.json", "acme-versions.pem");
        assert_eq!(code, render::REFUSED);
        assert!(text.contains("refused"), "{text}");
    }

    #[test]
    fn proof_signer_in_a_file_with_no_key_or_not_there_is_named_by_its_path() {
        for (signer, exit) in [
            ("cases.json", render::UNREADABLE),
            ("none.pub", render::ABSENT),
        ] {
            let (code, text) = by_one("one-file.json", signer);
            assert_eq!(code, exit, "{text}");
            assert!(text.contains(signer), "{text}");
        }
    }

    #[test]
    fn proof_signer_beside_a_policy_file_is_refused() {
        let args = [&["--proof", "none.json"], READER, &["--signer", MAIN]].concat();
        let said = parsed(&args).unwrap_err();
        assert!(said.contains("--policy-file"), "{said}");
    }

    /// Nothing is checked, and the words name who the records say signed them.
    #[test]
    fn proof_signer_and_policy_file_both_lacking_checks_nothing() {
        let mut args = without("--policy-file");
        args.extend(["--proof", "signed-by-a-workflow.json", "--first"]);
        assert_eq!(proved(&cases(), &args), (render::ARGUMENTS, String::new()));
        let proof = fs::read(cases().join("signed-by-a-workflow.json")).unwrap();
        let said = proof::nobody_named(&serde_json::from_slice(&proof).unwrap());
        assert!(said.starts_with("nothing was checked"), "{said}");
        for what in [
            &format!("provenance  by {MAIN}"),
            &format!("move  by {MAIN}"),
            "--signer",
            "--policy-file",
        ] {
            assert!(said.contains(what), "{what}: {said}");
        }
    }
}
