//! The trusted root a drive's export is checked under, read from its
//! text: `[heads] keys`, the Ed25519 public key of each stage that signs
//! tree heads; each `[signers.<id>]`, in the policy file's form; and
//! `[sigstore]`, in the bindings file's form
//! (a-drives-export-is-verified-by-timbers-verify,
//! a-bundle-is-verified-under-a-given-root-with-no-service). It reads no
//! file: the binary gives the text of the file and its path, the name each
//! answer gives the root, and the page gives the text and the name `trust`.
//! The policy file's reader of a `[signers.<id>]` table and the bindings
//! file's reader of `[sigstore]` are this module's, so the three read one
//! form.
//!
//! A signer's `installations`, the installations its reports count for, is
//! read as a list of text and judged no further here
//! (a-report-signer-that-names-installations-counts-only-for-them): the
//! policy file refuses one out of form, and a trusted root declares no
//! installation, so any list of text there is read and narrows no step.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use timber_seams::{ClaimKind, Digest, NamedSigner, Root, SeamError, SeamResult, SignerId, Source};

use crate::export::HeadKey;

/// The trusted root as read: its head keys, none where it gives none; its
/// signers, in the order it lists them; and the Sigstore instance its
/// `[sigstore]` names, none where it names none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trust {
    pub heads: Vec<HeadKey>,
    pub signers: Vec<NamedSigner>,
    pub sigstore: Option<Sigstore>,
}

/// The Sigstore instance `[sigstore]` names: the paths of its trusted
/// root and its signing configuration (118, 142, C.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sigstore {
    pub root: PathBuf,
    pub signing: PathBuf,
}

/// `at` of the input that `named` names, `[landing]` or `[signing] key`,
/// or the whole input where `at` is none, could not be read, for `said`:
/// unreadable, from the host, naming the input and `at`.
pub fn unreadable(named: &str, at: Option<&str>, said: impl Into<String>) -> SeamError {
    let what = match at {
        Some(at) => format!("{named}, {at}"),
        None => named.to_string(),
    };
    SeamError::unreadable(&Source::host(named), what, Some(said.into()))
}

/// `text` as a path: absolute, or beginning `~/` and expanded against
/// `home`; unreadable naming `at` of the input `named` otherwise, since a
/// relative path would mean another file in each working directory.
pub fn path_of(named: &str, home: Option<&Path>, at: &str, text: &str) -> SeamResult<PathBuf> {
    if Path::new(text).is_absolute() {
        return Ok(PathBuf::from(text));
    }
    match (text.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => Ok(home.join(rest)),
        (Some(_), None) => Err(unreadable(
            named,
            Some(at),
            format!("{text} begins ~/, and no home directory is set"),
        )),
        (None, _) => Err(unreadable(
            named,
            Some(at),
            format!("{text} is a relative path; a path here is absolute or begins ~/"),
        )),
    }
}

