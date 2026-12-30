//! `timber init --key <file> [--second-key <file>] [--json]`: with no
//! cloud, the host's local trust domain made or answered
//! (a-local-trust-domain-is-made-by-timber-init-and-joins-by-a-mapping-both-sign,
//! timber-init-takes-the-owners-key-files-asks-for-the-second-and-prints-the-pin).
//! It binds the store `ledger_local` of timber's data folder and
//! weir-sign's `SshKeygen` with no passphrase program, so `ssh-keygen`
//! asks on the person's terminal where a key has a passphrase and each
//! key says what it signs, a security key asking for its touch and a plain
//! SSH key saying that it signs with none, and asks the core's `init`. It asks for
//! the owner's second key on standard error, only where standard input is
//! a terminal and `--key` names the key that signs it. It reads no
//! repository, takes no drive, and writes no file of any repository: it
//! prints the `[roots]` table that pins the domain, which the person lands
//! through the merge gate
//! (a-policy-pins-its-trust-domain-by-its-first-entry). Beside the ledger it
//! keeps the file and the name of `--key`'s key, and the program that gives its
//! passphrase where `--askpass` names one, which signs for the person
//! on this computer from then on, for each tool that asks timber
//! (a-person-names-their-key-once-and-timber-asks-for-it).
//!
//! Right after the owner's key it registers this computer's own, the one that
//! timber signs with here, under the name it signs as, so each store's head
//! counts; where there is no given key, it makes one, before the first touch,
//! so that both touches name it. That key lies in the system's key store and
//! in no file, and is never replaced, so a run that stops before the ledger
//! begins leaves a key that the next run uses. Where the computer signs with a
//! key service's key, which signs no head, it says so in one line. Run again,
//! it adds that entry where the ledger lacks it.
//! Where a key is kept beside a ledger that is gone, it asks no key to sign and
//! makes no second first entry. Once the folder of a ledger that is gone is
//! away, a run that names `--key` begins a new ledger there, and no other act
//! does, and it says on standard error that the old one is gone
//! (timber-refuses-a-hosts-own-ledger-that-does-not-go-on-from-the-last-head-it-read).
//! It registers none on a host attached to an account, whose ledger is frozen
//! (a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen), and says so in
//! one line.
//!
//! ```console
//! $ timber init --key ~/.ssh/id_ed25519_sk
//! the file of your second key, or nothing to add it later:
//! touch your security key /home/owner/.ssh/id_ed25519_sk (SHA256:Ab1…) to make it your key on this computer, delta, and begin the computer's ledger
//! touch your security key /home/owner/.ssh/id_ed25519_sk (SHA256:Ab1…) to add this computer's own key, delta's, SHA256:Ef3…, to its ledger
//! domain local sha256:9be0c1…
//! owner sha256:9be0c1…
//!   sk-ssh-ed25519@openssh.com  SHA256:Ab1…  entry 1
//! machine delta
//!   ssh-ed25519  SHA256:Ef3…  entry 2
//! pin it in .config/timber.toml:
//!   [roots.local]
//!   domain = "sha256:9be0c1…"
//! warning: one key signs as an owner; a lost key leaves no owner who can sign
//!   add a second key: timber init --second-key <file> --key <file>
//! $ timber init --key ~/.ssh/id_ed25519
//! your key /home/owner/.ssh/id_ed25519 (SHA256:Jk7…) signs to make it your key on this computer, delta, and begin the computer's ledger; it signs with no touch, and each act it signs says so
//! your key /home/owner/.ssh/id_ed25519 (SHA256:Jk7…) signs to add this computer's own key, delta's, SHA256:Ef3…, to its ledger; it signs with no touch, and each act it signs says so
//! ```

use std::ffi::OsString;
use std::io::{self, BufRead, IsTerminal as _, Write};
use std::path::{Path, PathBuf};

use clap::Args;
use timber_core::domain::{
    fingerprint, init, key_type, ComputersKey, InitAsk, Initialized, OfComputer,
};
use timber_seams::domain::{KeyEvent, Ledger};
use timber_seams::{utc, SeamError, SeamResult};
use weir_sign::{Key, Keys, SshKeygen};

use crate::commands::now;
use crate::commands::serve::host::Host;
use crate::profiles::domain::signing::{self, Said};
use crate::profiles::domain::LocalLedger;
use crate::render;

/// The root a local domain is pinned under in the policy file.
pub const ROOT: &str = "local";

#[derive(Clone, Debug, Args)]
pub struct DomainArgs {
    /// The file of the owner's key, a security key or a plain SSH key, as
    /// `ssh-keygen -Y sign -f` takes it, its public half `<file>.pub`
    /// beside it. It makes the host's local trust domain, registers this
    /// computer's own key in it, and sets up no installation.
    #[arg(long, conflicts_with_all = ["branch", "drive"])]
    pub key: Option<PathBuf>,
    /// The file of the owner's second key, registered signed by
    /// the key of --key and by itself.
    #[arg(long = "second-key", conflicts_with_all = ["branch", "drive"])]
    pub second_key: Option<PathBuf>,
    /// The name you give the key of --key, by which each tool shows it; the
    /// name of its file where you give none.
    #[arg(long, requires = "key", conflicts_with_all = ["branch", "drive"])]
    pub name: Option<String>,
    /// The program that gives the passphrase of the key of --key on its
    /// standard output, which `ssh-keygen` runs as `SSH_ASKPASS`; '' for
    /// none. Each tool that asks timber which key signs is told of it. A run
    /// that names none leaves it as it was. timber never runs it.
    #[arg(long, value_name = "PROGRAM", requires = "key", conflicts_with_all = ["branch", "drive"])]
    pub askpass: Option<OsString>,
    /// Whether the answer is printed as one JSON document: `timber init`'s
    /// own `--json`, which the setup takes too.
    #[arg(skip)]
    pub json: bool,
}

