//! `timber keys [--json]`: every key of every principal of the host's
//! local trust domain, the owner's and each machine's, each with its
//! registration and its revocation, read from the domain's ledger with
//! each entry counted only with its proof, and the warning while fewer
//! than two keys sign as an owner
//! (timber-manages-every-key-of-every-principal,
//! a-key-event-counts-only-with-its-domains-proof,
//! a-trust-domain-keeps-two-keys-that-sign-as-an-owner). Beneath each key
//! it lists each change of it, with its entry, the time its entry writes
//! and the fingerprint of the standing key whose signature made it count,
//! which the same listing shows under its principal
//! (every-member-sees-every-public-key-and-each-change,
//! who-signed-is-read-from-the-key).
//!
//! `timber keys add --me --ssh-key <file> --key <file>` registers the
//! owner's next key, a security key or a plain SSH key, `timber keys add
//! --machine <name> --ssh-key <file> --key <file>` or `--kms <key ARN>` a
//! machine's key, and `timber keys revoke <fingerprint> --key <file>` revokes a key,
//! each by an entry that `--key`'s key signs in `timber-key`, a security
//! key with a touch, a person's new key signing too
//! (no-one-adds-a-key-for-another-person,
//! only-an-owner-adds-or-revokes-a-machines-key,
//! a-person-revokes-their-own-key-and-an-owner-revokes-any-members,
//! a-person-signs-each-act-with-the-key-itself). An add that names neither
//! `--me` nor `--machine`, or both, is refused naming both, so no key is
//! taken as a person's unsaid. `--me` names no person: the ledger gives
//! them from `--key`'s key (who-signed-is-read-from-the-key,
//! a-local-trust-domain-holds-one-person-its-owner). A machine's SSH key is
//! read from its public key file, and a KMS key's public half from KMS
//! with the host's credentials, through the key service signer's client.
//!
//! Each binds the store `ledger_local` of timber's data folder and
//! weir-sign's `SshKeygen`, as `timber init` does, asks the core one
//! question, and renders its answer; it takes no drive, and `add` and the
//! listing read no repository. The policy says whom a channel trusts, and
//! the ledger whether that key still stands, so a revocation, run in a
//! repository, reads the policy at the head of its `main` and names each
//! `[signers]` entry that still lists the key, by its `ssh` line or its KMS
//! ARN; it changes no policy, and says that another repository whose policy
//! lists the key needs the same change.
//!
//! ```console
//! $ timber keys add --machine deploy --kms arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab --key ~/.ssh/id_ed25519_sk
//! registered ecdsa-sha2-nistp256 SHA256:Qm4… for machine deploy sha256:3c7d… at entry 4
//! $ timber keys revoke SHA256:Ef3… --key ~/.ssh/id_ecdsa_sk
//! revoked ssh-ed25519 SHA256:Ef3… of machine delta sha256:5a1f… at entry 5
//! the policy at main's head 9f3c… still lists the key: [signers.delta]. Take it off there, for each host that holds no copy of this ledger
//! each other repository whose policy lists the key needs the same change
//! $ timber keys
//! domain local sha256:9be0c1…
//! owner sha256:9be0c1…
//!   sk-ssh-ed25519@openssh.com          SHA256:Ab1…
//!     registered  entry 1  2026-12-13T09:00:00Z  signed by SHA256:Ab1…
//!   sk-ecdsa-sha2-nistp256@openssh.com  SHA256:Cd2…
//!     registered  entry 2  2026-12-13T09:01:00Z  signed by SHA256:Ab1…
//! machine delta sha256:5a1f…
//!   ssh-ed25519                         SHA256:Ef3…
//!     registered  entry 3  2026-12-13T10:30:00Z  signed by SHA256:Ab1…
//!     revoked     entry 5  2026-12-13T11:00:00Z  signed by SHA256:Cd2…
//! machine deploy sha256:3c7d…
//!   ecdsa-sha2-nistp256                 SHA256:Qm4…  aws kms arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab
//!     registered  entry 4  2026-12-13T10:40:00Z  signed by SHA256:Ab1…
//! ```
//!
//! `timber keys signing [--json]` says which key signs for the person on this
//! computer, to them or to a tool ([`of_host`]).

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use clap::{ArgGroup, Args, Subcommand};
use serde::Serialize;
use timber_core::domain::{
    add_machine_key, add_person_key, keys, revoke, Changed, Domain, HeldKey, KeyChange,
    KeyChangeKind, Kind, Listed, MachineKey, PrincipalKeys,
};
use timber_core::{answer_json, History};
use timber_seams::domain::{KeyEvent, KeyLine, Ledger, Principal};
use timber_seams::{
    utc, Branch, NamedSigner, Revision, SeamError, SeamResult, Signer as _, SignerId, Why,
};
use timber_verify::profiles::signer::host_key::HostKey;
use weir_sign::{Key, Keys, SshKeygen};

use crate::commands::init::domain::ROOT;
use crate::commands::now;
use crate::commands::of_host;
use crate::profiles::domain::LocalLedger;
use crate::profiles::policy;
use crate::profiles::signer::kms::{KeyArn, Kms};
use crate::render;

#[derive(Debug, Args)]
pub struct KeysArgs {
    #[command(subcommand)]
    pub change: Option<KeysChange>,
    /// Print the answer as one JSON document.
    #[arg(long, global = true)]
    pub json: bool,
}

/// A change of a key of the domain, each by an entry that --key signs, or
/// the question which key signs on this computer.
#[derive(Debug, Subcommand)]
pub enum KeysChange {
    /// Register the owner's next key, a security key or a plain SSH key,
    /// signed by --key and by the new key, or a machine's SSH key or key in AWS KMS, signed by --key,
    /// a standing owner key.
    Add(AddArgs),
    /// Revoke the key a fingerprint names, the owner's by any standing key
    /// of the owner, the revoked key among them, and a machine's by a
    /// standing owner key.
    Revoke(RevokeArgs),
    /// Which key signs for you on this computer: its name, its file and
    /// whether it asks for a touch. `timber init --key` names it. With
    /// --json, in the words that the serving process answers the question
    /// `signing_key` with.
    Signing,
}

#[derive(Debug, Args)]
#[command(group(ArgGroup::new("whose").required(true).args(["me", "machine"])))]
#[command(group(ArgGroup::new("machine_key").args(["ssh_key", "kms"])))]
pub struct AddArgs {
    /// The key registered is your own: the next key of the owner whose
    /// standing key --key names.
    #[arg(long, requires = "ssh_key")]
    pub me: bool,
    /// The machine whose key is registered, by its name: a lowercase
    /// letter, then up to 62 lowercase letters, digits and hyphens.
    #[arg(long, value_name = "NAME", requires = "machine_key")]
    pub machine: Option<String>,
    /// The file of the key registered. With --me, your new key, a security
    /// key or a plain SSH key, as `ssh-keygen -Y sign -f` takes it, its
    /// public half `<file>.pub` beside it. With --machine, the machine's
    /// `ssh-ed25519` public key file.
    #[arg(long = "ssh-key", value_name = "FILE")]
    pub ssh_key: Option<PathBuf>,
    /// The machine's key in AWS KMS, by its key ARN: an ECC_NIST_P256 key
    /// for SIGN_VERIFY, whose public half is read with the host's
    /// credentials.
    #[arg(long, value_name = "ARN", requires = "machine", conflicts_with = "me")]
    pub kms: Option<String>,
    /// The file of the owner's standing key that signs the entry, as
    /// `ssh-keygen -Y sign -f` takes it, its public half beside it.
    #[arg(long, value_name = "FILE")]
    pub key: PathBuf,
}

#[derive(Debug, Args)]
pub struct RevokeArgs {
    /// The fingerprint of the key revoked, `SHA256:<base64>`, as `timber
    /// keys` prints it and `ssh-keygen -l` gives it.
    pub fingerprint: String,
    /// The file of the owner's standing key that signs the revocation,
    /// as `ssh-keygen -Y sign -f` takes it, its public half beside it.
    #[arg(long, value_name = "FILE")]
    pub key: PathBuf,
}

/// The signers of a policy that still list a key, by the revision that the
/// policy was read at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StillListed {
    pub revision: Revision,
    pub signers: Vec<SignerId>,
}

/// Which signers of the repository's policy still list a key, none where the
/// command runs in no repository that has a policy.
pub type Lists<'a> = &'a dyn Fn(&HeldKey) -> Option<SeamResult<StillListed>>;

/// The signers of the policy at the head of `main` of the repository at
/// `at` that list `key`.
fn still_listed(at: &Path, key: &HeldKey) -> Option<SeamResult<StillListed>> {
    if !at.join(".git").exists() {
        return None;
    }
    let read = || {
        let revision = History::open(at)?.head(&Branch::new("main"))?;
        let signers = policy::bind(at).signers(&revision)?;
        let listing = signers.iter().filter(|signer| lists(signer, key));
        Ok(StillListed {
            signers: listing.map(|signer| signer.id.clone()).collect(),
            revision,
        })
    };
    match read() {
        Err(SeamError::Absent(_)) => None,
        read => Some(read),
    }
}

