//! A machine of a person's move, over real profiles: a clone of a scratch
//! repository, bound to an OCI layout and a plain branch landing in a
//! folder of its own, its drive's store and its host's own ledger in a
//! state folder; each command asked through `timber_command::run` over a binding
//! of its own, as the binary makes one.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use clap::Parser;
use serde_json::Value;
use ssh_key::{LineEnding, PrivateKey};
use timber_command::bindings::{self, For};
use timber_command::profiles::domain::events::v1;
use timber_command::profiles::domain::{open, LocalLedger};
use timber_command::profiles::store::layout::Layout;
use timber_command::{run, Binding, Cli};
use timber_core::domain::origin;
use timber_seams::domain::Ledger;
use timber_seams::keys::Place;
use timber_seams::{Digest, SeamResult};
use weir_resident::kit::cloud::HOST;
use weir_resident::store::Folders;
use weir_resident::tasks::Tasks;

use crate::person::{Person, Signs};
use crate::scratch::Repo;

/// A clone, its layout, bindings file and home under a directory of its
/// own, the state directory that holds its drive's store and its host's
/// ledger, and the keys that its host's owner signs with.
pub struct Machine {
    pub repo: Repo,
    pub dir: PathBuf,
    state: PathBuf,
    owner: Signs,
}

impl Machine {
    /// `repo`, bound to a layout made empty in `dir`, a plain branch
    /// landing on `origin`, and, where `signing` gives them, a signer's
    /// name and its host key; its stores in the state directory `state`,
    /// which is its data directory too, whose ledger `owner` owns.
    pub fn new(
        repo: Repo,
        dir: PathBuf,
        state: PathBuf,
        signing: Option<(&str, &PrivateKey)>,
        owner: &Person,
    ) -> Machine {
        let machine = Machine {
            repo,
            dir,
            state,
            owner: owner.signs_in(),
        };
        Layout::create(machine.layout()).unwrap();
        let signing = signing.map_or_else(String::new, |(signer, key)| {
            let file = machine.home().join(".config/timber/signing");
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            key.write_openssh_file(&file, LineEnding::LF).unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
            format!("\n[signing]\nsigner = \"{signer}\"\nkey = \"~/.config/timber/signing\"\n")
        });
        let file = machine.bindings_file();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            format!(
                "[store]\nlayout = {:?}\n\n[landing]\nbranch = {{ remote = \"origin\" }}\n{signing}",
                machine.layout().display().to_string()
            ),
        )
        .unwrap();
        machine
    }

    fn home(&self) -> PathBuf {
        self.dir.join("home")
    }

    pub fn layout(&self) -> PathBuf {
        self.dir.join("layout")
    }

    fn bindings_file(&self) -> PathBuf {
        bindings::path(Some(self.dir.join("config").as_os_str()), None).unwrap()
    }

    /// timber's own state folder.
    fn timber(&self) -> PathBuf {
        self.state.join("timber")
    }

    /// The host's own ledger.
    pub fn ledger(&self) -> LocalLedger {
        LocalLedger::under(Some(&self.state), &self.timber())
    }

    /// The machine's binding for `command`, its drive store the drive
    /// `local`'s store in its state directory, as the binary's is; the
    /// drive store holds the store from its first operation until the
    /// binding is dropped.
    pub fn bind(&self, command: For) -> SeamResult<Binding> {
        bindings::bind_in(
            &self.bindings_file(),
            Some(&self.home()),
            Some(self.state.as_os_str()),
            &self.repo.path,
            command,
            &timber_command::profiles::drive_store::drive::open::local(),
            &bindings::DriveStorePlace {
                state: self.timber(),
                accounts: None,
                job: None,
                start: std::sync::Arc::new(|| panic!("a test started a serving process")),
            },
        )
        .map(|binding| self.owner.over(binding))
    }

    /// `args` asked through `timber_command::run` over a binding made for
    /// `command` and let go after: the exit and what it printed.
    pub fn run(&self, command: For, args: &[&str]) -> (i32, String) {
        let binding = self.bind(command);
        let cli = Cli::try_parse_from(std::iter::once("timber").chain(args.iter().copied()))
            .expect("the arguments parse");
        let mut out = Vec::new();
        let code = run(&cli, &binding, &self.repo.path, &mut out);
        (code, String::from_utf8(out).unwrap())
    }

    /// `args` asked with `--json`, which exits 0: the answer's value.
    pub fn answer(&self, command: For, args: &[&str]) -> Value {
        let args: Vec<&str> = args.iter().copied().chain(["--json"]).collect();
        let (code, printed) = self.run(command, &args);
        assert_eq!(code, 0, "{args:?}: {printed}");
        let mut answer: Value = serde_json::from_str(&printed).unwrap();
        answer["value"].take()
    }

    /// `signed`, what a person signed, written into the machine's
    /// directory; its path.
    pub fn written(&self, signed: &Value) -> String {
        let digest = Digest::of(signed.to_string().as_bytes());
        let path = self.dir.join(format!("signed-{}.json", digest.hex()));
        fs::write(&path, signed.to_string()).unwrap();
        path.to_str().unwrap().to_string()
    }

    /// The move `args` asks, signed by `person` and recorded with
    /// `timber promote --signed`: the record's exit and what it printed.
    pub fn moved_by(&self, person: &Person, args: &[&str]) -> (i32, String) {
        let asked = self.answer(For::Promote, args);
        assert_eq!(asked["asked"], "move", "{asked}");
        let path = self.written(&person.yes(&asked));
        self.run(For::Promote, &["promote", "--signed", &path])
    }

    /// A head of the store that holds the act at `place` written into the
    /// host's own ledger, over the store's log up to the act, through
    /// weir's opening, its checkpoint signed by no key.
    pub fn writes_unsigned_head(&self, place: &Place) {
        let root = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
        let (store, drive, size) = (&place.store, &place.drive, place.number);
        let event: v1::HeadWritten = serde_json::from_value(serde_json::json!({
            "store": store,
            "drive": drive,
            "host": HOST,
            "size": size,
            "root": root,
            "checkpoint": format!(
                "{}\n{size}\n{root}\n\nno key signed it\n",
                origin(store, drive, HOST)
            ),
            "at": "2026-12-22T12:00:00Z",
        }))
        .unwrap();
        let before = self.ledger().entries().unwrap().len();
        tokio::runtime::Runtime::new().unwrap().block_on(async {
            let tasks = Tasks::new();
            let at = Folders {
                data: self.timber(),
                state: self.timber(),
            };
            let ledger = open::open(&at, tasks.tracker(), tasks.token().child_token())
                .await
                .unwrap();
            ledger.commit(vec![event.into()]).await.unwrap();
            ledger.shut().await.unwrap();
        });
        assert_eq!(self.ledger().entries().unwrap().len(), before + 1);
    }
}