/// The trusted root whose text is `text`, named `named` in each answer,
/// its `~/` paths expanded against `home`: `[heads] keys`, each a 32-byte
/// Ed25519 public key in base64, none where it gives none; each
/// `[signers.<id>]` in the policy file's form; and `[sigstore]` in the
/// bindings file's form. Unreadable naming the root, and the table or key
/// where one is wrong, where the text is no TOML, holds a table besides
/// these three, or holds a key that is not 32 bytes of base64 or a signer
/// of no form.
pub fn trust(text: &str, named: &str, home: Option<&Path>) -> SeamResult<Trust> {
    let table: toml::Table =
        toml::from_str(text).map_err(|e| unreadable(named, None, e.to_string()))?;
    if let Some(other) = table
        .keys()
        .find(|k| !matches!(k.as_str(), "heads" | "signers" | "sigstore"))
    {
        return Err(unreadable(
            named,
            Some(&format!("[{other}]")),
            format!(
                "[{other}] is no table of a trusted root, which reads [heads], \
                 [signers.<id>] and [sigstore] alone"
            ),
        ));
    }
    let heads = match table.get("heads") {
        Some(heads) => head_keys(named, heads)?,
        None => Vec::new(),
    };
    let mut signers = Vec::new();
    if let Some(listed) = table.get("signers") {
        let listed = listed
            .as_table()
            .ok_or_else(|| unreadable(named, Some("[signers]"), "[signers] is not a table"))?;
        for (id, listing) in listed {
            let at = format!("[signers.{id}]");
            let listing = listing
                .as_table()
                .ok_or_else(|| unreadable(named, Some(&at), format!("{at} is not a table")))?;
            signers.push(
                signer(id, listing, &Roots::new()).map_err(|e| unreadable(named, Some(&at), e))?,
            );
        }
    }
    let sigstore = match table.get("sigstore") {
        Some(sigstore) => {
            let sigstore = sigstore.as_table().ok_or_else(|| {
                unreadable(named, Some("[sigstore]"), "[sigstore] is not a table")
            })?;
            Some(read_sigstore(named, home, sigstore)?)
        }
        None => None,
    };
    Ok(Trust {
        heads,
        signers,
        sigstore,
    })
}

/// `[heads]` of the trusted root `named`: its `keys`, each a head key.
fn head_keys(named: &str, heads: &toml::Value) -> SeamResult<Vec<HeadKey>> {
    let at = "[heads] keys";
    let heads = heads
        .as_table()
        .ok_or_else(|| unreadable(named, Some("[heads]"), "[heads] is not a table"))?;
    if let Some(other) = heads.keys().find(|k| k.as_str() != "keys") {
        return Err(unreadable(
            named,
            Some(&format!("[heads] {other}")),
            format!("[heads] names {other}, and reads keys alone"),
        ));
    }
    let Some(keys) = heads.get("keys") else {
        return Ok(Vec::new());
    };
    let keys = keys
        .as_array()
        .ok_or_else(|| unreadable(named, Some(at), format!("{at} is not a list")))?;
    keys.iter()
        .map(|key| {
            let text = key
                .as_str()
                .ok_or_else(|| unreadable(named, Some(at), format!("{key} is not a string")))?;
            HeadKey::parse(text).map_err(|why| unreadable(named, Some(at), why))
        })
        .collect()
}

/// The key of a `[signers.<name>]` table that lists a person, as
/// `<principal id>@<root>`, under a root that pins a trust domain
/// (a-policy-pins-its-trust-domain-by-its-first-entry).
pub const KEY: &str = "key";

/// A key no `[signers.<name>]` table names: a person is listed by
/// [`KEY`], and each table that names it is told so.
const PASSKEY: &str = "passkey";

/// The roots a file names, by name: each with the trust domain it pins,
/// none where it names a trusted root's file.
pub type Roots = BTreeMap<String, Option<Digest>>;