impl DomainArgs {
    /// Whether a key of the owner's is named.
    pub fn names_a_key(&self) -> bool {
        self.key.is_some() || self.second_key.is_some()
    }
}

/// `timber init` asked over the store `ledger_local` of timber's data
/// folder, which this process's `XDG_DATA_HOME`, or `HOME`, places, the
/// owner's keys signing through `ssh-keygen`, and the second key asked on
/// a terminal, and the answer as `json` where it is asked so.
pub fn run(args: &DomainArgs, json: bool, out: &mut dyn Write) -> i32 {
    let args = &DomainArgs {
        json,
        ..args.clone()
    };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let ledger = LocalLedger::of_host().and_then(|ledger| {
        let ledger = if args.key.is_some() {
            ledger.beginning()
        } else {
            ledger
        };
        signing::not_lost(&ledger)?;
        Ok(ledger)
    });
    let ledger = match ledger {
        Ok(ledger) => ledger,
        Err(not) => {
            let answer: SeamResult<Initialized> = Err(not);
            let _ = render_answer(args, &answer, None, Vec::new(), out);
            return exit(&answer);
        }
    };
    let keys = SshKeygen::default();
    let mut ask = || on_terminal(home.as_deref());
    let keep = |file: &Path, said: Said| signing::keep(&ledger, file, said);
    let host = Host::of_environment();
    let computer = Computer {
        key: &mut || computers_key(host.as_ref().map_err(Clone::clone)?),
        warning: host.as_ref().ok().and_then(warning),
    };
    answer(args, &ledger, &keys, &mut ask, computer, &keep, out)
}

/// The key that timber signs with on `host`, this computer, and the name it signs as,
/// the given key made where there is none; none where the host attached to
/// an account, which froze its ledger, or signs with a key service's key or none.
fn computers_key(host: &Host) -> SeamResult<Option<ComputersKey>> {
    if attached(host) {
        return Ok(None);
    }
    let own = host.own_key()?;
    Ok(own.map(|(signer, key)| ComputersKey {
        name: signer.to_string(),
        key,
    }))
}

/// Whether `host` attached to an account, which froze its ledger.
fn attached(host: &Host) -> bool {
    let ledger = host.ledger().attached_in(host.accounts().as_deref());
    ledger.attachment().is_some()
}

/// What a run on `host` says beside its answer: that an attached host's key is
/// left out, or why no yes given there counts for good.
fn warning(host: &Host) -> Option<String> {
    match attached(host) {
        true => Some(ATTACHED.to_string()),
        false => not_for_good(host),
    }
}

/// Why this computer's key is in no ledger that this run writes.
const ATTACHED: &str = "this run registers no key of this computer's: the computer is attached to an account, and the attach froze its own ledger";

/// Why no yes that is given on `host` counts for good; none where its own key
/// signs each store's head, on an attached host, and where the host's settings
/// do not read, which the ask for its key says.
fn not_for_good(host: &Host) -> Option<String> {
    if attached(host) {
        return None;
    }
    host.signs_no_head().ok().flatten()
}

/// This computer as a run sets it up: what gives its own key, and what the run
/// says of it beside its answer.
pub struct Computer<'a> {
    pub key: OfComputer<'a>,
    pub warning: Option<String>,
}

/// `timber init` asked of the core over `ledger` and `keys`, the second
/// key asked of `ask`, the computer's own key of `computer`, and the file
/// and the name of `--key`'s key, a
/// standing owner key once the core answers, kept by `keep` as the key that
/// signs on this computer; its answer rendered to `out`. Answers the exit
/// code: 0 where the run ended as asked, and the refusal's or the
/// answer's own code otherwise. A name of no name's form is refused before
/// any key signs.
pub fn answer(
    args: &DomainArgs,
    ledger: &dyn Ledger,
    keys: &dyn Keys,
    ask: &mut dyn FnMut() -> Option<Key>,
    computer: Computer,
    keep: Keep,
    out: &mut dyn Write,
) -> i32 {
    let request = InitAsk {
        key: args.key.as_deref().map(Key::at),
        second_key: args.second_key.as_deref().map(Key::at),
        at: utc(now()),
    };
    let mut no_key = None;
    let mut own = || (computer.key)().inspect_err(|not| no_key = Some(not.clone()));
    let answer = match args.name.as_deref().map(signing::check_name) {
        Some(Err(not)) => Err(not),
        _ => init(ledger, keys, ask, &mut own, &request),
    };
    let said = Said {
        name: args.name.as_deref(),
        askpass: args.askpass.as_deref().map(Path::new),
    };
    let not_kept = match (&answer, &args.key) {
        (Ok(_), Some(file)) => keep(file, said).err(),
        _ => None,
    };
    let warnings = match &answer {
        Ok(initialized) => {
            let left_out = no_key.map(|not| left_out(&not, initialized));
            computer.warning.into_iter().chain(left_out).collect()
        }
        Err(_) => Vec::new(),
    };
    let _ = render_answer(args, &answer, not_kept.as_ref(), warnings, out);
    match (exit(&answer), &not_kept) {
        (render::OK, Some(not)) => render::code(not),
        (code, _) => code,
    }
}

/// That the run did not add this computer's own key, for `not`, what that
/// leaves undone and what the person does; `not` in its own words only where
/// `initialized` was refused for another cause, which it then says.
fn left_out(not: &SeamError, initialized: &Initialized) -> String {
    let why = match &initialized.refused {
        Some(said) if said == not => String::new(),
        _ => format!(" ({not})"),
    };
    format!(
        "this run did not add this computer's own key to its ledger{why}: until the ledger holds it, no store's head is signed here, and a yes given here counts, but not for good; once that is mended, run timber init --key <file> again, which adds it"
    )
}

