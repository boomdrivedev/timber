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
use crate::profiles::policy::file::signer;
use crate::profiles::signer::{instance, read_sigstore, unreaching};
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
        "{} {} ({}) from {}: index {}, under the policy for {}",
        verified.component,
        verified.version,
        verified.tag,
        verified.revision,
        verified.index,
        match &verified.audience {
            Audience::Acceptance => "acceptance".to_string(),
            Audience::Layout => "a layout".to_string(),
            Audience::Channel(channel) => format!("channel {channel}"),
        }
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
    Ok(())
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

/// The trusted root at `file`, its `~/` paths expanded against `home`:
/// `[heads] keys`, each a 32-byte Ed25519 public key in base64, none
/// where it gives none; each `[signers.<id>]` in the policy file's form;
/// and `[sigstore]` in the bindings file's form, Sigstore's public-good
/// instance where it gives none. The signer profiles are built verify-only,
/// as `status` builds them, and reach no service. Unreadable naming the
/// file, and the table or key where one is wrong, where the file cannot be
/// read, is no TOML, holds a table besides these three, or holds a key that
/// is not 32 bytes of base64 or a signer of no form.
pub fn trust(file: &Path, home: Option<&Path>) -> SeamResult<Trust> {
    let text = fs::read_to_string(file).map_err(|e| unreadable(file, None, e.to_string()))?;
    let table: toml::Table =
        toml::from_str(&text).map_err(|e| unreadable(file, None, e.to_string()))?;
    if let Some(other) = table
        .keys()
        .find(|k| !matches!(k.as_str(), "heads" | "signers" | "sigstore"))
    {
        return Err(unreadable(
            file,
            Some(&format!("[{other}]")),
            format!(
                "[{other}] is no table of a trusted root, which reads [heads], \
                 [signers.<id>] and [sigstore] alone"
            ),
        ));
    }
    let heads = match table.get("heads") {
        Some(heads) => head_keys(file, heads)?,
        None => Vec::new(),
    };
    let mut signers = Vec::new();
    if let Some(listed) = table.get("signers") {
        let listed = listed
            .as_table()
            .ok_or_else(|| unreadable(file, Some("[signers]"), "[signers] is not a table"))?;
        for (id, listing) in listed {
            let at = format!("[signers.{id}]");
            let listing = listing
                .as_table()
                .ok_or_else(|| unreadable(file, Some(&at), format!("{at} is not a table")))?;
            signers.push(signer(id, listing).map_err(|e| unreadable(file, Some(&at), e))?);
        }
    }
    let sigstore = match table.get("sigstore") {
        Some(sigstore) => {
            let sigstore = sigstore
                .as_table()
                .ok_or_else(|| unreadable(file, Some("[sigstore]"), "[sigstore] is not a table"))?;
            Some(read_sigstore(file, home, sigstore)?)
        }
        None => None,
    };
    let instance = instance(file, sigstore.as_ref())?;
    Ok(Trust {
        heads,
        signers,
        profiles: unreaching(&instance),
    })
}