/// Whether `signer` lists `key`: by its `ssh` line, or by the ARN of a key
/// in KMS.
fn lists(signer: &NamedSigner, key: &HeldKey) -> bool {
    let of_line = HostKey::at(0).fingerprint_of(&signer.verified_by);
    of_line.as_ref() == Some(&key.fingerprint) || key.kms.as_ref() == Some(&signer.verified_by)
}

/// The public half of a KMS key, as one OpenSSH line, read from KMS.
pub type ReadKms<'a> = &'a dyn Fn(&KeyArn) -> SeamResult<String>;

/// `timber keys` asked over the store `ledger_local` of timber's data
/// folder, which this process's `XDG_DATA_HOME`, or `HOME`, places, each
/// key signing through `ssh-keygen`, a KMS key read with the host's
/// credentials, and a revoked key looked for in the policy of the
/// repository at `at`.
pub fn run(args: &KeysArgs, at: &Path, out: &mut dyn Write) -> i32 {
    if matches!(args.change, Some(KeysChange::Signing)) {
        return of_host::signing_key_command(args.json, out);
    }
    match LocalLedger::of_host() {
        Ok(ledger) => {
            let host = |arn: &KeyArn| Kms::verifying().public_key(arn);
            let lists = |key: &HeldKey| still_listed(at, key);
            answer(args, &ledger, &SshKeygen::default(), &host, &lists, out)
        }
        Err(not) => match &args.change {
            None => {
                let answer: SeamResult<Listed> = Err(not);
                let _ = render_listed(args.json, &answer, out);
                render::exit(&answer)
            }
            Some(_) => {
                let answer: SeamResult<Changed> = Err(not);
                let _ = render_changed(args.json, &answer, None, out);
                render::exit(&answer)
            }
        },
    }
}

/// `timber keys` asked of the core over `ledger`, each key signing
/// through `keys`, a KMS key's public half read by `kms`, a revoked key
/// looked for in the repository's policy by `lists`, its answer rendered to
/// `out`; answers the exit code.
pub fn answer(
    args: &KeysArgs,
    ledger: &dyn Ledger,
    keys_of: &dyn Keys,
    kms: ReadKms,
    lists: Lists,
    out: &mut dyn Write,
) -> i32 {
    let at = utc(now());
    let changed = match &args.change {
        None => {
            let answer = keys(ledger);
            let _ = render_listed(args.json, &answer, out);
            return render::exit(&answer);
        }
        Some(KeysChange::Add(add)) => match (&add.machine, &add.ssh_key) {
            (None, Some(new)) => {
                add_person_key(ledger, keys_of, &Key::at(&add.key), &Key::at(new), &at)
            }
            (Some(machine), _) => {
                let mut given = || machine_key(add, kms);
                add_machine_key(
                    ledger,
                    keys_of,
                    &Key::at(&add.key),
                    machine,
                    &mut given,
                    &at,
                )
            }
            (None, None) => unreachable!("clap asks --me, with --ssh-key, or --machine"),
        },
        Some(KeysChange::Signing) => unreachable!("run answers it from the host's own files"),
        Some(KeysChange::Revoke(asked)) => revoke(
            ledger,
            keys_of,
            &Key::at(&asked.key),
            &asked.fingerprint,
            &at,
        ),
    };
    let revokes = matches!(args.change, Some(KeysChange::Revoke(_)));
    let listed = changed.as_ref().ok().filter(|_| revokes);
    let listed = listed.map(|changed| lists(&changed.key));
    let _ = render_changed(args.json, &changed, listed.as_ref(), out);
    render::exit(&changed)
}

/// A refusal of the keys command, in `said`'s words.
fn refused(said: String) -> SeamError {
    SeamError::refused(&LocalLedger::source(), Why::Said, Some(said))
}

/// The machine's key that `add` names: its SSH key read from the public
/// key file `--ssh-key` names, or its KMS key's public half read by `kms`
/// with the key ARN `--kms` names; refused naming the file or the ARN
/// where it is none.
fn machine_key(add: &AddArgs, kms: ReadKms) -> SeamResult<MachineKey> {
    match (&add.ssh_key, &add.kms) {
        (Some(file), _) => {
            let public = weir_sign::read_public_key(file)
                .map_err(|error| refused(format!("--ssh-key {}: {error}", file.display())))?;
            Ok(MachineKey {
                key: KeyLine::new(weir_sign::key_line(&public)),
                kms: None,
            })
        }
        (None, Some(arn)) => {
            let key =
                KeyArn::parse(arn).map_err(|not| refused(format!("--kms: {}", not.words())))?;
            Ok(MachineKey {
                key: KeyLine::new(kms(&key)?),
                kms: Some(arn.clone()),
            })
        }
        (None, None) => unreachable!("clap asks one of --ssh-key and --kms"),
    }
}

/// `principal`, whose id is `id`, as a person reads it: the owner by
/// their id, a machine by its name and its id.
fn principal_text(principal: &Principal, id: &timber_seams::Digest) -> String {
    match principal {
        Principal::Machine(name) => format!("machine {name} {id}"),
        Principal::Owner(_) => format!("owner {id}"),
    }
}

/// A change's answer as a person reads it: what the entry it wrote did,
/// to which key of which principal, at which entry, or the revocation
/// that stands for a key revoked already; and the warning.
fn changed_text(out: &mut dyn Write, changed: &Changed) -> io::Result<()> {
    let kind = timber_core::domain::key_type(&changed.key.key);
    let fingerprint = &changed.key.fingerprint;
    let whose = principal_text(&changed.principal, &changed.id);
    match &changed.written {
        Some(entry) => {
            let done = match entry.event {
                KeyEvent::Revoked { .. } | KeyEvent::MachineRevoked { .. } => "revoked",
                _ => "registered",
            };
            let of = if done == "revoked" { "of" } else { "for" };
            writeln!(
                out,
                "{done} {kind} {fingerprint} {of} {whose} at entry {}",
                entry.number
            )?;
        }
        None => writeln!(
            out,
            "{kind} {fingerprint} of {whose} was revoked at entry {} already; nothing is written",
            changed.key.revoked.unwrap_or_default()
        )?,
    }
    warning_text(out, changed.warning.as_deref())
}

/// What a revocation says of the policies that list the key: `listed`, the
/// signers of the repository's own that still do, or why it could not be
/// read, none where the command runs in no repository that has one; and that
/// each other repository which lists it needs the same change.
fn listed_words(listed: Option<&SeamResult<StillListed>>) -> Vec<String> {
    let mut words = Vec::new();
    match listed {
        Some(Ok(listed)) if listed.signers.is_empty() => words.push(format!(
            "no signer of the policy at main's head {} lists the key",
            listed.revision
        )),
        Some(Ok(listed)) => {
            let signers = listed.signers.iter().map(|id| format!("[signers.{id}]"));
            words.push(format!(
                "the policy at main's head {} still lists the key: {}. Take it off there, for \
                 each host that holds no copy of this ledger",
                listed.revision,
                signers.collect::<Vec<_>>().join(", ")
            ));
        }
        Some(Err(not)) => words.push(format!(
            "whether this repository's policy still lists the key can't be read: {not}"
        )),
        None => {}
    }
    words.push(match listed {
        Some(_) => "each other repository whose policy lists the key needs the same change".into(),
        None => "each repository whose policy lists the key needs it taken off there".into(),
    });
    words
}

/// `answer`, and for a revocation, `listed` being given, what the policies
/// say of the key ([`listed_words`]): the JSON document's members `policy`,
/// the policy's own answer where it was read, and `warnings`.
fn render_changed(
    json: bool,
    answer: &SeamResult<Changed>,
    listed: Option<&Option<SeamResult<StillListed>>>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let words = listed.map(|listed| listed_words(listed.as_ref()));
    match (answer, json) {
        (_, true) => {
            let mut value = answer_json(answer);
            if let Some(Some(listed)) = listed {
                value["policy"] = answer_json(listed);
            }
            render::with_warnings(&mut value, &words.unwrap_or_default());
            render::document(out, &value)
        }
        (Ok(changed), false) => {
            changed_text(out, changed)?;
            for line in words.unwrap_or_default() {
                writeln!(out, "{line}")?;
            }
            Ok(())
        }
        (Err(not), false) => render::not(out, "", not),
    }
}

fn render_listed(json: bool, answer: &SeamResult<Listed>, out: &mut dyn Write) -> io::Result<()> {
    match (answer, json) {
        (_, true) => render::json(out, answer),
        (Ok(listed), false) => {
            domain_text(out, &listed.domain)?;
            warning_text(out, listed.warning.as_deref())
        }
        (Err(not), false) => render::not(out, "", not),
    }
}