/// `[signers.<name>]` read as the signer a policy names: its one
/// verifier, the one key besides `kinds`, `checks` and `installations`;
/// what it may claim; and the installations its reports count for, as
/// written, none where the table names none, each entry for its reader to
/// judge; for a person, listed by `key`, the root of `roots` they are
/// listed under with the trust domain it pins. The policy file and an
/// export's trusted root each read their `[signers.<name>]` with it, in
/// the same form; a trusted root names no roots, so it lists no person.
pub fn signer(name: &str, table: &toml::Table, roots: &Roots) -> Result<NamedSigner, String> {
    if table.contains_key(PASSKEY) {
        return Err(format!(
            "[signers.{name}] names {PASSKEY}, and a person is listed by {KEY}, as {KEY} = \"<principal id>@<root>\""
        ));
    }
    let verifiers: Vec<(&String, &toml::Value)> = table
        .iter()
        .filter(|(key, _)| !matches!(key.as_str(), "kinds" | "checks" | "installations"))
        .collect();
    let (key, value) = match verifiers.as_slice() {
        [one] => *one,
        [] => {
            return Err(format!(
                "[signers.{name}] names no key that verifies it besides kinds, checks and installations"
            ))
        }
        several => {
            let mut keys: Vec<&str> = several.iter().map(|(k, _)| k.as_str()).collect();
            keys.sort_unstable();
            return Err(format!(
                "[signers.{name}] names {} besides kinds, checks and installations, and a signer is verified by one key",
                keys.join(", ")
            ));
        }
    };
    let verified_by = value
        .as_str()
        .ok_or_else(|| format!("[signers.{name}] {key} is not a string"))?;
    let root = if key == KEY {
        Some(person_root(name, verified_by, roots)?)
    } else {
        None
    };
    let kinds: Vec<ClaimKind> = list(name, table, "kinds")?;
    if kinds.contains(&ClaimKind::Acceptance) {
        return Err(format!(
            "[signers.{name}] names acceptance among its kinds, and timber signs none: each check of a move works out from a version's claims whether it carries every claim [acceptance] requires; remove it"
        ));
    }
    // No kind lets a signer sign a change of the policy: a member signs
    // one as an approver of the counted policy
    // (a-change-to-who-signs-a-persons-move-counts-once-an-approver-signs-it).
    if kinds.contains(&ClaimKind::PolicyChange) {
        return Err(format!(
            "[signers.{name}] names policy_change among its kinds, and no kind lets a signer sign a change of the policy: a member signs a change of the policy as an approver of the counted policy; remove it"
        ));
    }
    // Nor does one let a signer witness that a policy landed, which the
    // repository's timber workflow alone signs, as no listing of the
    // policy's says
    // (a-policys-landing-is-recorded-by-the-workflow-run-that-landed-it).
    if kinds.contains(&ClaimKind::PolicyLanding) {
        return Err(format!(
            "[signers.{name}] names policy_landing among its kinds, and the repository's timber workflow alone signs the record of a policy's landing; remove it"
        ));
    }
    // A signer makes a verdict, and a channel requires a check
    // (timber-asks-for-the-checks-that-a-channel-requires-of-a-version).
    if kinds.contains(&ClaimKind::Check) {
        return Err(format!(
            "[signers.{name}] names check among its kinds, and no claim is of that kind: a signer makes a verdict of a check, and check is what a channel requires; name verdict, and the check in checks"
        ));
    }
    Ok(NamedSigner {
        id: SignerId::new(name),
        verified_by: verified_by.to_string(),
        kinds,
        checks: list(name, table, "checks")?,
        root,
        installations: if table.contains_key("installations") {
            Some(list(name, table, "installations")?)
        } else {
            None
        },
        machines: None,
    })
}

/// The root of `roots` the person `listed`, `<principal id>@<root>`, is
/// listed under, or why `[signers.<name>]` cannot be read: a listing with
/// no `@` or no root, an id of no digest's form, or a root that no
/// `[roots]` table holds or that pins no trust domain
/// (a-policy-pins-its-trust-domain-by-its-first-entry).
fn person_root(name: &str, listed: &str, roots: &Roots) -> Result<Root, String> {
    let (id, root) = listed
        .split_once('@')
        .filter(|(_, root)| !root.is_empty())
        .ok_or_else(|| {
            format!(
                "[signers.{name}] names {KEY} = {listed:?}, and a person is listed as <principal id>@<root>"
            )
        })?;
    Digest::parse(id).map_err(|bad| {
        format!(
            "[signers.{name}] names {KEY} = {listed:?}, and a person is listed by their principal's id, `sha256:` and 64 lowercase hexadecimal digits: {bad}"
        )
    })?;
    let why = match roots.get(root) {
        Some(Some(domain)) => {
            return Ok(Root {
                name: root.to_string(),
                domain: domain.clone(),
            })
        }
        Some(None) => "which names a trusted root's file and pins no trust domain",
        None => "which no [roots] table holds",
    };
    Err(format!(
        "[signers.{name}] lists {id} under the root {root}, {why}: a person is listed under a root that pins a trust domain, [roots.{root}] domain"
    ))
}

