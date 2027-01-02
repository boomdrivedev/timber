//! The signer seam's profiles, the reading of the host's `[signing]`,
//! the binding of every signer profile
//! (the-host-binds-its-seams-in-one-file), and the host's own signer as
//! the host trusts it for reading.

pub mod host_key;
pub mod kms;
pub mod person_key;
#[cfg(test)]
mod tests;
pub mod workflow;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ssh_key::PublicKey;
use timber_seams::domain::KeyLine;
use timber_seams::{NamedSigner, SeamError, SeamResult, Signer, SignerId};

use crate::bindings::{path_of, unreadable};
use host_key::{public_half, HostKey};
use kms::{KeyArn, Kms};
use workflow::{Instance, Workflow};

/// The Sigstore instance `[sigstore]` names, as timber-verify reads it for
/// the bindings file and a trusted root alike.
pub use timber_verify::trust::Sigstore;

/// What the host signs with: the identity `[signing]` names and its key,
/// or the given host key where the file names no `[signing]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signing {
    /// A host key: the signer's name and its key file's path, in the
    /// landing's own `[signing]` shape.
    HostKey { signer: SignerId, key: PathBuf },
    /// A key in AWS KMS by its key ARN, which is the signer's name
    /// (the-key-service-signer-takes-a-p-256-key-by-its-arn).
    Kms(KeyArn),
    /// A GitHub Actions job's workflow identity, signing as the name
    /// `signer` with the job's ID token at each signature (C.9).
    Workflow { signer: SignerId },
    /// No `[signing]`: the host's given key, made by `timber init` or on its
    /// first sign and kept in weir's store of keys, the path beside which its
    /// public half lies, and
    /// the name it signs as (the-host-binds-its-seams-in-one-file).
    Given { signer: SignerId, key: PathBuf },
}

/// The path beside which the given host key's public half lies, with `.pub`
/// added, under the user's data directory, beside the host's other made state
/// and apart from its configuration. The key itself lies in weir's store of
/// keys; a file here is an earlier timber's, and is refused.
pub const HOST_KEY: &str = "timber/host/signing.key";

impl Signing {
    /// The identity the host signs as.
    pub fn signer(&self) -> SignerId {
        match self {
            Signing::HostKey { signer, .. }
            | Signing::Given { signer, .. }
            | Signing::Workflow { signer } => signer.clone(),
            Signing::Kms(key) => SignerId::new(key.as_str()),
        }
    }
}

/// What a publish or a promote signs with where the bindings file names
/// no `[signing]` (the-host-binds-its-seams-in-one-file): the given host
/// key, its public half beside [`HOST_KEY`] under `data`, the user's data directory the given
/// layout is under, signing as [`given_signer`] names it from the key's
/// public half, `signing.key.pub`. That public half is the one file
/// read, and nothing is made: `timber init` makes the key, or its first sign.
pub fn given(data: &Path) -> SeamResult<Signing> {
    let key = data.join(HOST_KEY);
    let signer = given_signer(&public_half(&key))?;
    Ok(Signing::Given { signer, key })
}

/// The name that the host signs as with `signing` and its key's public half,
/// the given key made where there is none; none for a key service's key,
/// which signs as its ARN, no machine's name, and signs no store's head, and
/// for a workflow identity, which has no key.
pub fn own_key(signing: &Signing) -> SeamResult<Option<(SignerId, KeyLine)>> {
    let profile = match signing {
        Signing::HostKey { signer, key } => HostKey::new(signer.clone(), key),
        Signing::Given { signer, key } => HostKey::given(signer.clone(), key),
        Signing::Kms(_) | Signing::Workflow { .. } => return Ok(None),
    };
    Ok(Some((signing.signer(), profile.made()?)))
}

/// Why no head is signed with `signing`, for the person who sets this
/// computer up; none for a key that signs one.
pub fn signs_no_head(signing: &Signing) -> Option<String> {
    let with = match signing {
        Signing::HostKey { .. } | Signing::Given { .. } => return None,
        Signing::Kms(_) => "a key in a key service",
        Signing::Workflow { .. } => "a workflow identity",
    };
    Some(format!(
        "this computer signs with {with}, which signs no store's head: a yes given here counts, but not for good, since it stops counting once its key is revoked"
    ))
}