/// What keeps the file of the key that signs on this computer, with what the
/// person said of it.
pub type Keep<'a> = &'a dyn Fn(&Path, Said) -> SeamResult<()>;

fn render_answer(
    args: &DomainArgs,
    answer: &SeamResult<Initialized>,
    not_kept: Option<&SeamError>,
    mut warnings: Vec<String>,
    out: &mut dyn Write,
) -> io::Result<()> {
    warnings.extend(not_kept.map(ToString::to_string));
    match (answer, args.json) {
        (_, true) => render::json_warned(out, answer, None, &warnings),
        (Ok(initialized), false) => {
            text(out, initialized)?;
            render::warning_lines(out, &warnings)
        }
        (Err(not), false) => render::not(out, "", not),
    }
}

/// The exit code: the answer's own where there is none, the refusal's
/// where a refusal ended the run after it wrote an entry, and 0 otherwise.
fn exit(answer: &SeamResult<Initialized>) -> i32 {
    match answer {
        Err(not) => render::code(not),
        Ok(Initialized {
            refused: Some(not), ..
        }) => render::code(not),
        Ok(_) => render::OK,
    }
}

/// The answer as a person reads it: the domain's digest, the owner's id
/// and each standing owner key, the computer's key where the run registered
/// it, the table that pins the domain, the refusal that ended the run, and the
/// warning while one key signs as an owner.
fn text(out: &mut dyn Write, initialized: &Initialized) -> io::Result<()> {
    let domain = &initialized.domain;
    writeln!(out, "domain {ROOT} {}", domain.digest)?;
    writeln!(out, "owner {}", domain.owner)?;
    for key in &domain.keys {
        let kind = key.key.as_str().split(' ').next().unwrap_or_default();
        writeln!(out, "  {kind}  {}  entry {}", key.fingerprint, key.entry)?;
    }
    for entry in &initialized.written {
        if let KeyEvent::MachineRegistered { machine, key, .. } = &entry.event {
            let (kind, print) = (key_type(key), fingerprint(key));
            writeln!(out, "machine {machine}")?;
            writeln!(out, "  {kind}  {print}  entry {}", entry.number)?;
        }
    }
    writeln!(out, "pin it in .config/timber.toml:")?;
    writeln!(out, "  [roots.{ROOT}]")?;
    writeln!(out, "  domain = \"{}\"", domain.digest)?;
    if let Some(not) = &initialized.refused {
        render::not(out, "", not)?;
    }
    if let Some(warning) = &initialized.warning {
        let mut lines = warning.lines();
        if let Some(first) = lines.next() {
            writeln!(out, "warning: {first}")?;
        }
        for line in lines {
            writeln!(out, "  {line}")?;
        }
    }
    Ok(())
}

/// The file of the owner's second key, asked on standard error
/// where standard input is a terminal; none where it is not, or where the
/// answer is empty. A leading `~/` is read under `home`.
fn on_terminal(home: Option<&Path>) -> Option<Key> {
    let input = io::stdin();
    let terminal = input.is_terminal();
    asked(terminal, &mut input.lock(), &mut io::stderr(), home)
}

/// The file of the owner's second key, asked on `error` and
/// read from `input` where `terminal`; none, asking nothing and reading
/// nothing, where it is not, and none where the answer is empty. A
/// leading `~/` is read under `home`.
fn asked(
    terminal: bool,
    input: &mut dyn BufRead,
    error: &mut dyn Write,
    home: Option<&Path>,
) -> Option<Key> {
    if !terminal {
        return None;
    }
    let _ = write!(
        error,
        "the file of your second key, or nothing to add it later: "
    );
    let _ = error.flush();
    let mut line = String::new();
    input.read_line(&mut line).ok()?;
    file_of(line.trim(), home).map(Key::at)
}