/// A signer's `field`, a list, empty where the table names none.
fn list<T: serde::de::DeserializeOwned>(
    name: &str,
    table: &toml::Table,
    field: &str,
) -> Result<Vec<T>, String> {
    match table.get(field) {
        Some(value) => value
            .clone()
            .try_into()
            .map_err(|e: toml::de::Error| format!("[signers.{name}] {field}: {e}")),
        None => Ok(Vec::new()),
    }
}

/// The `[sigstore]` table of the input `named`, its `~/` paths expanded
/// against `home`: `root` and `signing`, both, each the path of a file in
/// Sigstore's own JSON; unreadable naming the input and the table or its
/// key where it names one without the other, a key besides them, or a
/// value that is no path, absolute or beginning `~/` (58, 59, core.19).
/// No file is read here.
pub fn read_sigstore(
    named: &str,
    home: Option<&Path>,
    table: &toml::Table,
) -> SeamResult<Sigstore> {
    if let Some(other) = table
        .keys()
        .find(|k| !matches!(k.as_str(), "root" | "signing"))
    {
        return Err(unreadable(
            named,
            Some(&format!("[sigstore] {other}")),
            format!("[sigstore] names {other}, and reads root and signing alone"),
        ));
    }
    if let [one] = table.keys().collect::<Vec<_>>()[..] {
        return Err(unreadable(
            named,
            Some("[sigstore]"),
            format!(
                "[sigstore] names {one} alone, and the table names both root, the instance's \
                 trusted root, and signing, its signing configuration"
            ),
        ));
    }
    let path = |key: &str| -> SeamResult<PathBuf> {
        let at = format!("[sigstore] {key}");
        let text = table
            .get(key)
            .and_then(toml::Value::as_str)
            .ok_or_else(|| unreadable(named, Some(&at), format!("{at} is not a string")))?;
        path_of(named, home, &at, text)
    };
    Ok(Sigstore {
        root: path("root")?,
        signing: path("signing")?,
    })
}

#[cfg(test)]
mod tests {
    use timber_seams::{ClaimKind, Seam, SignerId};

    use super::*;

    /// The name each answer gives the root in these tests.
    const NAMED: &str = "/home/ops/trust.toml";

    /// The words of an unreadable answer: what it names, and why.
    fn unread(answer: SeamResult<Trust>) -> (String, String) {
        match answer {
            Err(SeamError::Unreadable(u)) => {
                assert_eq!(u.source, Source::new(Seam::Host, NAMED));
                (u.what, u.said.unwrap_or_default())
            }
            Err(other) => panic!("not unreadable: {other}"),
            Ok(_) => panic!("read"),
        }
    }

    #[test]
    fn trust_reads_heads_signers_and_sigstore() {
        // design 6's example, its Sigstore instance named by its files.
        let text = r#"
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
"#;
        let home = Path::new("/home/ops");
        let trust = trust(text, NAMED, Some(home)).unwrap();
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
        assert_eq!(
            trust.sigstore,
            Some(Sigstore {
                root: home.join("sigstore/trusted_root.json"),
                signing: home.join("sigstore/signing_config.json"),
            })
        );
        // A `~/` path with no home is unreadable, naming its key.
        let (what, said) = unread(super::trust(text, NAMED, None));
        assert_eq!(what, format!("{NAMED}, [sigstore] root"));
        assert!(said.contains("no home directory is set"), "{said}");
    }

    /// The id of a principal, and the digest of the domain `acme` pins.
    const CHUCK: &str = "sha256:7c2f0ac4bd0ff2d5bb8b8e0b6d6a3a7f0f7c1d7f5e6b4a3928170605f4e3d2c1";
    const ACME: &str = "sha256:4c1f9be0c1a4e1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100";