/// The given host key's signer, whose public half is at `public`
/// (the-host-binds-its-seams-in-one-file): the name that file's one
/// line gives, its comment, where the file is there, so the name is
/// fixed once the key is made; the host's own name otherwise, as
/// [`host_signer`] cuts it. Unreadable naming the file where it holds
/// no OpenSSH public key line naming a signer, with the parser's words,
/// or naming the host's name where it cannot be read.
pub fn given_signer(public: &Path) -> SeamResult<SignerId> {
    let shown = || format!("the public key file {}", public.display());
    let text = match fs::read_to_string(public) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return host_signer(&host_name()?),
        Err(e) => {
            return Err(SeamError::unreadable(
                &HostKey::source(),
                shown(),
                Some(e.to_string()),
            ))
        }
    };
    let Some(line) = text.lines().map(str::trim).find(|line| !line.is_empty()) else {
        return Err(SeamError::unreadable(
            &HostKey::source(),
            shown(),
            Some(format!("{} holds no key line", public.display())),
        ));
    };
    let key = PublicKey::from_openssh(line)
        .map_err(|e| SeamError::unreadable(&HostKey::source(), shown(), Some(e.to_string())))?;
    match key.comment().trim() {
        "" => Err(SeamError::unreadable(
            &HostKey::source(),
            shown(),
            Some(format!(
                "{}'s key line names no signer after its key",
                public.display()
            )),
        )),
        signer => Ok(SignerId::new(signer)),
    }
}

/// The signer a host named `name` signs as: its first label, cut at its
/// first `.`, in lower case, so `Laptop.local` is `laptop`; unreadable
/// naming the host's name where that leaves nothing.
pub fn host_signer(name: &str) -> SeamResult<SignerId> {
    let label = name.split('.').next().unwrap_or_default().to_lowercase();
    if label.is_empty() {
        return Err(SeamError::unreadable(
            &HostKey::source(),
            "the host's name",
            Some(format!(
                "the host's name {name:?} has no first label to sign as"
            )),
        ));
    }
    Ok(SignerId::new(label))
}

/// The name that this computer signs as where nothing gives it another, by
/// which a person tells it from their others.
pub fn this_computer() -> SeamResult<SignerId> {
    host_signer(&host_name()?)
}

/// The host's name as the operating system answers it; unreadable naming
/// it, in the operating system's words, where it cannot be read.
fn host_name() -> SeamResult<String> {
    let mut name = [0u8; 256];
    // SAFETY: the pointer and the length are the buffer's own, and
    // gethostname writes no more than the length it is given.
    let made = unsafe { libc::gethostname(name.as_mut_ptr().cast(), name.len()) };
    if made != 0 {
        return Err(SeamError::unreadable(
            &HostKey::source(),
            "the host's name",
            Some(io::Error::last_os_error().to_string()),
        ));
    }
    let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
    String::from_utf8(name[..end].to_vec()).map_err(|e| {
        SeamError::unreadable(
            &HostKey::source(),
            "the host's name",
            Some(format!("the host's name is not UTF-8: {e}")),
        )
    })
}

/// One signer profile to bind, and the key or the name it signs with,
/// `None` or a verify-only host key where it only verifies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bound {
    HostKey(HostKey),
    Kms(Option<KeyArn>),
    Workflow(Option<SignerId>),
}

/// The one value `[signing] workflow` takes, GitHub Actions' (C.9).
pub const GITHUB_ACTIONS: &str = "github-actions";

/// The key no `[signing]` names: a person signs with their own key.
const PASSKEY: &str = "passkey";

/// The bindings file's `[signing]` table at `file`, its `~/` paths
/// expanded against `home`: `signer` and `key`, a host key, `kms` alone,
/// a KMS key by its key ARN, or `signer` and `workflow =
/// "github-actions"`, a GitHub Actions job's workflow identity; unreadable
/// naming the file and the table or the key otherwise
/// (absent-refused-and-unreadable-are-three-answers), and naming the file
/// and `[signing]` where it names `passkey`, since a person signs with
/// their own key and no host signs as one
/// (a-person-signs-each-act-with-the-key-itself).
pub fn read(file: &Path, home: Option<&Path>, table: &toml::Table) -> SeamResult<Signing> {
    if table.contains_key(PASSKEY) {
        return Err(unreadable(
            file,
            Some("[signing]"),
            format!(
                "[signing] names {PASSKEY}, and a person signs with their own key: no host \
                 signs as one, and a person is listed in the policy file, never bound by a host"
            ),
        ));
    }
    if table.contains_key("workflow") {
        return workflow_read(file, table);
    }
    if table.contains_key("kms") {
        let others: Vec<&str> = table
            .keys()
            .map(String::as_str)
            .filter(|k| *k != "kms")
            .collect();
        if !others.is_empty() {
            return Err(unreadable(
                file,
                Some("[signing]"),
                format!(
                    "[signing] names kms with {}, and a key service signer's name is its \
                     key's: the table names kms alone",
                    others.join(" and ")
                ),
            ));
        }
        let at = "[signing] kms";
        let text = table["kms"]
            .as_str()
            .ok_or_else(|| unreadable(file, Some(at), format!("{at} is not a string")))?;
        return KeyArn::parse(text)
            .map(Signing::Kms)
            .map_err(|not| unreadable(file, Some(at), not.words()));
    }
    if let Some(other) = table
        .keys()
        .find(|k| !matches!(k.as_str(), "signer" | "key"))
    {
        return Err(unreadable(
            file,
            Some(&format!("[signing] {other}")),
            format!("[signing] names {other}, and reads signer and key alone"),
        ));
    }
    let text = |key: &str| -> SeamResult<&str> {
        let at = format!("[signing] {key}");
        match table.get(key) {
            Some(value) => value
                .as_str()
                .ok_or_else(|| unreadable(file, Some(&at), format!("{at} is not a string"))),
            None => Err(unreadable(
                file,
                Some(&at),
                format!("[signing] names no {key}"),
            )),
        }
    };
    let signer = text("signer")?;
    let key = path_of(file, home, "[signing] key", text("key")?)?;
    Ok(Signing::HostKey {
        signer: SignerId::new(signer),
        key,
    })
}