/// The width of a key's type in a listing: the longest type a key of a
/// domain takes, a security key's of P-256.
const TYPE_WIDTH: usize = "sk-ecdsa-sha2-nistp256@openssh.com".len();

/// The width of a change's name in a listing: `registered`'s.
const CHANGE_WIDTH: usize = "registered".len();

/// `key` on one line under its principal: its type, its fingerprint and a
/// KMS key's ARN.
fn key_line(key: &HeldKey) -> String {
    let kind = timber_core::domain::key_type(&key.key);
    let kms = key
        .kms
        .as_ref()
        .map_or_else(String::new, |arn| format!("  aws kms {arn}"));
    format!("  {kind:<TYPE_WIDTH$}  {}{kms}", key.fingerprint)
}

/// `change` on one line beneath its key: which, its entry's number padded
/// to `width`, the time its entry writes, and the fingerprint of the key
/// that signed it.
fn change_line(change: &KeyChange, width: usize) -> String {
    let which = match change.change {
        KeyChangeKind::Registered => "registered",
        KeyChangeKind::Revoked => "revoked",
    };
    format!(
        "    {which:<CHANGE_WIDTH$}  entry {:>width$}  {}  signed by {}",
        change.entry, change.at, change.signed_by
    )
}

/// `principal`'s line: the owner by their id, a machine by its name and
/// its id.
fn principal_line(principal: &PrincipalKeys) -> String {
    match (&principal.kind, &principal.name) {
        (Kind::Machine, Some(name)) => format!("machine {name} {}", principal.id),
        _ => format!("owner {}", principal.id),
    }
}

/// The domain as a person reads it: its digest, each principal, the owner
/// first, with every key it holds or held, each change of a key beneath
/// it, its entry's number padded to the width of the ledger's head's.
pub(crate) fn domain_text(out: &mut dyn Write, domain: &Domain) -> io::Result<()> {
    writeln!(out, "domain {ROOT} {}", domain.digest)?;
    let width = domain.head.number.to_string().len();
    for principal in &domain.principals {
        writeln!(out, "{}", principal_line(principal))?;
        for key in &principal.keys {
            writeln!(out, "{}", key_line(key))?;
            for change in &key.changes {
                writeln!(out, "{}", change_line(change, width))?;
            }
        }
    }
    Ok(())
}