    /// `[signers.chuck]` holding `line` and claiming a promotion, read
    /// where `acme` pins [`ACME`] and `files` names a trusted root's file.
    fn listed(line: &str) -> Result<NamedSigner, String> {
        let table: toml::Table =
            toml::from_str(&format!("{line}\nkinds = [\"promotion\"]\n")).unwrap();
        let roots = Roots::from([
            ("acme".to_string(), Some(Digest::parse(ACME).unwrap())),
            ("files".to_string(), None),
        ]);
        signer("chuck", &table, &roots)
    }

    /// A person is listed by their principal's id under a root that pins a
    /// trust domain, and handed with the root's name and that domain
    /// (policy-file: A person is listed by their principal's id under a
    /// pinned domain).
    #[test]
    fn a_person_is_listed_by_their_principals_id_under_a_pinned_domain() {
        let read = listed(&format!("key = \"{CHUCK}@acme\"")).unwrap();
        assert_eq!(
            read,
            NamedSigner {
                id: SignerId::new("chuck"),
                verified_by: format!("{CHUCK}@acme"),
                kinds: vec![ClaimKind::Promotion],
                checks: vec![],
                root: Some(Root {
                    name: "acme".into(),
                    domain: Digest::parse(ACME).unwrap(),
                }),
                machines: None,
                installations: None,
            }
        );
        assert_eq!(read.principal(), Some(Digest::parse(CHUCK).unwrap()));
    }

    /// `passkey` is refused naming the table, itself and how a person is
    /// listed, beside another key and alone (policy-file: `passkey` is no
    /// key of a signer's table).
    #[test]
    fn a_passkey_is_refused_saying_how_a_person_is_listed() {
        for line in [
            "passkey = \"mbr_7Q2@acme\"".to_string(),
            format!("passkey = \"mbr_7Q2@acme\"\nkey = \"{CHUCK}@acme\""),
        ] {
            assert_eq!(
                listed(&line).unwrap_err(),
                "[signers.chuck] names passkey, and a person is listed by key, as key = \"<principal id>@<root>\""
            );
        }
    }

    /// A `key` of another form is refused naming the table and what is
    /// wrong with it (policy-file: A person's listing outside its form is
    /// unreadable).
    #[test]
    fn a_key_of_another_form_is_refused_naming_what_is_wrong() {
        for (key, said) in [
            (
                "hello".to_string(),
                "a person is listed as <principal id>@<root>".to_string(),
            ),
            (
                format!("{CHUCK}@"),
                "a person is listed as <principal id>@<root>".to_string(),
            ),
            (
                "mbr_7Q2@acme".to_string(),
                "a person is listed by their principal's id".to_string(),
            ),
            (
                format!("{CHUCK}@other"),
                "under the root other, which no [roots] table holds".to_string(),
            ),
            (
                format!("{CHUCK}@files"),
                "under the root files, which names a trusted root's file and pins no trust domain"
                    .to_string(),
            ),
        ] {
            let refused = listed(&format!("key = {key:?}")).unwrap_err();
            assert!(refused.starts_with("[signers.chuck] "), "{refused}");
            assert!(refused.contains(&said), "{refused}");
        }
        // An export's trusted root names no roots, so it lists no person.
        let (what, said) = unread(trust(
            &format!("[signers.chuck]\nkey = \"{CHUCK}@acme\"\n"),
            NAMED,
            None,
        ));
        assert_eq!(what, format!("{NAMED}, [signers.chuck]"));
        assert!(said.contains("which no [roots] table holds"), "{said}");
    }

    #[test]
    fn trust_short_key_is_unreadable() {
        let (what, said) = unread(trust(
            "[heads]\nkeys = [\"fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0w==\"]\n",
            NAMED,
            None,
        ));
        assert_eq!(what, format!("{NAMED}, [heads] keys"));
        assert_eq!(
            said,
            "`fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0w==` is 31 bytes, and an Ed25519 \
             public key is 32"
        );
    }