/// `[signing]` naming a workflow identity: `signer`, the name it signs
/// as, and `workflow`, which reads `github-actions` alone; unreadable
/// naming the file and the table or its key where `workflow` takes
/// another value, names no `signer`, or stands beside a key or a key
/// service's key, since a workflow identity signs with no key
/// (58, 59, core.19).
fn workflow_read(file: &Path, table: &toml::Table) -> SeamResult<Signing> {
    if let Some(other) = table
        .keys()
        .find(|k| !matches!(k.as_str(), "signer" | "workflow"))
    {
        let said = if matches!(other.as_str(), "key" | "kms") {
            format!(
                "[signing] names workflow with {other}, and a workflow identity signs with no \
                 key: the table names signer and workflow alone"
            )
        } else {
            format!("[signing] names {other}, and reads signer and workflow alone")
        };
        return Err(unreadable(file, Some("[signing]"), said));
    }
    let at = "[signing] workflow";
    if table["workflow"].as_str() != Some(GITHUB_ACTIONS) {
        return Err(unreadable(
            file,
            Some(at),
            format!(
                "{at} is {}, and it reads {GITHUB_ACTIONS} alone, a GitHub Actions job's \
                 workflow identity",
                table["workflow"]
            ),
        ));
    }
    let at = "[signing] signer";
    let signer = match table.get("signer") {
        Some(value) => value
            .as_str()
            .ok_or_else(|| unreadable(file, Some(at), format!("{at} is not a string")))?,
        None => {
            return Err(unreadable(
                file,
                Some(at),
                "[signing] names workflow with no signer, the name the workflow identity \
                 signs as"
                    .to_string(),
            ))
        }
    };
    Ok(Signing::Workflow {
        signer: SignerId::new(signer),
    })
}

/// What to bind, in order (the-host-binds-its-seams-in-one-file): the
/// profile `[signing]` names, or the given host key where a publish, a
/// follow or an apply has none, signing as its signer, then every other
/// profile verify-only, the host key, the key service and the workflow
/// identity in that order, so a claim any of them made is told on any
/// host (80, 92), the binding adding the profile of a person's key, which
/// signs nothing, after them; with no signing, every profile verify-only, the host key
/// first.
/// Nothing is read or reached.
pub fn plan(signing: Option<&Signing>) -> Vec<Bound> {
    match signing {
        Some(Signing::HostKey { signer, key }) => vec![
            Bound::HostKey(HostKey::new(signer.clone(), key)),
            Bound::Kms(None),
            Bound::Workflow(None),
        ],
        Some(Signing::Kms(key)) => vec![
            Bound::Kms(Some(key.clone())),
            Bound::HostKey(HostKey::verifying()),
            Bound::Workflow(None),
        ],
        Some(Signing::Workflow { signer }) => vec![
            Bound::Workflow(Some(signer.clone())),
            Bound::HostKey(HostKey::verifying()),
            Bound::Kms(None),
        ],
        Some(Signing::Given { signer, key }) => vec![
            Bound::HostKey(HostKey::given(signer.clone(), key)),
            Bound::Kms(None),
            Bound::Workflow(None),
        ],
        None => vec![
            Bound::HostKey(HostKey::verifying()),
            Bound::Kms(None),
            Bound::Workflow(None),
        ],
    }
}

/// The signers bound for the host, as [`plan`] orders them, the workflow
/// identity's through `instance`; publish signs with the first.
pub fn bind(signing: Option<&Signing>, instance: &Instance) -> Vec<Box<dyn Signer>> {
    plan(signing)
        .into_iter()
        .map(|bound| boxed(bound, instance))
        .collect()
}