/// `[heads]` of the trusted root at `file`: its `keys`, each a head key.
fn head_keys(file: &Path, heads: &toml::Value) -> SeamResult<Vec<HeadKey>> {
    let at = "[heads] keys";
    let heads = heads
        .as_table()
        .ok_or_else(|| unreadable(file, Some("[heads]"), "[heads] is not a table"))?;
    if let Some(other) = heads.keys().find(|k| k.as_str() != "keys") {
        return Err(unreadable(
            file,
            Some(&format!("[heads] {other}")),
            format!("[heads] names {other}, and reads keys alone"),
        ));
    }
    let Some(keys) = heads.get("keys") else {
        return Ok(Vec::new());
    };
    let keys = keys
        .as_array()
        .ok_or_else(|| unreadable(file, Some(at), format!("{at} is not a list")))?;
    keys.iter()
        .map(|key| {
            let text = key
                .as_str()
                .ok_or_else(|| unreadable(file, Some(at), format!("{key} is not a string")))?;
            HeadKey::parse(text).map_err(|why| unreadable(file, Some(at), why))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;
    use timber_seams::{ClaimKind, SignerId};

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

    #[test]
    fn trust_reads_heads_signers_and_sigstore() {
        // design 6's example, its Sigstore instance the production
        // instance's files.
        let (dir, file) = written(
            r#"
[heads]
keys = ["fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0+I="]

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
        assert_eq!(
            trust.heads,
            [HeadKey::parse("fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0+I=").unwrap()]
        );
        let signers: Vec<(SignerId, Vec<ClaimKind>)> = trust
            .signers
            .iter()
            .map(|s| (s.id.clone(), s.kinds.clone()))
            .collect();
        assert_eq!(
            signers,
            [
                (
                    SignerId::new("main"),
                    vec![ClaimKind::Promotion, ClaimKind::Link]
                ),
                (
                    SignerId::new("ops"),
                    vec![ClaimKind::Promotion, ClaimKind::Report]
                ),
            ]
        );
        assert_eq!(
            trust.signers[0].verified_by,
            "https://github.com/acme/shop/.github/workflows/ci.yml@refs/heads/main"
        );
        assert_eq!(trust.profiles.len(), 3);
        assert!(trust.profiles.iter().any(|p| p.reads(&trust.signers[0])));
        assert!(trust.profiles.iter().any(|p| p.reads(&trust.signers[1])));
        // A [sigstore] that names a file not there is unreadable.
        fs::remove_file(at.join("signing_config.json")).unwrap();
        let (what, _) = unread(super::trust(&file, Some(dir.path())));
        assert!(what.ends_with("[sigstore] signing"), "{what}");
    }

    #[test]
    fn trust_short_key_is_unreadable() {
        let (_dir, file) =
            written("[heads]\nkeys = [\"fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0w==\"]\n");
        let (what, said) = unread(trust(&file, None));
        assert_eq!(what, format!("{}, [heads] keys", file.display()));
        assert_eq!(
            said,
            "`fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0w==` is 31 bytes, and an Ed25519 \
             public key is 32"
        );
    }

    #[test]
    fn trust_with_no_head_key_reads() {
        let (_dir, file) = written("[signers.ops]\nkey = \"ops-key\"\nkinds = [\"report\"]\n");
        let trust = trust(&file, None).unwrap();
        assert!(trust.heads.is_empty());
        assert_eq!(trust.signers.len(), 1);
        let (_dir, file) = written("[heads]\n");
        assert!(super::trust(&file, None).unwrap().heads.is_empty());
        let (_dir, file) = written("");
        let trust = super::trust(&file, None).unwrap();
        assert!(trust.heads.is_empty() && trust.signers.is_empty());
    }

    #[test]
    fn trust_unknown_table_is_unreadable() {
        let (_dir, file) = written("[policy]\nchannels = []\n");
        let (what, said) = unread(trust(&file, None));
        assert_eq!(what, format!("{}, [policy]", file.display()));
        assert!(
            said.contains("reads [heads], [signers.<id>] and [sigstore] alone"),
            "{said}"
        );
        let (_dir, file) = written("[heads]\nkey = []\n");
        let (what, _) = unread(trust(&file, None));
        assert_eq!(what, format!("{}, [heads] key", file.display()));
        let (_dir, file) = written("[signers.ops]\nkinds = [\"report\"]\n");
        let (what, said) = unread(trust(&file, None));
        assert_eq!(what, format!("{}, [signers.ops]", file.display()));
        assert!(said.contains("names no key that verifies it"), "{said}");
    }

    #[test]
    fn trust_file_that_does_not_read_is_unreadable() {
        let dir = TempDir::new().unwrap();
        let missing = dir.path().join("trust.toml");
        let (what, said) = unread(trust(&missing, None));
        assert_eq!(what, missing.display().to_string());
        assert!(!said.is_empty());
        let (_dir, file) = written("[heads\nkeys = 1");
        let (what, said) = unread(trust(&file, None));
        assert_eq!(what, file.display().to_string());
        assert!(!said.is_empty());
    }
}
