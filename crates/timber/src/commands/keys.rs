//! `timber keys [--json]`: every key of every principal of the host's
//! local trust domain, the owner's and each machine's, each with its
//! registration and its revocation, read from the domain's ledger with
//! each entry counted only with its proof, and the warning while fewer
//! than two keys sign as an owner
//! (timber-manages-every-key-of-every-principal,
//! a-key-event-counts-only-with-its-domains-proof,
//! a-trust-domain-keeps-two-keys-that-sign-as-an-owner). It binds the
//! store `ledger_local` of timber's state folder, as `timber init` does,
//! asks the core's `keys`, and renders its answer; it reads no repository
//! and takes no drive.
//!
//! ```console
//! $ timber keys
//! domain local sha256:9be0c1…
//! owner sha256:9be0c1…
//!   sk-ssh-ed25519@openssh.com          SHA256:Ab1…  entry 1
//!   sk-ssh-ed25519@openssh.com          SHA256:Cd2…  entry 2
//! machine deploy sha256:3c7d…
//!   ecdsa-sha2-nistp256                 SHA256:Qm4…  aws kms arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab  entry 3
//! ```

use std::io::{self, Write};

use clap::Args;
use timber_core::domain::{keys, Domain, HeldKey, Kind, Listed, PrincipalKeys};
use timber_seams::domain::Ledger;
use timber_seams::SeamResult;

use crate::commands::init::ROOT;
use crate::profiles::domain::LocalLedger;
use crate::render;

#[derive(Debug, Args)]
pub struct KeysArgs {
    /// Print the answer as one JSON document.
    #[arg(long, global = true)]
    pub json: bool,
}

/// `timber keys` asked over the store `ledger_local` of timber's state
/// folder, which this process's `XDG_STATE_HOME`, or `HOME`, places.
pub fn run(args: &KeysArgs, out: &mut dyn Write) -> i32 {
    match LocalLedger::of_host() {
        Ok(ledger) => answer(args, &ledger, out),
        Err(not) => {
            let answer: SeamResult<Listed> = Err(not);
            let _ = render_listed(args.json, &answer, out);
            render::exit(&answer)
        }
    }
}

