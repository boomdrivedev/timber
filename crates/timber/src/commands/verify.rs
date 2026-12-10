//! `timber verify <version>`: which signer the policy names made each
//! attestation on a version, and whether each counts
//! (a-lapsed-signers-signature-is-made-and-expired,
//! a-claim-counts-only-through-a-signer-the-policy-names), and the
//! notes it carries
//! (a-versions-notes-are-rendered-by-the-version-rules-tool). The
//! trusted root that a drive's export is checked under, read from its
//! file: the head keys, the signers and the Sigstore instance, and the
//! signer profiles built verify-only under it, reaching no service
//! (a-bundle-is-verified-under-a-given-root-with-no-service).

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use clap::Args;
use timber_core::{verify, HeadKey, Verified, VerifyAsk};
use timber_seams::{
    Audience, Branch, ChannelId, ChannelName, ComponentName, NamedSigner, SeamError, SeamResult,
    Signer, Version,
};

use crate::bindings::unreadable;
use crate::profiles::policy::file::signer;
use crate::profiles::signer::{instance, read_sigstore, unreaching};
use crate::{render, Binding};

#[derive(Debug, Args)]
pub struct VerifyArgs {
    /// The version to verify, bare of its component's prefix.
    pub version: String,
    /// The component it is a version of; needed only where more than one
    /// is declared.
    #[arg(long)]
    pub component: Option<String>,
    /// The branch whose landed revisions hold the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// The audience whose policy names the signers: `acceptance`,
    /// `layout` or `channel:<name>`.
    #[arg(long, default_value = "acceptance", value_parser = audience)]
    pub policy: Audience,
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
        version: Version::new(&args.version),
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
