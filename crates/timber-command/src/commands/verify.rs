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
    Audience, Branch, ChannelId, ChannelName, ComponentName, NamedSigner, SeamError, SeamResult,
    Signer, Source, Version,
};

use crate::bindings::unreadable;
use crate::profiles::signer::{instance, unreaching};
use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct VerifyArgs {
    /// The version to verify, bare of its component's prefix.
    #[arg(required_unless_present = "export")]
    pub version: Option<String>,
    /// The component it is a version of; needed only where more than one
    /// is declared.
    #[arg(long, conflicts_with = "export")]
    pub component: Option<String>,
    /// The branch whose landed revisions hold the policy.
    #[arg(long, default_value = "main", conflicts_with = "export")]
    pub branch: String,
    /// The audience whose policy names the signers: `acceptance`,
    /// `layout` or `channel:<name>`.
    #[arg(long, default_value = "acceptance", value_parser = audience, conflicts_with = "export")]
    pub policy: Audience,
    /// A drive's export to check in place of a version: a folder of one
    /// JSON document for each store, checked under --trust alone.
    #[arg(
        long,
        value_name = "FOLDER",
        requires = "trust",
        conflicts_with = "version"
    )]
    pub export: Option<PathBuf>,
    /// The trusted root an export is checked under: the keys that sign
    /// tree heads, the signers of steps and the Sigstore instance.
    #[arg(long, value_name = "FILE", requires = "export")]
    pub trust: Option<PathBuf>,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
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
    let _ = if args.json {
        render::json(out, &answer)
    } else {
        text(out, &answer)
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
                .expect("clap takes a version wherever no export is given"),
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
        "{} ({}, {}): {}",
        store.store,
        store.class,
        store.file,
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
                    step.name,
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
        Answer::Unproved(why) => format!("unproved: {why}"),
        Answer::Fails(why) => format!("fails: {why}"),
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
        assert_eq!(trust.profiles.len(), 4);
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
}