/// `timber keys` asked of the core over `ledger`, its answer rendered to
/// `out`; answers the exit code.
pub fn answer(args: &KeysArgs, ledger: &dyn Ledger, out: &mut dyn Write) -> i32 {
    let answer = keys(ledger);
    let _ = render_listed(args.json, &answer, out);
    render::exit(&answer)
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

/// `key` on one line under its principal: its type, its fingerprint, a
/// KMS key's ARN, the entry that registered it and any that revoked it.
fn key_line(key: &HeldKey) -> String {
    let kind = timber_core::domain::key_type(&key.key);
    let kms = key
        .kms
        .as_ref()
        .map_or_else(String::new, |arn| format!("aws kms {arn}  "));
    let revoked = key
        .revoked
        .map_or_else(String::new, |at| format!(", revoked at entry {at}"));
    format!(
        "  {kind:<TYPE_WIDTH$}  {}  {kms}entry {}{revoked}",
        key.fingerprint, key.registered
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
/// first, with every key it holds or held, and each entry that counts for
/// nothing with why.
pub(crate) fn domain_text(out: &mut dyn Write, domain: &Domain) -> io::Result<()> {
    writeln!(out, "domain {ROOT} {}", domain.digest)?;
    for principal in &domain.principals {
        writeln!(out, "{}", principal_line(principal))?;
        for key in &principal.keys {
            writeln!(out, "{}", key_line(key))?;
        }
    }
    for uncounted in &domain.uncounted {
        writeln!(
            out,
            "entry {} counts for nothing: {}",
            uncounted.entry, uncounted.why
        )?;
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
    use timber_fakes::{FakeDomainLedger, SoftKey, SoftType};
    use timber_seams::domain::{Entry, KeyEvent, KeyLine, Sshsig};

    use super::*;
    use crate::{Cli, Command};
    use clap::Parser;

    const AT: &str = "2026-12-13T09:00:00Z";

    /// The ARN of a key in KMS, of the published form.
    const ARN: &str = "arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";

    /// A machine's key in AWS KMS, the published example's P-256 key.
    const KMS_KEY: &str = "ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q=";

    fn owner() -> SoftKey {
        SoftKey::new(SoftType::Ed25519Sk, 1)
    }

    fn spare() -> SoftKey {
        SoftKey::new(SoftType::EcdsaSk, 2)
    }

    fn deneb() -> SoftKey {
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

    /// The owner's second key `spare` added to `ledger`.
    fn with_spare(ledger: &FakeDomainLedger) -> Entry {
        let ask = ask_person_key(&domain_of(ledger), &owner().line(), &spare().line(), AT).unwrap();
        held(ledger, &ask, &owner(), Some(&spare()))
    }

    /// The machine `machine`'s key `key`, with `kms`, added to `ledger`.
    fn with_machine(
        ledger: &FakeDomainLedger,
        machine: &str,
        key: &KeyLine,
        kms: Option<&str>,
    ) -> Entry {
        let ask =
            ask_machine_key(&domain_of(ledger), &owner().line(), machine, key, kms, AT).unwrap();
        held(ledger, &ask, &owner(), None)
    }

    /// The key whose fingerprint is `fingerprint` revoked in `ledger`.
    fn revoked(ledger: &FakeDomainLedger, fingerprint: &str) -> Entry {
        let Revocation::Ask(ask) =
            ask_revoke(&domain_of(ledger), &owner().line(), fingerprint, AT).unwrap()
        else {
            panic!("the key was revoked already");
        };
        held(ledger, &ask, &owner(), None)
    }

    fn ran(ledger: &FakeDomainLedger, json: bool) -> (i32, String) {
        let mut out = Vec::new();
        let code = answer(&KeysArgs { json }, ledger, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// `key`'s line in a listing, as `timber keys` prints it.
    fn listed(kind: &str, fingerprint: &str, rest: &str) -> String {
        format!("  {kind:<34}  {fingerprint}  {rest}\n")
    }

    // Requirement: timber keys lists every key of every principal

    #[test]
    fn timber_keys_lists_the_owner_and_each_machine_with_every_key() {
        let ledger = made();
        with_spare(&ledger);
        let three = with_machine(&ledger, "deneb", &deneb().line(), None);
        let four = with_machine(&ledger, "deploy", &KeyLine::new(KMS_KEY), Some(ARN));
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        let digest = ledger.held()[0].leaf.to_string();
        let kms = timber_core::domain::fingerprint(&KeyLine::new(KMS_KEY));
        assert_eq!(
            printed,
            [
                format!("domain local {digest}\n"),
                format!("owner {digest}\n"),
                listed(
                    "sk-ssh-ed25519@openssh.com",
                    &fingerprint(&owner()),
                    "entry 1"
                ),
                listed(
                    "sk-ecdsa-sha2-nistp256@openssh.com",
                    &fingerprint(&spare()),
                    "entry 2"
                ),
                format!("machine deneb {}\n", three.leaf),
                listed("ssh-ed25519", &fingerprint(&deneb()), "entry 3"),
                format!("machine deploy {}\n", four.leaf),
                listed(
                    "ecdsa-sha2-nistp256",
                    &kms,
                    &format!("aws kms {ARN}  entry 4")
                ),
            ]
            .concat()
        );
    }

    #[test]
    fn a_revoked_key_is_listed_with_the_entry_that_revoked_it() {
        let ledger = made();
        with_spare(&ledger);
        with_machine(&ledger, "deneb", &deneb().line(), None);
        with_machine(&ledger, "deploy", &KeyLine::new(KMS_KEY), Some(ARN));
        let five = revoked(&ledger, &fingerprint(&deneb()));
        assert_eq!(five.number, 5);
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed.contains(&listed(
                "ssh-ed25519",
                &fingerprint(&deneb()),
                "entry 3, revoked at entry 5"
            )),
            "{printed}"
        );
    }

    #[test]
    fn an_entry_that_counts_for_nothing_is_listed_with_why() {
        let ledger = made();
        let ask = ask_machine_key(
            &domain_of(&ledger),
            &owner().line(),
            "deneb",
            &deneb().line(),
            None,
            AT,
        )
        .unwrap();
        held(&ledger, &ask, &deneb(), None);
        let (code, printed) = ran(&ledger, false);
        assert_eq!(code, 0, "{printed}");
        assert!(
            printed
                .contains("entry 2 counts for nothing: its signature is by no standing owner key"),
            "{printed}"
        );
        assert!(!printed.contains("machine deneb"), "{printed}");
    }

    // Requirement: timber keys answers every key as JSON on request

    #[test]
    fn timber_keys_answers_one_document_naming_every_principal_and_key() {
        let ledger = made();
        let two = with_machine(&ledger, "deneb", &deneb().line(), None);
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
        assert_eq!(principals[1]["kind"], "machine");
        assert_eq!(principals[1]["name"], "deneb");
        assert_eq!(principals[1]["id"], two.leaf.as_str());
        assert_eq!(principals[1]["keys"][0]["key"], deneb().line().as_str());
        assert_eq!(principals[1]["keys"][0]["registered"], 2);
        assert_eq!(value["domain"]["uncounted"], serde_json::json!([]));
        assert_eq!(value["warning"], ONE_KEY_SIGNS);
    }

    #[test]
    fn the_printed_json_is_the_cores_answer_value_for_value() {
        let ledger = made();
        with_machine(&ledger, "deneb", &deneb().line(), None);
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
                 add a second security key: timber keys add --security-key <file> --key <file>\n"
            ),
            "{one}"
        );
        with_spare(&ledger);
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
}