/// The profile `bound` names, the workflow identity's through `instance`.
fn boxed(bound: Bound, instance: &Instance) -> Box<dyn Signer> {
    match bound {
        Bound::HostKey(host_key) => Box::new(host_key),
        Bound::Kms(Some(key)) => Box::new(Kms::new(key)),
        Bound::Kms(None) => Box::new(Kms::verifying()),
        Bound::Workflow(Some(signer)) => Box::new(Workflow::new(signer, instance.clone())),
        Bound::Workflow(None) => Box::new(Workflow::verifying(instance.clone())),
    }
}

/// The host's signer of each store's head, `signing`'s profile, which a
/// binding's heads hold apart from the signers a claim is signed by and
/// ask a note's key and a note's sign alone: the host key, the given host
/// key, never made for a note, and a key in KMS or a workflow identity,
/// each refusing a note naming its key's kind
/// (each-store-writes-its-signed-head-into-the-ledger).
pub fn head_signer(signing: &Signing, instance: &Instance) -> Box<dyn Signer> {
    let first = plan(Some(signing))
        .into_iter()
        .next()
        .expect("a plan with a signing names its profile first");
    boxed(first, instance)
}

/// The signers status binds, whatever `[signing]` names
/// (a-read-of-what-timber-holds-reaches-no-signer-and-no-target): every
/// profile verify-only, as [`plan`] orders them for a host that signs
/// nothing, the host key verifying by the key text the policy lists, the
/// key service profile reaching no service, so a claim only a key
/// service could tell is unreadable naming the key
/// (the-key-service-signer-takes-a-p-256-key-by-its-arn), and the workflow
/// identity under `instance`'s root, which reaches no service to verify
/// and asks no ID token (60): timber-verify's halves, which the page binds
/// too, the host key's at the clock's moment now. Nothing is read or
/// reached.
pub fn unreaching(instance: &Instance) -> Vec<Box<dyn Signer>> {
    timber_verify::profiles::signer::unreaching(instance.root(), host_key::now())
}

/// The instance the workflow identity signs through and verifies under:
/// the one `[sigstore]` names, its files read now, or with none
/// Sigstore's public-good instance as the pinned crates carry it, no file
/// read. Unreadable naming the bindings file and the file `[sigstore]`
/// names that cannot be read or does not parse as its form, with the
/// operating system's or the parser's words.
pub fn instance(file: &Path, sigstore: Option<&Sigstore>) -> SeamResult<Instance> {
    let Some(sigstore) = sigstore else {
        return Ok(Instance::public_good());
    };
    Instance::read(&sigstore.root, &sigstore.signing).map_err(|(named, words)| {
        let key = if named == sigstore.root {
            "root"
        } else {
            "signing"
        };
        unreadable(
            file,
            Some(&format!("[sigstore] {key}")),
            format!("{}: {words}", named.display()),
        )
    })
}

/// The host's own signer, which the host trusts for reading, so it
/// consumes what it published itself
/// (the-host-binds-its-seams-in-one-file): the signer `[signing]` names,
/// verified by what its profile verifies it by: a host key by its public
/// half, the one line of the file beside the key ssh-keygen names
/// `<key>.pub`, read now and never the key itself; a key in a key service
/// by its key ARN, which is its name. None where the file names no
/// `[signing]`. What it may claim is the reader's to say, claim by claim.
/// Unreadable naming the public key file, in the operating system's or
/// the parser's words, where it cannot be read or holds no OpenSSH public
/// key line.
pub fn own(signing: Option<&Signing>) -> SeamResult<Option<NamedSigner>> {
    let (signer, key) = match signing {
        Some(Signing::HostKey { signer, key }) => (signer, key),
        Some(Signing::Kms(key)) => {
            return Ok(Some(NamedSigner {
                id: SignerId::new(key.as_str()),
                verified_by: key.as_str().to_string(),
                kinds: Vec::new(),
                checks: Vec::new(),
                root: None,
                installations: None,
                machines: None,
            }))
        }
        // A workflow identity is learned only at a signature, so the host
        // trusts it only as `[trust]` names it (118, C.10).
        Some(Signing::Given { .. } | Signing::Workflow { .. }) | None => return Ok(None),
    };
    let public = public_half(key);
    let cannot = |said: String| {
        SeamError::unreadable(
            &HostKey::source(),
            format!(
                "the public key file {}, which the host's own signer {signer} is trusted by",
                public.display(),
            ),
            Some(said),
        )
    };
    let text = fs::read_to_string(&public).map_err(|e| cannot(e.to_string()))?;
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .ok_or_else(|| cannot(format!("{} holds no key line", public.display())))?;
    PublicKey::from_openssh(line).map_err(|e| cannot(e.to_string()))?;
    Ok(Some(NamedSigner {
        id: signer.clone(),
        verified_by: line.to_string(),
        kinds: Vec::new(),
        checks: Vec::new(),
        root: None,
        installations: None,
        machines: None,
    }))
}