    #[test]
    fn trust_with_no_head_key_reads() {
        let trust = trust(
            "[signers.ops]\nssh = \"ops-key\"\nkinds = [\"report\"]\n",
            NAMED,
            None,
        )
        .unwrap();
        assert!(trust.heads.is_empty());
        assert_eq!(trust.signers.len(), 1);
        assert_eq!(trust.sigstore, None);
        assert!(super::trust("[heads]\n", NAMED, None)
            .unwrap()
            .heads
            .is_empty());
        let trust = super::trust("", NAMED, None).unwrap();
        assert!(trust.heads.is_empty() && trust.signers.is_empty());
    }

    #[test]
    fn trust_unknown_table_is_unreadable() {
        let (what, said) = unread(trust("[policy]\nchannels = []\n", NAMED, None));
        assert_eq!(what, format!("{NAMED}, [policy]"));
        assert!(
            said.contains("reads [heads], [signers.<id>] and [sigstore] alone"),
            "{said}"
        );
        let (what, _) = unread(trust("[heads]\nkey = []\n", NAMED, None));
        assert_eq!(what, format!("{NAMED}, [heads] key"));
        let (what, said) = unread(trust("[signers.ops]\nkinds = [\"report\"]\n", NAMED, None));
        assert_eq!(what, format!("{NAMED}, [signers.ops]"));
        assert!(said.contains("names no key that verifies it"), "{said}");
        let (what, said) = unread(trust("[sigstore]\nroot = \"/r.json\"\n", NAMED, None));
        assert_eq!(what, format!("{NAMED}, [sigstore]"));
        assert!(said.contains("names root alone"), "{said}");
    }

    #[test]
    fn trust_reads_a_signers_installations() {
        let listed = |line: &str| {
            trust(
                &format!("[signers.ops]\nssh = \"ssh-ed25519 AAAA\"\n{line}\n"),
                NAMED,
                None,
            )
        };
        let read = |line: &str| {
            let [ops] = listed(line).unwrap().signers.try_into().unwrap();
            assert_eq!(ops.verified_by, "ssh-ed25519 AAAA");
            ops.installations
        };
        assert_eq!(read("kinds = [\"report\"]"), None);
        assert_eq!(
            read("kinds = [\"report\"]\ninstallations = [\"control-plane.staging\"]"),
            Some(vec!["control-plane.staging".to_string()])
        );
        // A trusted root declares no installation, so it judges no list.
        assert_eq!(
            read("kinds = [\"report\"]\ninstallations = []"),
            Some(vec![])
        );
        assert_eq!(
            read("kinds = [\"provenance\"]\ninstallations = [\"staging\"]"),
            Some(vec!["staging".to_string()])
        );

        for other in ["\"staging\"", "[1]"] {
            let (what, said) = unread(listed(&format!(
                "kinds = [\"report\"]\ninstallations = {other}"
            )));
            assert_eq!(what, format!("{NAMED}, [signers.ops]"));
            assert!(said.contains("[signers.ops] installations"), "{said}");
        }
        // The list is never the verifier.
        let (_, said) = unread(trust(
            "[signers.ops]\ninstallations = [\"staging\"]\n",
            NAMED,
            None,
        ));
        assert_eq!(
            said,
            "[signers.ops] names no key that verifies it besides kinds, checks and installations"
        );
        let (_, said) = unread(listed("key = \"k\"\ninstallations = [\"staging\"]"));
        assert_eq!(
            said,
            "[signers.ops] names key, ssh besides kinds, checks and installations, and a signer is verified by one key"
        );
    }

    #[test]
    fn trust_that_is_no_toml_is_unreadable() {
        let (what, said) = unread(trust("[heads\nkeys = 1", NAMED, None));
        assert_eq!(what, NAMED);
        assert!(!said.is_empty());
    }
}