/// The warning, its first line after `warning: ` and each other line
/// indented beneath it, as `timber init` prints its own.
pub(crate) fn warning_text(out: &mut dyn Write, warning: Option<&str>) -> io::Result<()> {
    let Some(warning) = warning else {
        return Ok(());
    };
    let mut lines = warning.lines();
    if let Some(first) = lines.next() {
        writeln!(out, "warning: {first}")?;
    }
    for line in lines {
        writeln!(out, "  {line}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::Value;
    use timber_core::answer_json;
    use timber_core::domain::{
        ask_machine_key, ask_person_key, ask_revoke, read, Ask, Revocation, ONE_KEY_SIGNS,
    };
    use timber_fakes::{FakeDomainLedger, SoftKey, SoftKeys, SoftType};
    use timber_seams::domain::{Entry, Sshsig};

    use super::*;
    use crate::profiles::drive_store::drive::open::folders;
    use crate::{Cli, Command};
    use clap::Parser;

    const AT: &str = "2026-12-13T09:00:00Z";

    /// The times entries 2 to 5 write, each its own.
    const AT_2: &str = "2026-12-13T09:01:00Z";
    const AT_3: &str = "2026-12-13T10:30:00Z";
    const AT_4: &str = "2026-12-13T10:40:00Z";
    const AT_5: &str = "2026-12-13T11:00:00Z";

    /// The ARN of a key in KMS, of the published form.
    const ARN: &str = "arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

    /// A machine's key in AWS KMS, the published example's P-256 key.
    const KMS_KEY: &str = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q=";

    fn owner() -> SoftKey {
        SoftKey::new(SoftType::Plain, 1)
    }

    fn spare() -> SoftKey {
        SoftKey::new(SoftType::Plain, 2)
    }

    fn delta() -> SoftKey {
        SoftKey::new(SoftType::Plain, 5)
    }

    fn fingerprint(key: &SoftKey) -> String {
        weir_sign::fingerprint(&key.public_key())
    }

    fn signed(key: &SoftKey, message: &[u8]) -> Sshsig {
        Sshsig::new(key.sign(timber_core::domain::NAMESPACE, message).unwrap())
    }

    /// The domain `ledger` holds now.
    fn domain_of(ledger: &FakeDomainLedger) -> Domain {
        read(&ledger.held()).unwrap().expect("a domain")
    }

    /// `ask` signed by `by` and, for a person's key, by `new`, and held
    /// at the ledger's head.
    fn held(ledger: &FakeDomainLedger, ask: &Ask, by: &SoftKey, new: Option<&SoftKey>) -> Entry {
        let possession = new.map(|new| signed(new, ask.possession.as_ref().unwrap()));
        ledger.holds(ask.signed(signed(by, &ask.message), possession))
    }

    /// A ledger whose first entry registers the owner's key.
    fn made() -> FakeDomainLedger {
        let ledger = FakeDomainLedger::new();
        let key = owner();
        ledger.holds(KeyEvent::First {
            key: key.line(),
            signature: signed(&key, &timber_core::domain::domain_made(&key.line(), AT)),
            at: AT.into(),
        });
        ledger
    }

    /// The owner's second key `spare` added to `ledger`, its entry
    /// written at `at` and signed by `by` and by `spare`.
    fn with_spare(ledger: &FakeDomainLedger, at: &str, by: &SoftKey) -> Entry {
        let ask = ask_person_key(&domain_of(ledger), &by.line(), &spare().line(), at).unwrap();
        held(ledger, &ask, by, Some(&spare()))
    }

    /// The machine `machine`'s key `key`, with `kms`, added to `ledger`,
    /// its entry written at `at` and signed by `by`.
    fn with_machine(
        ledger: &FakeDomainLedger,
        machine: &str,
        key: &KeyLine,
        kms: Option<&str>,
        at: &str,
        by: &SoftKey,
    ) -> Entry {
        let ask = ask_machine_key(&domain_of(ledger), &by.line(), machine, key, kms, at).unwrap();
        held(ledger, &ask, by, None)
    }

    /// The key whose fingerprint is `fingerprint` revoked in `ledger`, its
    /// entry written at `at` and signed by `by`.
    fn revoked(ledger: &FakeDomainLedger, fingerprint: &str, at: &str, by: &SoftKey) -> Entry {
        let Revocation::Ask(ask) =
            ask_revoke(&domain_of(ledger), &by.line(), fingerprint, at).unwrap()
        else {
            panic!("the key was revoked already");
        };
        held(ledger, &ask, by, None)
    }

    fn ran(ledger: &FakeDomainLedger, json: bool) -> (i32, String) {
        ran_with(ledger, &soft_keys(), &no_kms, &["timber", "keys"], json)
    }

    /// The software keys by their files, each a plain one, whose signature
    /// marks no touch: `owner`, `spare` and `third`, a person's, and
    /// `delta`, the machine's.
    fn soft_keys() -> SoftKeys {
        let keys = SoftKeys::new();
        keys.add("owner", owner());
        keys.add("spare", spare());
        keys.add("third", SoftKey::new(SoftType::Plain, 3));
        keys.add("delta", delta());
        keys
    }

    /// A KMS that no test reaches.
    fn no_kms(arn: &KeyArn) -> SeamResult<String> {
        panic!("KMS was reached for {arn}")
    }

    /// The command line `line`, with `--json` where `json`, asked over
    /// `ledger`, `keys` and `kms`: its exit code and what it printed.
    fn ran_with(
        ledger: &FakeDomainLedger,
        keys: &SoftKeys,
        kms: ReadKms,
        line: &[&str],
        json: bool,
    ) -> (i32, String) {
        let mut words = line.to_vec();
        if json {
            words.push("--json");
        }
        let cli = Cli::try_parse_from(words).unwrap();
        let Command::Keys(args) = &cli.command else {
            panic!("{line:?} parsed as {:?}", cli.command);
        };
        let mut out = Vec::new();
        let code = answer(args, ledger, keys, kms, &|_| None, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// `[signers.<id>]` that lists the key `verified_by` for promotions.
    fn signer(id: &str, verified_by: &str) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: verified_by.into(),
            kinds: vec![timber_seams::ClaimKind::Promotion],
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }

    /// `key`'s line in a listing, as `timber keys` prints it.
    fn listed(kind: &str, fingerprint: &str) -> String {
        format!("  {kind:<34}  {fingerprint}\n")
    }

    /// A change's line beneath its key, as `timber keys` prints it over a
    /// ledger whose head's number is one digit: `which`, at `entry`,
    /// written at `at`, signed by `by`.
    fn change(which: &str, entry: u64, at: &str, by: &SoftKey) -> String {
        format!(
            "    {which:<10}  entry {entry}  {at}  signed by {}\n",
            fingerprint(by)
        )
    }

    /// A change as `timber keys --json` names it.
    fn change_json(which: &str, entry: u64, at: &str, by: &SoftKey) -> Value {
        serde_json::json!({
            "change": which,
            "entry": entry,
            "at": at,
            "signed_by": fingerprint(by),
        })
    }

    /// The key whose fingerprint is `of` in the JSON `printed`.
    fn key_json(printed: &str, of: &str) -> Value {
        let document: Value = serde_json::from_str(printed).unwrap();
        document["value"]["domain"]["principals"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|principal| principal["keys"].as_array().unwrap())
            .find(|key| key["fingerprint"] == of)
            .cloned()
            .unwrap_or_else(|| panic!("no key {of} in {printed}"))
    }

    /// The owner's keys `owner` at entry 1 and `spare` at entry 2, the
    /// machine `delta`'s key at entry 3 and `deploy`'s KMS key at entry
    /// 4, each written at its own time and signed by `owner`.
    fn four_keys() -> (FakeDomainLedger, Entry, Entry) {
        let ledger = made();
        with_spare(&ledger, AT_2, &owner());
        let three = with_machine(&ledger, "delta", &delta().line(), None, AT_3, &owner());
        let four = with_machine(
            &ledger,
            "deploy",
            &KeyLine::new(KMS_KEY),
            Some(ARN),
            AT_4,
            &owner(),
        );
        (ledger, three, four)
    }

    // Requirement: timber keys lists every key of every principal

    #[test]
    fn timber_keys_lists_the_owner_and_each_machine_with_every_key() {
        let (ledger, three, four) = four_keys();
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        let digest = ledger.held()[0].leaf.to_string();
        let kms = timber_core::domain::fingerprint(&KeyLine::new(KMS_KEY));
        assert_eq!(
            printed,
            [
                format!("domain local {digest}\n"),
                format!("owner {digest}\n"),
                listed("ssh-ed25519", &fingerprint(&owner())),
                change("registered", 1, AT, &owner()),
                listed("ssh-ed25519", &fingerprint(&spare())),
                change("registered", 2, AT_2, &owner()),
                format!("machine delta {}\n", three.leaf),
                listed("ssh-ed25519", &fingerprint(&delta())),
                change("registered", 3, AT_3, &owner()),
                format!("machine deploy {}\n", four.leaf),
                format!("  {:<34}  {kms}  aws kms {ARN}\n", "ecdsa-sha2-nistp256"),
                change("registered", 4, AT_4, &owner()),
            ]
            .concat()
        );
        assert!(
            printed.lines().all(|line| !line.ends_with(' ')),
            "{printed}"
        );
    }

    // Requirement: timber keys lists each change of a key with its time
    // and its signer

    /// The machine `delta`'s key registered at entry 3 by `owner` and
    /// revoked at entry 5 by `spare` (principal-keys: A key registered
    /// and revoked).
    #[test]
    fn a_revoked_key_is_listed_with_the_entry_that_revoked_it() {
        let (ledger, _, _) = four_keys();
        let five = revoked(&ledger, &fingerprint(&delta()), AT_5, &spare());
        assert_eq!(five.number, 5);
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.contains(
                &[
                    listed("ssh-ed25519", &fingerprint(&delta())),
                    change("registered", 3, AT_3, &owner()),
                    change("revoked", 5, AT_5, &spare()),
                ]
                .concat()
            ),
            "{printed}"
        );
    }

    /// The owner's key `spare`, registered at entry 2 and revoked by no
    /// entry, has one line beneath it (principal-keys: A standing key).
    #[test]
    fn a_standing_key_is_listed_with_its_registration_alone() {
        let (ledger, _, _) = four_keys();
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.contains(
                &[
                    listed("ssh-ed25519", &fingerprint(&spare())),
                    change("registered", 2, AT_2, &owner()),
                    "machine delta ".to_string(),
                ]
                .concat()
            ),
            "{printed}"
        );
        assert!(!printed.contains("revoked"), "{printed}");
    }

    #[test]
    fn an_entry_is_padded_to_the_width_of_the_ledgers_head() {
        let ledger = made();
        with_spare(&ledger, AT_2, &owner());
        for n in 3..=10_u8 {
            let name = format!("m{n}");
            let key = SoftKey::new(SoftType::Plain, n + 10);
            with_machine(&ledger, &name, &key.line(), None, AT_3, &owner());
        }
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.contains(&format!(
                "    registered  entry  1  {AT}  signed by {}\n",
                fingerprint(&owner())
            )),
            "{printed}"
        );
        assert!(
            printed.contains(&format!(
                "    registered  entry 10  {AT_3}  signed by {}\n",
                fingerprint(&owner())
            )),
            "{printed}"
        );
    }

    // Requirement: timber keys --json names each change of a key

    /// `delta`'s key names `registered` 3 and `revoked` 5, and its two
    /// changes (principal-keys: The changes of a revoked key).
    #[test]
    fn the_json_names_the_changes_of_a_revoked_key() {
        let (ledger, _, _) = four_keys();
        revoked(&ledger, &fingerprint(&delta()), AT_5, &spare());
        let (code, printed) = ran(&ledger, true);
        assert_eq!(code, 0, "{printed}");
        let key = key_json(&printed, &fingerprint(&delta()));
        assert_eq!(key["registered"], 3);
        assert_eq!(key["revoked"], 5);
        assert_eq!(
            key["changes"],
            serde_json::json!([
                change_json("registered", 3, AT_3, &owner()),
                change_json("revoked", 5, AT_5, &spare()),
            ])
        );
    }

    /// The owner's key of a domain that `timber init` made names its
    /// registration at entry 1 and no revocation (principal-keys: The
    /// changes of a standing key).
    #[test]
    fn the_json_names_the_one_change_of_a_standing_key() {
        let ledger = made();
        let (code, printed) = ran(&ledger, true);
        assert_eq!(code, 0, "{printed}");
        let key = key_json(&printed, &fingerprint(&owner()));
        assert_eq!(key["registered"], 1);
        assert_eq!(key["revoked"], Value::Null);
        assert_eq!(
            key["changes"],
            serde_json::json!([change_json("registered", 1, AT, &owner())])
        );
    }

    // Requirement: A change's signer is the standing key its signature
    // counted by

    /// The registration of `timber init`'s key names its own fingerprint
    /// (principal-keys: The domain's first entry).
    #[test]
    fn the_first_entrys_key_names_itself_as_its_signer() {
        let ledger = made();
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.contains(&change("registered", 1, AT, &owner())),
            "{printed}"
        );
        let (_, printed) = ran(&ledger, true);
        assert_eq!(
            key_json(&printed, &fingerprint(&owner()))["changes"][0]["signed_by"],
            fingerprint(&owner()).as_str()
        );
    }

    /// `timber keys add --me --ssh-key spare --key owner` names `owner` as
    /// the signer of `spare`'s registration, and not `spare`, whose own
    /// signature shows only that the owner holds it (principal-keys: A
    /// person's later key).
    #[test]
    fn a_persons_later_key_names_the_owner_key_that_signed_it() {
        let (ledger, keys) = (made(), soft_keys());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--me",
                "--ssh-key",
                "spare",
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        let (_, printed) = ran(&ledger, false);
        let spares = listed("ssh-ed25519", &fingerprint(&spare()));
        let line = printed
            .split_once(&spares)
            .and_then(|(_, beneath)| beneath.lines().next())
            .unwrap_or_else(|| panic!("no change beneath spare in {printed}"));
        assert!(line.starts_with("    registered  entry 2  "), "{line}");
        assert!(
            line.ends_with(&format!("  signed by {}", fingerprint(&owner()))),
            "{line}"
        );
        let (_, printed) = ran(&ledger, true);
        let changes = &key_json(&printed, &fingerprint(&spare()))["changes"];
        assert_eq!(changes.as_array().map(Vec::len), Some(1), "{changes}");
        assert_eq!(changes[0]["signed_by"], fingerprint(&owner()).as_str());
        assert_ne!(changes[0]["signed_by"], fingerprint(&spare()).as_str());
    }

    /// `timber keys revoke <spare> --key spare` names `spare` as the
    /// signer of its own revocation (principal-keys: A key that signs its
    /// own revocation).
    #[test]
    fn a_key_that_signs_its_own_revocation_names_itself() {
        let (ledger, keys) = (made(), soft_keys());
        with_spare(&ledger, AT_2, &owner());
        let lost = fingerprint(&spare());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &["timber", "keys", "revoke", &lost, "--key", "spare"],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        let (_, printed) = ran(&ledger, false);
        assert!(
            printed.contains(&format!(
                "{}    revoked     entry 3  ",
                change("registered", 2, AT_2, &owner())
            )),
            "{printed}"
        );
        assert!(
            printed.contains(&format!("  signed by {lost}\n")),
            "{printed}"
        );
        let (_, printed) = ran(&ledger, true);
        let changes = &key_json(&printed, &lost)["changes"];
        assert_eq!(changes[1]["change"], "revoked");
        assert_eq!(changes[1]["entry"], 3);
        assert_eq!(changes[1]["signed_by"], lost.as_str());
    }

    /// `timber keys add --machine delta --ssh-key delta.pub --key spare`
    /// names `spare`, the owner's second key, as the signer of `delta`'s
    /// registration (principal-keys: A machine's key registered by the
    /// owner's second key).
    #[test]
    fn a_machines_key_registered_by_the_owners_second_key_names_it() {
        let (ledger, keys) = (made(), soft_keys());
        with_spare(&ledger, AT_2, &owner());
        let files = tempfile::tempdir().unwrap();
        let file = public_file(&files, "delta.pub", &delta());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--machine",
                "delta",
                "--ssh-key",
                &file,
                "--key",
                "spare",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        let (_, printed) = ran(&ledger, false);
        let beneath = printed
            .split_once(&listed("ssh-ed25519", &fingerprint(&delta())))
            .map(|(_, beneath)| beneath)
            .unwrap_or_else(|| panic!("no delta key in {printed}"));
        assert!(
            beneath.starts_with("    registered  entry 3  "),
            "{printed}"
        );
        assert!(
            beneath
                .lines()
                .next()
                .is_some_and(|line| line.ends_with(&format!("signed by {}", fingerprint(&spare())))),
            "{printed}"
        );
        let (_, printed) = ran(&ledger, true);
        let changes = &key_json(&printed, &fingerprint(&delta()))["changes"];
        assert_eq!(changes[0]["signed_by"], fingerprint(&spare()).as_str());
    }

    /// The head of `timber_local` at size 3, its entry's root `root`, its
    /// checkpoint's `signed_root`, signed by `by`.
    fn store_head(root: [u8; 32], signed_root: [u8; 32], by: &SoftKey) -> KeyEvent {
        use base64::Engine as _;
        let host = timber_core::heads::host_id(&delta().line()).unwrap();
        let origin = timber_core::domain::origin("timber", "local", &host);
        let text = timber_verify::export::checkpoint_text(
            &origin,
            3,
            timber_verify::export::TreeHash(signed_root),
        );
        KeyEvent::Head(timber_seams::domain::StoreHead {
            store: "timber".into(),
            drive: "local".into(),
            host,
            size: 3,
            root: timber_seams::domain::Root::new(
                base64::engine::general_purpose::STANDARD.encode(root),
            ),
            checkpoint: by.sign_note(&text).unwrap(),
            at: AT.into(),
        })
    }

    // Requirement: timber keys passes over each store's head

    /// A ledger of the owner's keys, the machine `delta`'s key and three
    /// heads, one that counts and two that count for nothing, lists the
    /// owner and `delta` as it would with no head, and no line and no
    /// member of its JSON names a head (principal-keys: timber keys passes
    /// over each store's head).
    #[test]
    fn timber_keys_lists_no_head_counted_or_not() {
        let ledger = made();
        with_spare(&ledger, AT, &owner());
        with_machine(&ledger, "delta", &delta().line(), None, AT, &owner());
        let (_, text) = ran(&ledger, false);
        let (_, json) = ran(&ledger, true);
        ledger.holds(store_head([3; 32], [3; 32], &delta()));
        ledger.holds(store_head([3; 32], [4; 32], &delta()));
        ledger.holds(store_head(
            [3; 32],
            [3; 32],
            &SoftKey::new(SoftType::Plain, 6),
        ));
        let domain = domain_of(&ledger);
        assert_eq!(domain.heads.len(), 1, "{:?}", domain.uncounted_heads);
        assert_eq!(domain.uncounted_heads.len(), 2);
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        assert_eq!(printed, text, "a head changed timber keys' listing");
        assert!(!printed.contains("entry 4"), "{printed}");
        let (code, printed) = ran(&ledger, true);
        assert_eq!(code, 0, "{printed}");
        let value: Value = serde_json::from_str(&printed).unwrap();
        let before: Value = serde_json::from_str(&json).unwrap();
        let (domain, before) = (&value["value"]["domain"], &before["value"]["domain"]);
        assert_eq!(
            domain["principals"].as_array().map(Vec::len),
            Some(2),
            "{printed}"
        );
        assert_eq!(domain["principals"], before["principals"]);
        assert_eq!(domain.get("heads"), None, "{printed}");
        assert_eq!(domain.get("uncounted_heads"), None, "{printed}");
    }

    #[test]
    fn a_key_entry_that_fails_a_check_refuses_the_listing_naming_it() {
        let ledger = made();
        let ask = ask_machine_key(
            &domain_of(&ledger),
            &owner().line(),
            "delta",
            &delta().line(),
            None,
            AT,
        )
        .unwrap();
        held(&ledger, &ask, &delta(), None);
        for json in [false, true] {
            let (code, printed) = ran(&ledger, json);
            assert_eq!(code, render::UNREADABLE, "{printed}");
            for words in [
                "entry 2: its signature is by no standing owner key",
                "a backup of timber's data folder brings the ledger back",
            ] {
                assert!(printed.contains(words), "{printed}");
            }
        }
    }

    // Requirement: timber keys answers every key as JSON on request

    #[test]
    fn timber_keys_answers_one_document_naming_every_principal_and_key() {
        let ledger = made();
        let two = with_machine(&ledger, "delta", &delta().line(), None, AT_2, &owner());
        let (code, printed) = ran(&ledger, true);
        assert_eq!(code, 0, "{printed}");
        let document: Value = serde_json::from_str(&printed).unwrap();
        let value = &document["value"];
        let digest = ledger.held()[0].leaf.to_string();
        assert_eq!(value["domain"]["digest"], digest.as_str());
        let principals = value["domain"]["principals"].as_array().unwrap();
        assert_eq!(principals.len(), 2, "{printed}");
        assert_eq!(principals[0]["kind"], "owner");
        assert_eq!(principals[0]["id"], digest.as_str());
        assert_eq!(principals[0]["last_key_event"], digest.as_str());
        assert_eq!(principals[0]["keys"][0]["key"], owner().line().as_str());
        assert_eq!(
            principals[0]["keys"][0]["fingerprint"],
            fingerprint(&owner()).as_str()
        );
        assert_eq!(principals[0]["keys"][0]["registered"], 1);
        assert_eq!(principals[0]["keys"][0]["revoked"], Value::Null);
        assert_eq!(
            principals[0]["keys"][0]["changes"],
            serde_json::json!([change_json("registered", 1, AT, &owner())])
        );
        assert_eq!(principals[1]["kind"], "machine");
        assert_eq!(principals[1]["name"], "delta");
        assert_eq!(principals[1]["id"], two.leaf.as_str());
        assert_eq!(principals[1]["keys"][0]["key"], delta().line().as_str());
        assert_eq!(principals[1]["keys"][0]["registered"], 2);
        assert_eq!(principals[1]["keys"][0]["revoked"], Value::Null);
        assert_eq!(
            principals[1]["keys"][0]["changes"],
            serde_json::json!([change_json("registered", 2, AT_2, &owner())])
        );
        assert_eq!(value["warning"], ONE_KEY_SIGNS);
    }

    #[test]
    fn the_printed_json_is_the_cores_answer_value_for_value() {
        let ledger = made();
        with_machine(&ledger, "delta", &delta().line(), None, AT, &owner());
        let (_, printed) = ran(&ledger, true);
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed, answer_json(&keys(&ledger)));
    }

    // Requirement: timber keys with no domain is absent

    #[test]
    fn timber_keys_with_no_domain_is_absent_naming_timber_init() {
        let ledger = FakeDomainLedger::new();
        for json in [false, true] {
            let (code, printed) = ran(&ledger, json);
            assert_eq!(code, render::ABSENT, "{printed}");
            assert!(printed.contains("timber init"), "{printed}");
        }
        assert_eq!(ledger.held(), [], "listing the keys wrote the ledger");
    }

    // Requirement: timber keys warns while fewer than two keys sign as an owner

    #[test]
    fn timber_keys_warns_while_one_key_signs_as_an_owner_and_not_once_two_do() {
        let ledger = made();
        let (code, one) = ran(&ledger, false);
        assert_eq!(code, 0, "{one}");
        assert!(
            one.ends_with(
                "warning: one key signs as an owner; a lost key leaves no owner who can sign\n  \
                 add a second key: timber keys add --me --ssh-key <file> --key <file>\n"
            ),
            "{one}"
        );
        with_spare(&ledger, AT, &owner());
        let (code, two) = ran(&ledger, false);
        assert_eq!(code, 0, "{two}");
        assert!(!two.contains("warning"), "{two}");
    }

    #[test]
    fn keys_takes_json_and_binds_nothing_of_a_repository() {
        let cli = Cli::try_parse_from(["timber", "keys", "--json"]).unwrap();
        let Command::Keys(parsed) = &cli.command else {
            panic!("timber keys parsed as {:?}", cli.command);
        };
        assert!(parsed.json);
        assert!(cli.command.drive().is_none());
        assert!(
            cli.command.binding(std::path::Path::new(".")).is_err(),
            "keys bound a repository"
        );
    }

    // timber keys add and timber keys revoke, each key signing through the
    // software keys by their files.

    /// A ledger of the owner's key, `owner`, with `machines`' SSH keys
    /// registered after it in order.
    fn made_with(machines: &[(&str, &SoftKey)]) -> FakeDomainLedger {
        let ledger = made();
        for (machine, key) in machines {
            with_machine(&ledger, machine, &key.line(), None, AT, &owner());
        }
        ledger
    }

    /// A folder holding `name`'s public key file, `key`'s line, and its
    /// path.
    fn public_file(files: &tempfile::TempDir, name: &str, key: &SoftKey) -> String {
        let path = files.path().join(name);
        std::fs::write(&path, format!("{} {name}@host\n", key.line())).unwrap();
        path.to_str().unwrap().to_string()
    }

    /// Exit code 1, the ledger as it was, and no key asked to sign.
    fn refused_writing_nothing(
        ledger: &FakeDomainLedger,
        keys: &SoftKeys,
        before: &[Entry],
        (code, printed): (i32, String),
        words: &str,
    ) {
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains(words), "{printed}");
        assert_eq!(ledger.held(), before, "the ledger moved");
        assert_eq!(keys.asked(), [], "a key was asked to sign");
    }

    // Requirement: timber keys add registers a person's later key

    #[test]
    fn keys_add_registers_the_owners_second_key_signed_by_both_keys() {
        let (ledger, keys) = (made(), soft_keys());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--me",
                "--ssh-key",
                "spare",
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        let digest = ledger.held()[0].leaf.clone();
        assert_eq!(
            printed,
            format!(
                "registered ssh-ed25519 {} for owner {digest} at entry 2\n",
                fingerprint(&spare())
            )
        );
        let asked: Vec<_> = keys
            .asked()
            .into_iter()
            .map(|a| (a.key.display().to_string(), a.namespace))
            .collect();
        assert_eq!(
            asked,
            [
                ("owner".to_string(), "timber-key".to_string()),
                ("spare".to_string(), "timber-key".to_string())
            ]
        );
        let domain = domain_of(&ledger);
        let owner_keys: Vec<_> = domain.principals[0]
            .keys
            .iter()
            .map(|k| k.key.clone())
            .collect();
        assert_eq!(owner_keys, [owner().line(), spare().line()]);
    }

    #[test]
    fn keys_add_refuses_a_third_owner_key_asking_no_key() {
        let ledger = made();
        with_spare(&ledger, AT, &owner());
        let (before, keys) = (ledger.held(), soft_keys());
        let ran = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--me",
                "--ssh-key",
                "third",
                "--key",
                "owner",
            ],
            false,
        );
        refused_writing_nothing(
            &ledger,
            &keys,
            &before,
            ran,
            "2 keys sign as an owner already",
        );
    }

    // Requirement: A key that stands for no person adds no person's key

    #[test]
    fn a_machines_key_signs_for_no_persons_key() {
        let ledger = made_with(&[("delta", &delta())]);
        let (before, keys) = (ledger.held(), soft_keys());
        let ran = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--me",
                "--ssh-key",
                "spare",
                "--key",
                "delta",
            ],
            false,
        );
        refused_writing_nothing(&ledger, &keys, &before, ran, "stands for no person");
    }

    // Requirement: A person's key is a security key or a plain SSH key

    /// A plain key signs as the owner's with no touch, and the person is
    /// told so of each key that signs.
    #[test]
    fn a_plain_key_is_registered_for_a_person_and_says_that_it_signs_with_no_touch() {
        let (ledger, keys) = (made(), soft_keys());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--me",
                "--ssh-key",
                "spare",
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        assert_eq!(domain_of(&ledger).keys.len(), 2);
        let (owner, spare) = (fingerprint(&owner()), fingerprint(&spare()));
        assert_eq!(
            keys.told(),
            [
                format!("your key owner ({owner}) signs to add your new key, {spare}, to this computer's ledger; it signs with no touch, and each act it signs says so\n"),
                format!("your new key spare ({spare}) signs to show that it is yours; it signs with no touch, and each act it signs says so\n"),
            ]
        );
    }

    // Requirement: A key the ledger has held is never registered again

    #[test]
    fn a_revoked_key_added_again_is_refused_naming_its_entries() {
        let ledger = made();
        with_spare(&ledger, AT, &owner());
        revoked(&ledger, &fingerprint(&spare()), AT, &owner());
        let (before, keys) = (ledger.held(), soft_keys());
        let ran = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--me",
                "--ssh-key",
                "spare",
                "--key",
                "owner",
            ],
            false,
        );
        assert!(ran.1.contains("revoked at entry 3"), "{}", ran.1);
        refused_writing_nothing(&ledger, &keys, &before, ran, "registered at entry 2");
    }

    // Requirement: An owner adds a machine's SSH key

    #[test]
    fn keys_add_registers_a_new_machine_and_a_later_key_of_it() {
        let files = tempfile::TempDir::new().unwrap();
        let (ledger, keys) = (made(), soft_keys());
        let first = public_file(&files, "delta.pub", &delta());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--machine",
                "delta",
                "--ssh-key",
                &first,
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        let two = ledger.held()[1].clone();
        assert!(
            printed.starts_with(&format!(
                "registered ssh-ed25519 {} for machine delta {} at entry 2\n",
                fingerprint(&delta()),
                two.leaf
            )),
            "{printed}"
        );
        let next = SoftKey::new(SoftType::Plain, 7);
        let later = public_file(&files, "next.pub", &next);
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--machine",
                "delta",
                "--ssh-key",
                &later,
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        let KeyEvent::MachineRegistered { previous, .. } = &ledger.held()[2].event else {
            panic!("entry 3 is {:?}", ledger.held()[2].event);
        };
        assert_eq!(
            previous.as_ref(),
            Some(&two.leaf),
            "it names no last key event"
        );
        let domain = domain_of(&ledger);
        let delta = domain.machine("delta").unwrap();
        assert_eq!(delta.id, two.leaf, "delta's id moved");
        assert_eq!(delta.keys.len(), 2);
    }

    // Requirement: An owner adds a machine's key in a cloud key service

    #[test]
    fn keys_add_registers_a_kms_keys_public_half_with_its_arn() {
        use crate::profiles::signer::kms::tests::public_keys;
        const STAND_IN_ARN: &str =
            "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";
        let (reach, _) = public_keys(7, "ECC_NIST_P256", "SIGN_VERIFY");
        let kms = move |arn: &KeyArn| Kms::verifying().reaching(reach.clone()).public_key(arn);
        let (ledger, keys) = (made(), soft_keys());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &kms,
            &[
                "timber",
                "keys",
                "add",
                "--machine",
                "deploy",
                "--kms",
                STAND_IN_ARN,
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.starts_with("registered ecdsa-sha2-nistp256 "),
            "{printed}"
        );
        let domain = domain_of(&ledger);
        let deploy = domain.machine("deploy").unwrap();
        assert_eq!(deploy.keys[0].kms.as_deref(), Some(STAND_IN_ARN));
        let (_, listing) = ran(&ledger, false);
        assert!(
            listing.contains(&format!(
                "aws kms {STAND_IN_ARN}\n    registered  entry 2  "
            )),
            "{listing}"
        );
    }

    #[test]
    fn a_kms_key_of_another_spec_is_refused_and_kms_out_of_reach_is_unreadable() {
        use crate::profiles::signer::kms::tests::{out_of_reach, public_keys};
        const STAND_IN_ARN: &str =
            "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";
        let line = [
            "timber",
            "keys",
            "add",
            "--machine",
            "deploy",
            "--kms",
            STAND_IN_ARN,
            "--key",
            "owner",
        ];
        let (reach, _) = public_keys(7, "RSA_2048", "SIGN_VERIFY");
        let rsa = move |arn: &KeyArn| Kms::verifying().reaching(reach.clone()).public_key(arn);
        let (ledger, keys) = (made(), soft_keys());
        let before = ledger.held();
        let ran = ran_with(&ledger, &keys, &rsa, &line, false);
        assert!(ran.1.contains(STAND_IN_ARN), "{}", ran.1);
        refused_writing_nothing(&ledger, &keys, &before, ran, "RSA_2048");
        let gone = out_of_reach();
        let unreached = move |arn: &KeyArn| Kms::verifying().reaching(gone.clone()).public_key(arn);
        let (code, printed) = ran_with(&ledger, &keys, &unreached, &line, false);
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert_eq!(ledger.held(), before, "the ledger moved");
        assert_eq!(keys.asked(), [], "a key was asked to sign");
    }

    /// A key whose material was imported, or is held in an external key
    /// store, was outside KMS, so it is registered for no machine
    /// (a-key-service-signer-signs-only-with-a-key-that-never-left-it).
    #[test]
    fn a_kms_key_made_outside_kms_is_refused_naming_its_origin() {
        use crate::profiles::signer::kms::tests::public_keys_from;
        for origin in ["EXTERNAL", "EXTERNAL_KEY_STORE"] {
            let (reach, _) = public_keys_from(7, "ECC_NIST_P256", "SIGN_VERIFY", origin);
            let outside =
                move |arn: &KeyArn| Kms::verifying().reaching(reach.clone()).public_key(arn);
            let (ledger, keys) = (made(), soft_keys());
            let before = ledger.held();
            let ran = ran_with(
                &ledger,
                &keys,
                &outside,
                &[
                    "timber",
                    "keys",
                    "add",
                    "--machine",
                    "deploy",
                    "--kms",
                    ARN,
                    "--key",
                    "owner",
                ],
                false,
            );
            assert!(ran.1.contains(ARN), "{}", ran.1);
            let named = format!("has the origin {origin}:");
            refused_writing_nothing(&ledger, &keys, &before, ran, &named);
        }
    }

    // Requirement: A machine's key is a key with no touch

    #[test]
    fn a_security_key_is_refused_for_a_machine() {
        let files = tempfile::TempDir::new().unwrap();
        let (ledger, keys) = (made(), soft_keys());
        let before = ledger.held();
        let touched = SoftKey::new(SoftType::Ed25519Sk, 4);
        let file = public_file(&files, "touched.pub", &touched);
        let ran = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--machine",
                "delta",
                "--ssh-key",
                &file,
                "--key",
                "owner",
            ],
            false,
        );
        refused_writing_nothing(
            &ledger,
            &keys,
            &before,
            ran,
            "a machine's key is an SSH key, ssh-ed25519, or a key in a cloud key service",
        );
    }

    // Requirement: Only an owner adds or revokes a machine's key

    #[test]
    fn a_machines_key_signs_for_no_machine_and_kms_is_not_reached() {
        let ledger = made_with(&[("delta", &delta())]);
        let (before, keys) = (ledger.held(), soft_keys());
        let ran = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--machine",
                "deploy",
                "--kms",
                ARN,
                "--key",
                "delta",
            ],
            false,
        );
        refused_writing_nothing(
            &ledger,
            &keys,
            &before,
            ran,
            "only an owner adds or revokes a machine's key",
        );
        let ran = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "revoke",
                &fingerprint(&delta()),
                "--key",
                "delta",
            ],
            false,
        );
        refused_writing_nothing(
            &ledger,
            &keys,
            &before,
            ran,
            "only an owner adds or revokes a machine's key",
        );
    }

    // Requirement: timber keys revoke revokes a key by its fingerprint

    #[test]
    fn the_owner_revokes_a_lost_key_and_a_machines_key() {
        let ledger = made_with(&[("delta", &delta())]);
        with_spare(&ledger, AT, &owner());
        let keys = soft_keys();
        let lost = fingerprint(&spare());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &["timber", "keys", "revoke", &lost, "--key", "owner"],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        let digest = ledger.held()[0].leaf.clone();
        assert!(
            printed.starts_with(&format!(
                "revoked ssh-ed25519 {lost} of owner {digest} at entry 4\n"
            )),
            "{printed}"
        );
        assert!(
            printed.contains("warning: one key signs as an owner"),
            "{printed}"
        );
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "revoke",
                &fingerprint(&delta()),
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        let domain = domain_of(&ledger);
        assert_eq!(domain.principals[0].keys[1].revoked, Some(4));
        assert_eq!(domain.machine("delta").unwrap().keys[0].revoked, Some(5));
        let (_, listing) = ran(&ledger, false);
        assert!(
            listing.contains(&format!(
                "{lost}\n{}    revoked     entry 4  ",
                change("registered", 3, AT, &owner())
            )),
            "{listing}"
        );
    }

    // Requirement: A revocation names each signer that still lists the key

    /// A machine's SSH key and another's in KMS, each revoked in a
    /// repository whose policy lists both: the signer of the revoked key is
    /// named, the other is not, and each other repository is said to need
    /// the same change.
    #[test]
    fn a_revocation_names_each_signer_of_the_policy_that_lists_the_key() {
        let signers = [
            signer("laptop", &format!("{} laptop", delta().line())),
            signer("deploys", ARN),
            signer(
                "ci",
                "https://github.com/acme/app/.github/workflows/timber.yml",
            ),
        ];
        let listed = |key: &HeldKey| {
            let listing = signers.iter().filter(|signer| lists(signer, key));
            Some(Ok(StillListed {
                revision: Revision::new("4f2a9c1"),
                signers: listing.map(|signer| signer.id.clone()).collect(),
            }))
        };
        let kms = timber_core::domain::fingerprint(&KeyLine::new(KMS_KEY));
        for (key, named) in [(fingerprint(&delta()), "laptop"), (kms, "deploys")] {
            let (ledger, _, _) = four_keys();
            let line = ["timber", "keys", "revoke", &key, "--key", "owner", "--json"];
            let cli = Cli::try_parse_from(line).unwrap();
            let Command::Keys(args) = &cli.command else {
                panic!("parsed as {:?}", cli.command)
            };
            let mut out = Vec::new();
            let code = answer(args, &ledger, &soft_keys(), &no_kms, &listed, &mut out);
            assert_eq!(code, 0);
            let document: Value = serde_json::from_slice(&out).unwrap();
            assert_eq!(
                document["policy"]["value"],
                serde_json::json!({ "revision": "4f2a9c1", "signers": [named] })
            );
            let words = document["warnings"].to_string();
            assert!(words.contains(&format!("[signers.{named}]")), "{words}");
            assert!(words.contains("each other repository"), "{words}");
        }
    }

    /// The policy that a revocation reads is the one at the head of `main`,
    /// and a folder that is no repository has none.
    #[test]
    fn a_revocation_reads_the_policy_at_the_head_of_main() {
        let key = domain_of(&made_with(&[("delta", &delta())]))
            .machine("delta")
            .unwrap()
            .keys[0]
            .clone();
        let dir = tempfile::TempDir::new().unwrap();
        assert_eq!(still_listed(dir.path(), &key), None);
        let git = git2::Repository::init_opts(
            dir.path(),
            git2::RepositoryInitOptions::new().initial_head("main"),
        )
        .unwrap();
        std::fs::create_dir(dir.path().join(".config")).unwrap();
        let policy = dir.path().join(".config/timber.toml");
        let laptop = format!(
            "[signers.laptop]\nssh = \"{}\"\nkinds = [\"promotion\"]\n",
            delta().line()
        );
        std::fs::write(&policy, laptop).unwrap();
        let mut index = git.index().unwrap();
        index.add_path(Path::new(".config/timber.toml")).unwrap();
        let tree = git.find_tree(index.write_tree().unwrap()).unwrap();
        let author = git2::Signature::now("t", "t@example.com").unwrap();
        let message = "feat: the laptop signs";
        git.commit(Some("HEAD"), &author, &author, message, &tree, &[])
            .unwrap();
        std::fs::write(&policy, "").unwrap();
        let _git = crate::profiles::landing::checkout::git();
        let listed = still_listed(dir.path(), &key).unwrap().unwrap();
        assert_eq!(listed.signers, [SignerId::new("laptop")]);
    }

    // Requirement: No revocation is refused for the owner keys it leaves

    #[test]
    fn the_last_owner_key_revoked_is_taken_and_says_no_key_signs_as_an_owner() {
        let (ledger, keys) = (made(), soft_keys());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "revoke",
                &fingerprint(&owner()),
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        assert_eq!(ledger.held().len(), 2, "no revocation was appended");
        assert!(
            printed.contains("warning: no key signs as an owner"),
            "{printed}"
        );
    }

    // Requirement: A revocation names a key the ledger holds

    #[test]
    fn a_key_revoked_twice_names_its_revocation_and_one_never_held_is_absent() {
        let ledger = made_with(&[("delta", &delta())]);
        revoked(&ledger, &fingerprint(&delta()), AT, &owner());
        let (before, keys) = (ledger.held(), soft_keys());
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "revoke",
                &fingerprint(&delta()),
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.contains("was revoked at entry 3 already"),
            "{printed}"
        );
        assert_eq!(ledger.held(), before);
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &["timber", "keys", "revoke", "SHA256:none", "--key", "owner"],
            false,
        );
        assert_eq!(code, render::ABSENT, "{printed}");
        assert!(printed.contains("SHA256:none"), "{printed}");
        assert_eq!(ledger.held(), before);
        assert_eq!(keys.asked(), [], "a key was asked to sign");
    }

    // Requirement: Each entry is signed in timber-key, a security key's with
    // its person present

    #[test]
    fn a_signature_with_no_one_present_is_refused_and_one_in_boom_refuses_the_ledger() {
        let ledger = made();
        let (before, keys) = (ledger.held(), soft_keys());
        let untouched = SoftKey::new(SoftType::EcdsaSk, 4);
        keys.add("untouched", untouched);
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--me",
                "--ssh-key",
                "untouched",
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("user-presence flag is unset"), "{printed}");
        assert_eq!(ledger.held(), before);
        let ask =
            ask_person_key(&domain_of(&ledger), &owner().line(), &spare().line(), AT).unwrap();
        let boom = Sshsig::new(owner().sign("boom", &ask.message).unwrap());
        ledger.holds(ask.signed(
            boom,
            Some(signed(&spare(), ask.possession.as_ref().unwrap())),
        ));
        let (code, listing) = ran(&ledger, false);
        assert_eq!(code, render::UNREADABLE, "{listing}");
        assert!(listing.contains("entry 2: "), "{listing}");
        assert!(listing.contains("namespace boom"), "{listing}");
    }

    // Requirement: A key change is appended only after the head its signer read

    #[test]
    fn a_change_over_a_ledger_that_moved_is_refused_naming_its_head() {
        let ledger = made_with(&[("delta", &delta())]);
        let other = ask_machine_key(
            &domain_of(&ledger),
            &owner().line(),
            "deploy",
            &SoftKey::new(SoftType::Plain, 8).line(),
            None,
            AT,
        )
        .unwrap();
        let possession = None;
        let held = ledger.holds(other.signed(signed(&owner(), &other.message), possession));
        let entries = ledger.held();
        let undone: Vec<_> = entries[..2].to_vec();
        let ledger = FakeDomainLedger::new();
        for entry in &undone {
            ledger.holds(entry.event.clone());
        }
        assert_eq!(ledger.held().len(), 2);
        ledger.cut_in(held.event.clone());
        let keys = soft_keys();
        let (code, printed) = ran_with(
            &ledger,
            &keys,
            &no_kms,
            &[
                "timber",
                "keys",
                "add",
                "--me",
                "--ssh-key",
                "spare",
                "--key",
                "owner",
            ],
            false,
        );
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("entry 3"), "{printed}");
        assert_eq!(ledger.held().len(), 3, "the ledger holds the change");
    }

    // Requirement: A key change writes no secret

    /// `test` run with the resident kit's state folder on the kit's
    /// blocking pool, where `ledger_local` runs its own runtime.
    fn in_kit<T: Send + 'static>(test: impl FnOnce(std::path::PathBuf) -> T + Send + 'static) -> T {
        weir_resident::kit::run(weir_resident::kit::Setup::default(), |kit| async move {
            let state = kit.state().to_path_buf();
            tokio::task::spawn_blocking(move || test(state))
                .await
                .expect("the test ran")
        })
    }

    #[test]
    fn a_persons_key_and_a_machines_key_write_no_byte_of_a_keys_file_but_its_public_half() {
        in_kit(|state| {
            let files = tempfile::TempDir::new().unwrap();
            let keys = SoftKeys::new();
            let mut secrets = Vec::new();
            for (name, soft) in [("owner", owner()), ("spare", spare())] {
                let file = files.path().join(name);
                let secret = format!("the private half of {name}, which ssh-keygen alone reads");
                std::fs::write(
                    &file,
                    format!("-----BEGIN OPENSSH PRIVATE KEY-----\n{secret}\n-----END OPENSSH PRIVATE KEY-----\n"),
                )
                .unwrap();
                std::fs::write(
                    weir_sign::public_key_path(&file),
                    format!("{}\n", soft.line()),
                )
                .unwrap();
                keys.add(&file, soft);
                secrets.push(secret);
            }
            let owner_file = files.path().join("owner");
            let ledger = LocalLedger::at(&folders(&state));
            ledger
                .append(
                    None,
                    &KeyEvent::First {
                        key: owner().line(),
                        signature: signed(
                            &owner(),
                            &timber_core::domain::domain_made(&owner().line(), AT),
                        ),
                        at: AT.into(),
                    },
                )
                .unwrap();
            let delta_file = public_file(&files, "delta.pub", &delta());
            let owner_path = owner_file.to_str().unwrap();
            let spare_path = files.path().join("spare");
            for line in [
                vec![
                    "timber",
                    "keys",
                    "add",
                    "--me",
                    "--ssh-key",
                    spare_path.to_str().unwrap(),
                    "--key",
                    owner_path,
                ],
                vec![
                    "timber",
                    "keys",
                    "add",
                    "--machine",
                    "delta",
                    "--ssh-key",
                    &delta_file,
                    "--key",
                    owner_path,
                ],
            ] {
                let cli = Cli::try_parse_from(line).unwrap();
                let Command::Keys(args) = &cli.command else {
                    unreachable!()
                };
                let mut out = Vec::new();
                let code = answer(args, &ledger, &keys, &no_kms, &|_| None, &mut out);
                assert_eq!(code, 0, "{}", String::from_utf8_lossy(&out));
            }
            drop(ledger);
            let entries = LocalLedger::at(&folders(&state)).entries().unwrap();
            assert_eq!(entries.len(), 3, "{entries:?}");
            let mut stored = Vec::new();
            let mut folders = vec![state.join("ledger/host/stores/ledger_local")];
            while let Some(folder) = folders.pop() {
                for entry in std::fs::read_dir(&folder).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        folders.push(path);
                    } else {
                        stored.push((path.clone(), std::fs::read(&path).unwrap()));
                    }
                }
            }
            let holds = |bytes: &[u8], words: &str| {
                bytes
                    .windows(words.len())
                    .any(|window| window == words.as_bytes())
            };
            for public in [spare().line(), delta().line()] {
                assert!(
                    stored
                        .iter()
                        .any(|(_, bytes)| holds(bytes, public.as_str())),
                    "no file of ledger_local holds {public}"
                );
            }
            for secret in &secrets {
                for (path, bytes) in &stored {
                    assert!(
                        !holds(bytes, secret),
                        "{} holds a private half",
                        path.display()
                    );
                }
            }
            for entry in &entries {
                let text = serde_json::to_string(&entry.event).unwrap();
                assert!(!text.contains("PRIVATE KEY"), "{text}");
                assert!(
                    !text.contains("delta@host"),
                    "the key file's comment was written: {text}"
                );
            }
        });
    }

    /// The words clap refuses `line` with.
    fn refused_flags(line: &[&str]) -> String {
        match Cli::try_parse_from(line) {
            Err(error) => error.to_string(),
            Ok(cli) => panic!("{line:?} parsed as {:?}", cli.command),
        }
    }

    /// Whether a key is the person's own or a machine's is asked for and
    /// never guessed (principal-keys: timber keys add takes a person's own
    /// key or a machine's, as its flag says).
    #[test]
    fn keys_add_with_neither_me_nor_a_machine_or_with_both_is_refused_naming_both() {
        let key = ["--ssh-key", "a", "--key", "owner"];
        for whose in [vec![], vec!["--me", "--machine", "m"]] {
            let line = [vec!["timber", "keys", "add"], whose, key.to_vec()].concat();
            let said = refused_flags(&line);
            assert!(said.contains("--me"), "{said}");
            assert!(said.contains("--machine <NAME>"), "{said}");
        }
    }

    #[test]
    fn keys_add_takes_your_own_key_by_its_file_alone() {
        let add = ["timber", "keys", "add", "--key", "owner"];
        for own in [
            vec!["--me"],
            vec!["--me", "--kms", ARN],
            vec!["--me", "--ssh-key", "a", "--kms", ARN],
            vec!["--security-key", "a"],
        ] {
            refused_flags(&[add.to_vec(), own].concat());
        }
    }

    #[test]
    fn keys_add_and_revoke_take_their_flags() {
        for line in [
            vec!["timber", "keys", "add", "--key", "owner"],
            vec!["timber", "keys", "add", "--machine", "m", "--key", "owner"],
            vec![
                "timber",
                "keys",
                "add",
                "--machine",
                "m",
                "--ssh-key",
                "f",
                "--kms",
                ARN,
                "--key",
                "owner",
            ],
            vec!["timber", "keys", "add", "--me", "--ssh-key", "a"],
            vec!["timber", "keys", "revoke", "SHA256:x"],
        ] {
            assert!(Cli::try_parse_from(&line).is_err(), "{line:?} parsed");
        }
        let cli = Cli::try_parse_from([
            "timber", "keys", "revoke", "SHA256:x", "--key", "k", "--json",
        ])
        .unwrap();
        let Command::Keys(KeysArgs {
            change: Some(KeysChange::Revoke(revoke)),
            json: true,
        }) = &cli.command
        else {
            panic!("revoke parsed as {:?}", cli.command);
        };
        assert_eq!(revoke.fingerprint, "SHA256:x");
    }
}