/// The file an answer names: none for an empty answer, a leading `~/`
/// read under `home`.
fn file_of(answer: &str, home: Option<&Path>) -> Option<PathBuf> {
    if answer.is_empty() {
        return None;
    }
    match (answer.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => Some(home.join(rest)),
        _ => Some(PathBuf::from(answer)),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;
    use timber_core::answer_json;
    use timber_fakes::{FakeDomainLedger, SoftKey, SoftKeys, SoftType};
    use timber_seams::domain::{KeyEvent, Sshsig};
    use timber_seams::SignerId;

    use super::*;
    use crate::profiles::drive_store::drive::open::folders;
    use crate::profiles::signer::host_key::HostKey;
    use crate::{Cli, Command};
    use clap::Parser;

    fn soft_keys() -> SoftKeys {
        let keys = SoftKeys::new();
        keys.add("a", SoftKey::new(SoftType::Plain, 1));
        keys.add("b", SoftKey::new(SoftType::Plain, 2));
        keys
    }

    /// A computer with no key of its own.
    fn nameless() -> Computer<'static> {
        Computer {
            // A closure that holds nothing takes no memory, so none is leaked.
            key: Box::leak(Box::new(|| Ok(None))),
            warning: None,
        }
    }

    fn args(key: Option<&str>, second: Option<&str>, json: bool) -> DomainArgs {
        DomainArgs {
            key: key.map(PathBuf::from),
            second_key: second.map(PathBuf::from),
            name: None,
            askpass: None,
            json,
        }
    }

    /// The command over `ledger` and `keys`, the ask answered `asked`:
    /// its exit code and what it printed.
    fn ran(
        ledger: &FakeDomainLedger,
        keys: &SoftKeys,
        args: &DomainArgs,
        asked: Option<&str>,
    ) -> (i32, String) {
        let mut out = Vec::new();
        let mut ask = || asked.map(Key::at);
        let code = answer(
            args,
            ledger,
            keys,
            &mut ask,
            nameless(),
            &|_, _| Ok(()),
            &mut out,
        );
        (code, String::from_utf8(out).unwrap())
    }

    // Requirement: timber init prints the table that pins the domain

    #[test]
    fn init_prints_the_table_that_pins_the_domain() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let (code, printed) = ran(&ledger, &keys, &args(Some("a"), None, false), None);
        assert_eq!(code, 0, "{printed}");
        let digest = ledger.held()[0].leaf.to_string();
        let fingerprint = weir_sign::fingerprint(&SoftKey::new(SoftType::Plain, 1).public_key());
        assert_eq!(
            printed,
            format!(
                "domain local {digest}\n\
                 owner {digest}\n  \
                 ssh-ed25519  {fingerprint}  entry 1\n\
                 pin it in .config/timber.toml:\n  \
                 [roots.local]\n  \
                 domain = \"{digest}\"\n\
                 warning: one key signs as an owner; a lost key leaves no owner who can sign\n  \
                 add a second key: timber init --second-key <file> --key <file>\n"
            )
        );
    }

    // Requirement: timber init registers this computer's own key

    /// The host whose folders lie under `at`, and the path at which an earlier
    /// timber kept its given key.
    fn host(at: &Path) -> (Host, PathBuf) {
        let host = Host {
            data: Some(at.join("data")),
            ..Host::of_state(&at.join("state"))
        };
        let key = at.join("data").join(crate::profiles::signer::HOST_KEY);
        (host, key)
    }

    #[test]
    fn setup_makes_the_given_key_in_no_file_and_the_next_one_uses_it() {
        let at = tempfile::TempDir::new().unwrap();
        let (host, file) = host(at.path());
        let (name, key) = host.own_key().unwrap().expect("a key of its own");
        let public = std::fs::read_to_string(weir_sign::public_key_path(&file)).unwrap();
        assert_eq!(public, format!("{key} {name}\n"));
        assert!(!file.exists(), "the key was written to a file");
        assert_eq!(host.own_key().unwrap(), Some((name, key)));
    }

    /// A setup that stops once the computer's key is kept, since the owner's
    /// key gave no signature, leaves no ledger; the next one registers that
    /// same key, which both touches name.
    #[test]
    fn a_setup_that_stopped_before_the_first_touch_leaves_the_key_the_next_registers() {
        let at = tempfile::TempDir::new().unwrap();
        let (_, file) = host(at.path());
        // A name of the test's own, so none of the computer that runs it.
        let own = HostKey::given(SignerId::new("delta"), &file);
        let ledger = FakeDomainLedger::new();
        let set_up = |keys: &SoftKeys| {
            let mut out = Vec::new();
            let computer = Computer {
                key: &mut || {
                    let name = "delta".into();
                    Ok(Some(ComputersKey {
                        name,
                        key: own.made()?,
                    }))
                },
                warning: None,
            };
            let code = answer(
                &args(Some("a"), None, false),
                &ledger,
                keys,
                &mut || None,
                computer,
                &|_, _| Ok(()),
                &mut out,
            );
            (code, String::from_utf8(out).unwrap())
        };
        let silent = SoftKeys::new();
        silent.add(
            "a",
            SoftKey::new(SoftType::EcdsaSk, 1).silent("no touch came"),
        );
        let (code, printed) = set_up(&silent);
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(ledger.held().is_empty());
        let public = std::fs::read_to_string(weir_sign::public_key_path(&file)).unwrap();

        let keys = soft_keys();
        let (code, printed) = set_up(&keys);
        assert_eq!(code, 0, "{printed}");
        let held = ledger.held();
        assert_eq!(held.len(), 2);
        let KeyEvent::MachineRegistered { machine, key, .. } = &held[1].event else {
            panic!("the second entry is {:?}", held[1].event);
        };
        assert_eq!(public, format!("{key} {machine}\n"));
        for told in keys.told() {
            assert!(told.contains(machine), "{told}");
        }
    }

    /// A file of an earlier timber at the old path, a link among them, is
    /// refused and left as it is, and no key is registered in its place.
    #[test]
    fn a_key_file_of_an_earlier_timber_is_refused_and_left() {
        let at = tempfile::TempDir::new().unwrap();
        let (host, file) = host(at.path());
        let away = at.path().join("away");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&away, &file).unwrap();
        for text in [None, Some("no key")] {
            if let Some(text) = text {
                std::fs::write(&away, text).unwrap();
            }
            match computers_key(&host) {
                Err(SeamError::Refused(not)) => {
                    let said = not.said.unwrap_or_default();
                    assert!(said.contains("[signing]"), "{said}");
                    assert!(said.contains(&file.display().to_string()), "{said}");
                }
                other => panic!("an earlier timber's file answered {other:?}"),
            }
        }
        assert_eq!(std::fs::read(&away).unwrap(), b"no key");
        assert_eq!(std::fs::read_link(&file).unwrap(), away);
        assert!(!weir_sign::public_key_path(&file).exists());
    }

    #[test]
    fn a_host_that_signs_with_a_key_services_key_makes_and_registers_none() {
        let at = tempfile::TempDir::new().unwrap();
        let (host, file) = host(at.path());
        std::fs::create_dir_all(host.config.parent().unwrap()).unwrap();
        let arn = "arn:aws:kms:eu-west-1:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";
        std::fs::write(&host.config, format!("[signing]\nkms = \"{arn}\"\n")).unwrap();
        assert_eq!(host.own_key().unwrap(), None);
        assert!(!file.parent().unwrap().exists(), "a key was made");

        // Requirement: timber init says where no yes counts for good
        let line = not_for_good(&host).expect("such a key signs no head");
        for json in [false, true] {
            let mut out = Vec::new();
            let computer = Computer {
                key: &mut || computers_key(&host),
                warning: warning(&host),
            };
            let code = answer(
                &args(Some("a"), None, json),
                &FakeDomainLedger::new(),
                &soft_keys(),
                &mut || None,
                computer,
                &|_, _| Ok(()),
                &mut out,
            );
            let printed = String::from_utf8(out).unwrap();
            assert_eq!(code, 0, "{printed}");
            if json {
                let printed: Value = serde_json::from_str(&printed).unwrap();
                assert_eq!(printed["warnings"], serde_json::json!([line]));
            } else {
                assert!(printed.contains(&format!("warning: {line}\n")), "{printed}");
            }
        }
        crate::profiles::domain::tests::attach(&host.accounts().unwrap());
        assert_eq!(not_for_good(&host), None);
    }

    // Requirement: A ledger without the computer's key says what to do

    /// A ledger that begins without the computer's key says why, what that
    /// leaves undone and the command that adds it, and a second key that is
    /// refused too hides none of it.
    #[test]
    fn a_ledger_that_begins_without_the_computers_key_says_what_to_do() {
        let locked = || SeamError::unreadable(&LocalLedger::source(), "the key store", None);
        for second in [None, Some("silent")] {
            for json in [false, true] {
                let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
                keys.add(
                    "silent",
                    SoftKey::new(SoftType::EcdsaSk, 3).silent("no touch came"),
                );
                let computer = Computer {
                    key: &mut || Err(locked()),
                    warning: None,
                };
                let mut out = Vec::new();
                let code = answer(
                    &args(Some("a"), second, json),
                    &ledger,
                    &keys,
                    &mut || None,
                    computer,
                    &|_, _| Ok(()),
                    &mut out,
                );
                let printed = String::from_utf8(out).unwrap();
                assert_ne!(code, 0, "{printed}");
                assert_eq!(ledger.held().len(), 1);
                for words in [
                    "did not add this computer's own key",
                    "not for good",
                    "run timber init --key <file> again",
                ] {
                    assert!(printed.contains(words), "{words}: {printed}");
                }
                if !json {
                    let said = printed.matches(&locked().to_string()).count();
                    assert_eq!(said, 1, "{printed}");
                }
            }
        }
    }

    #[test]
    fn a_host_attached_to_an_account_registers_no_key() {
        let at = tempfile::TempDir::new().unwrap();
        let (host, file) = host(at.path());
        crate::profiles::domain::tests::attach(&host.accounts().unwrap());
        assert_eq!(computers_key(&host).unwrap(), None);
        assert!(!file.parent().unwrap().exists(), "a key was made");
    }

    // Requirement: timber init says that an attached host's key is left out

    /// What `timber init --key a` prints on `host`, and its exit.
    fn on(host: &Host, json: bool) -> (i32, String) {
        let mut out = Vec::new();
        let computer = Computer {
            key: &mut || computers_key(host),
            warning: warning(host),
        };
        let code = answer(
            &args(Some("a"), None, json),
            &FakeDomainLedger::new(),
            &soft_keys(),
            &mut || None,
            computer,
            &|_, _| Ok(()),
            &mut out,
        );
        (code, String::from_utf8(out).unwrap())
    }

    #[test]
    fn attached_host_says_in_one_line_that_its_key_is_left_out_and_why() {
        let at = tempfile::TempDir::new().unwrap();
        let (host, _) = host(at.path());
        crate::profiles::domain::tests::attach(&host.accounts().unwrap());
        let (code, printed) = on(&host, false);
        assert_eq!(code, 0, "{printed}");
        let line = |line: &&str| line.contains("froze");
        let lines: Vec<&str> = printed.lines().filter(line).collect();
        assert_eq!(lines, [format!("warning: {ATTACHED}")]);
        assert!(!printed.contains("machine "), "{printed}");
        let (code, printed) = on(&host, true);
        assert_eq!(code, 0, "{printed}");
        let printed: Value = serde_json::from_str(&printed).unwrap();
        assert_eq!(printed["warnings"], serde_json::json!([ATTACHED]));
    }

    #[test]
    fn attached_hosts_line_is_said_on_no_other_host() {
        let at = tempfile::TempDir::new().unwrap();
        let (host, _) = host(at.path());
        for json in [false, true] {
            let (code, printed) = on(&host, json);
            assert_eq!(code, 0, "{printed}");
            assert!(!printed.contains("froze"), "{printed}");
        }
    }

    #[test]
    fn init_prints_the_computers_key_with_its_entry() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let computer = SoftKey::new(SoftType::Plain, 5);
        let mut own = || {
            Ok(Some(ComputersKey {
                name: "delta".into(),
                key: computer.line(),
            }))
        };
        let mut run = || {
            let (asked, mut out) = (args(Some("a"), None, false), Vec::new());
            let keep = |_: &Path, _: Said| Ok(());
            let code = answer(
                &asked,
                &ledger,
                &keys,
                &mut || None,
                Computer {
                    key: &mut own,
                    warning: None,
                },
                &keep,
                &mut out,
            );
            assert_eq!(code, 0);
            String::from_utf8(out).unwrap()
        };
        let print = fingerprint(&computer.line());
        let line = format!("machine delta\n  ssh-ed25519  {print}  entry 2\n");
        let printed = run();
        assert!(printed.contains(&line), "{printed}");
        let again = run();
        assert!(!again.contains("machine delta"), "{again}");
        assert_eq!(ledger.held().len(), 2);
    }

    // Requirement: timber init keeps which key signs on this computer

    /// Each `--key` that the core took is kept with its name, one that it
    /// refused is not, and what could not be kept leaves the domain made and
    /// is said.
    #[test]
    fn init_keeps_the_key_it_took_and_no_other() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let kept = std::cell::RefCell::new(Vec::new());
        let keep = |file: &Path, said: Said| {
            let name = said.name.map(str::to_string);
            kept.borrow_mut().push((file.to_path_buf(), name));
            Ok(())
        };
        let ran = |key: &str, name: Option<&str>, keep: Keep| {
            let asked = DomainArgs {
                name: name.map(str::to_string),
                ..args(Some(key), None, false)
            };
            let mut out = Vec::new();
            let code = answer(
                &asked,
                &ledger,
                &keys,
                &mut || None,
                nameless(),
                keep,
                &mut out,
            );
            (code, String::from_utf8(out).unwrap())
        };
        let (code, printed) = ran("a", Some("two\nlines"), &keep);
        assert_eq!(code, render::REFUSED, "{printed}");
        assert_eq!(ledger.held().len(), 0, "a bad name made a domain");
        assert_eq!(ran("a", Some("the blue key"), &keep).0, 0);
        assert_eq!(ran("b", None, &keep).0, render::REFUSED);
        assert_eq!(
            *kept.borrow(),
            [(PathBuf::from("a"), Some("the blue key".to_string()))]
        );
        let full = |_: &Path, _: Said| {
            Err(SeamError::unreadable(
                &LocalLedger::source(),
                "the file",
                Some("the disk is full".into()),
            ))
        };
        let (code, printed) = ran("a", None, &full);
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(printed.contains("domain local "), "{printed}");
        assert!(printed.contains("the disk is full"), "{printed}");
    }

    /// The program that gives the passphrase is said beside the key, and an
    /// empty one parses, which ends the one that was kept.
    #[test]
    fn init_hands_on_the_program_that_gives_the_passphrase() {
        for (program, handed) in [("/bin/gives", "/bin/gives"), ("", "")] {
            let words = ["timber", "init", "--key", "a", "--askpass", program];
            let Command::Init(parsed) = Cli::try_parse_from(words).unwrap().command else {
                panic!("timber init parsed as another command");
            };
            let asked = DomainArgs {
                askpass: parsed.domain.askpass,
                ..args(Some("a"), None, false)
            };
            let kept = std::cell::RefCell::new(None);
            let keep = |_: &Path, said: Said| {
                *kept.borrow_mut() = said.askpass.map(Path::to_path_buf);
                Ok(())
            };
            let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
            let mut out = Vec::new();
            let code = answer(
                &asked,
                &ledger,
                &keys,
                &mut || None,
                nameless(),
                &keep,
                &mut out,
            );
            assert_eq!(code, 0, "{}", String::from_utf8_lossy(&out));
            assert_eq!(*kept.borrow(), Some(PathBuf::from(handed)));
        }
    }

    // Requirement: timber init warns while one key signs as an owner

    #[test]
    fn init_warns_while_one_key_signs_and_not_once_two_do() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let (code, one) = ran(&ledger, &keys, &args(Some("a"), None, false), None);
        assert_eq!(code, 0, "{one}");
        assert!(one.contains("warning: one key signs as an owner"), "{one}");
        assert!(one.contains("timber init --second-key"), "{one}");
        let (code, two) = ran(&ledger, &keys, &args(Some("a"), None, false), Some("b"));
        assert_eq!(code, 0, "{two}");
        assert!(!two.contains("warning"), "{two}");
        assert!(two.contains("entry 2"), "{two}");
    }

    // Requirement: timber init asks for the second key on a terminal

    #[test]
    fn with_no_terminal_init_asks_nothing_and_warns() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let mut input = io::Cursor::new(b"b\n".to_vec());
        let (mut error, mut out) = (Vec::new(), Vec::new());
        let mut ask = || asked(false, &mut input, &mut error, None);
        let code = answer(
            &args(Some("a"), None, false),
            &ledger,
            &keys,
            &mut ask,
            nameless(),
            &|_, _| Ok(()),
            &mut out,
        );
        let printed = String::from_utf8(out).unwrap();
        assert_eq!(code, 0, "{printed}");
        assert_eq!(error, b"", "init asked with no terminal");
        assert_eq!(input.position(), 0, "init read an answer with no terminal");
        assert_eq!(ledger.held().len(), 1);
        assert!(
            printed.contains("warning: one key signs as an owner"),
            "{printed}"
        );
    }

    #[test]
    fn on_a_terminal_init_asks_on_standard_error_and_registers_the_answer() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let mut input = io::Cursor::new(b"b\n".to_vec());
        let (mut error, mut out) = (Vec::new(), Vec::new());
        let mut ask = || asked(true, &mut input, &mut error, None);
        let code = answer(
            &args(Some("a"), None, false),
            &ledger,
            &keys,
            &mut ask,
            nameless(),
            &|_, _| Ok(()),
            &mut out,
        );
        let printed = String::from_utf8(out).unwrap();
        assert_eq!(code, 0, "{printed}");
        assert_eq!(
            String::from_utf8(error).unwrap(),
            "the file of your second key, or nothing to add it later: "
        );
        assert_eq!(ledger.held().len(), 2);
        assert!(!printed.contains("warning"), "{printed}");
        assert!(!printed.contains("the file of your second"), "{printed}");
    }

    // Requirement: timber init answers as JSON on request

    #[test]
    fn init_answers_one_document_naming_the_domain_its_keys_and_what_it_wrote() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let (code, printed) = ran(&ledger, &keys, &args(Some("a"), Some("b"), true), None);
        assert_eq!(code, 0, "{printed}");
        let document: Value = serde_json::from_str(&printed).unwrap();
        let value = &document["value"];
        let held = ledger.held();
        assert_eq!(document["answer"], "ok");
        assert_eq!(value["domain"]["digest"], held[0].leaf.as_str());
        assert_eq!(value["domain"]["owner"], held[0].leaf.as_str());
        let keys_listed = value["domain"]["keys"].as_array().unwrap();
        assert_eq!(keys_listed.len(), 2);
        for (listed, (soft, entry)) in keys_listed.iter().zip([
            (SoftKey::new(SoftType::Plain, 1), 1),
            (SoftKey::new(SoftType::Plain, 2), 2),
        ]) {
            assert_eq!(listed["key"], soft.line().as_str());
            assert_eq!(
                listed["fingerprint"],
                weir_sign::fingerprint(&soft.public_key())
            );
            assert_eq!(listed["entry"], entry);
        }
        let written: Vec<u64> = value["written"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["number"].as_u64().unwrap())
            .collect();
        assert_eq!(written, [1, 2]);
        assert_eq!(value["warning"], Value::Null);
    }

    // Requirement: Each command calls the one core and renders its answer

    #[test]
    fn the_printed_json_is_the_cores_answer_value_for_value() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let (_, printed) = ran(&ledger, &keys, &args(Some("a"), Some("b"), true), None);
        let printed: Value = serde_json::from_str(&printed).unwrap();
        let (again, same_keys) = (FakeDomainLedger::new(), soft_keys());
        // The command signs at `utc(now())`, which the library's clock
        // reads as MOMENT in a unit test: the core's run signs at that
        // same moment, so the two first entries are one.
        let at = utc(crate::commands::MOMENT);
        assert_eq!(at, utc(now()));
        let core = init(
            &again,
            &same_keys,
            &mut || None,
            &mut || Ok(None),
            &InitAsk {
                key: Some(Key::at("a")),
                second_key: Some(Key::at("b")),
                at,
            },
        );
        assert_eq!(printed, answer_json(&core));
    }

    #[test]
    fn a_refusal_exits_by_its_answer_and_one_after_an_entry_names_the_domain() {
        let (ledger, keys) = (FakeDomainLedger::new(), soft_keys());
        let (code, printed) = ran(&ledger, &keys, &args(None, None, false), None);
        assert_eq!(code, render::REFUSED, "{printed}");
        assert!(printed.contains("--key"), "{printed}");

        keys.add(
            "b",
            SoftKey::new(SoftType::EcdsaSk, 2).silent("no touch came"),
        );
        let (code, printed) = ran(&ledger, &keys, &args(Some("a"), Some("b"), false), None);
        assert_eq!(code, render::REFUSED, "{printed}");
        let digest = ledger.held()[0].leaf.to_string();
        assert!(
            printed.contains(&format!("domain local {digest}")),
            "{printed}"
        );
        assert!(printed.contains("no touch came"), "{printed}");
        assert!(
            printed.contains("warning: one key signs as an owner"),
            "{printed}"
        );
        assert_eq!(ledger.held().len(), 1);
        assert!(matches!(ledger.held()[0].event, KeyEvent::First { .. }));

        let ledger = FakeDomainLedger::new();
        ledger.holds(KeyEvent::Unmapped {
            name: "v1.MachineKeyRegistered".into(),
        });
        let (code, printed) = ran(&ledger, &keys, &args(None, None, false), None);
        assert_eq!(code, render::UNREADABLE, "{printed}");
        assert!(printed.contains("entry 1"), "{printed}");
    }

    // Requirement: A first entry that does not count leaves the ledger unreadable

    #[test]
    fn a_first_entry_signed_over_other_fields_is_unreadable_naming_entry_1_and_its_signature() {
        let ledger = FakeDomainLedger::new();
        let (key, other) = (
            SoftKey::new(SoftType::Plain, 1),
            SoftKey::new(SoftType::Plain, 2),
        );
        let at = utc(now());
        let over_other = timber_core::domain::domain_made(&other.line(), &at);
        ledger.holds(KeyEvent::First {
            key: key.line(),
            signature: Sshsig::new(
                key.sign(timber_core::domain::NAMESPACE, &over_other)
                    .unwrap(),
            ),
            at,
        });
        let held = ledger.held();
        let keys = soft_keys();
        for json in [false, true] {
            let (code, printed) = ran(&ledger, &keys, &args(Some("a"), Some("b"), json), None);
            assert_eq!(code, render::UNREADABLE, "{printed}");
            assert!(printed.contains("entry 1"), "{printed}");
            assert!(printed.contains("signature"), "{printed}");
        }
        assert_eq!(ledger.held(), held, "the run wrote the ledger");
        assert_eq!(keys.asked(), [], "a key was asked to sign");
    }

    // Requirement: The ledger holds no secret

    /// `test` run with the resident kit's state folder on the kit's
    /// blocking pool, where `ledger_local` runs its own runtime.
    fn in_kit<T: Send + 'static>(test: impl FnOnce(PathBuf) -> T + Send + 'static) -> T {
        weir_resident::kit::run(weir_resident::kit::Setup::default(), |kit| async move {
            let state = kit.state().to_path_buf();
            tokio::task::spawn_blocking(move || test(state))
                .await
                .expect("the test ran")
        })
    }

    /// Every file under `folder`, by its path, with its bytes.
    fn files_under(folder: &Path, found: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files_under(&path, found);
            } else {
                found.push((path.clone(), std::fs::read(&path).unwrap()));
            }
        }
    }

    #[test]
    fn the_entries_init_writes_into_ledger_local_hold_no_byte_of_a_keys_file_but_its_public_half() {
        in_kit(|state| {
            let files = tempfile::TempDir::new().unwrap();
            let keys = SoftKeys::new();
            let mut halves = Vec::new();
            for (name, soft) in [
                ("a", SoftKey::new(SoftType::Plain, 1)),
                ("b", SoftKey::new(SoftType::Plain, 2)),
            ] {
                let file = files.path().join(name);
                let secret = format!("the private half of {name}, which ssh-keygen alone reads");
                std::fs::write(
                    &file,
                    format!(
                        "-----BEGIN OPENSSH PRIVATE KEY-----\n{secret}\n-----END OPENSSH PRIVATE KEY-----\n"
                    ),
                )
                .unwrap();
                std::fs::write(
                    weir_sign::public_key_path(&file),
                    format!("{}\n", soft.line()),
                )
                .unwrap();
                keys.add(&file, soft.clone());
                halves.push((secret, soft.line()));
            }
            let (a, b) = (files.path().join("a"), files.path().join("b"));
            let ledger = LocalLedger::at(&folders(&state));
            let mut out = Vec::new();
            let code = answer(
                &args(a.to_str(), b.to_str(), false),
                &ledger,
                &keys,
                &mut || None,
                nameless(),
                &|_, _| Ok(()),
                &mut out,
            );
            assert_eq!(code, 0, "{}", String::from_utf8_lossy(&out));
            drop(ledger);

            let entries = LocalLedger::at(&folders(&state)).entries().unwrap();
            let signed = |signature: &Sshsig| {
                assert!(
                    signature
                        .as_str()
                        .starts_with("-----BEGIN SSH SIGNATURE-----"),
                    "{signature:?}"
                );
            };
            let [first, second] = entries.as_slice() else {
                panic!("ledger_local holds {entries:?}");
            };
            let KeyEvent::First { key, signature, .. } = &first.event else {
                panic!("the first entry is {:?}", first.event);
            };
            assert_eq!(key, &halves[0].1);
            signed(signature);
            let KeyEvent::Later {
                key,
                signature,
                possession,
                ..
            } = &second.event
            else {
                panic!("the second entry is {:?}", second.event);
            };
            assert_eq!(key, &halves[1].1);
            signed(signature);
            signed(possession);

            let mut stored = Vec::new();
            files_under(&state.join("ledger/host/stores/ledger_local"), &mut stored);
            let holds = |bytes: &[u8], words: &str| {
                bytes
                    .windows(words.len())
                    .any(|window| window == words.as_bytes())
            };
            for (_, public) in &halves {
                assert!(
                    stored
                        .iter()
                        .any(|(_, bytes)| holds(bytes, public.as_str())),
                    "no file of ledger_local holds the public half {public}"
                );
            }
            for (secret, _) in &halves {
                for (path, bytes) in &stored {
                    assert!(
                        !holds(bytes, secret),
                        "{} holds a byte of a private half",
                        path.display()
                    );
                }
                for entry in &entries {
                    let text = serde_json::to_string(&entry.event).unwrap();
                    assert!(!text.contains(secret.as_str()), "{text}");
                    assert!(!text.contains("PRIVATE KEY"), "{text}");
                }
            }
        });
    }

    // Requirement: Init takes no repository and no drive

    #[test]
    fn init_takes_its_keys_and_json_and_binds_nothing_of_a_repository() {
        let cli = Cli::try_parse_from([
            "timber",
            "init",
            "--key",
            "a",
            "--second-key",
            "b",
            "--json",
        ])
        .unwrap();
        let Command::Init(parsed) = &cli.command else {
            panic!("init parsed as {:?}", cli.command);
        };
        assert_eq!(parsed.domain.key.as_deref(), Some(Path::new("a")));
        assert_eq!(parsed.domain.second_key.as_deref(), Some(Path::new("b")));
        assert!(parsed.makes_domain());
        assert!(parsed.setup.json);
        assert_eq!(cli.command.drive(), None);
        for other in [["--drive", "d1"], ["--branch", "main"]] {
            let line = ["timber", "init", "--key", "a"].into_iter().chain(other);
            assert!(Cli::try_parse_from(line).is_err(), "{other:?}");
        }
        let nowhere = Path::new("/nowhere/that/is/no/repository");
        match cli.command.binding(nowhere) {
            Err(SeamError::Absent(absent)) => {
                assert!(absent.what.contains("init"), "{absent:?}");
            }
            other => panic!("init was bound: {:?}", other.map(|_| ())),
        }
    }

    /// With no key named, `init` is the setup of the installations.
    #[test]
    fn init_that_names_no_key_makes_no_domain() {
        for line in [
            vec!["timber", "init"],
            vec!["timber", "init", "--drive", "d1", "--json"],
            vec!["timber", "init", "actions"],
        ] {
            let cli = Cli::try_parse_from(line.clone()).unwrap();
            let Command::Init(parsed) = &cli.command else {
                panic!("init parsed as {:?}", cli.command);
            };
            assert!(!parsed.makes_domain(), "{line:?}");
        }
    }

    #[test]
    fn an_answer_names_the_second_keys_file_or_none() {
        let home = Path::new("/home/owner");
        assert_eq!(file_of("", Some(home)), None);
        assert_eq!(
            file_of("~/.ssh/id_ed25519_sk_2", Some(home)),
            Some(home.join(".ssh/id_ed25519_sk_2"))
        );
        assert_eq!(
            file_of("/keys/b", Some(home)),
            Some(PathBuf::from("/keys/b"))
        );
        assert_eq!(file_of("~/b", None), Some(PathBuf::from("~/b")));
    }
}
