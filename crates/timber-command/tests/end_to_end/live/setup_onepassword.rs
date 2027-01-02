//! What timber's own `onepassword` definition makes, made at 1Password: in the
//! account that the host names in `env.TIMBER_TOOLS_SETUP_ONEPASSWORD` of its
//! `devenv.local.nix`, by the id that `op account list` gives, its
//! `account_uuid`. The runs are timber's own, so the `op` is the one on the
//! person's path, which 1Password's app lets in once they allow it.
//!
//! The test makes a vault of a name of its own with a mark, finds it among the
//! account's, reads its mark back, and makes a service account that reads it,
//! whose token then lists that vault alone. The vault is deleted at the end,
//! whatever the run answered. `op` deletes no service account, so the test
//! names it for the person to delete.
//!
//! Its account is a person's, so it runs by hand under
//! `check-setup-onepassword` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming the
//! setting and starting no `op`, on a host that names none.

use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::Value;
use tempfile::TempDir;
use timber_command::profiles::setup::making::programs::Programs;
use timber_command::profiles::setup::making::{Known, Maker, Of};
use timber_command::profiles::target::shipped;

use super::{seconds, the_setting};

/// The setting a host names the account by.
const SETTING: &str = "TIMBER_TOOLS_SETUP_ONEPASSWORD";

const MARK: &str = "made by timber init for timber/proof";

/// The person's own `op`, with no sign-in of the shell's.
fn op(args: &[&str]) -> Command {
    let mut command = Command::new("op");
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("OP_") {
            command.env_remove(&name);
        }
    }
    command.args(args).stdin(Stdio::null());
    command
}

fn printed(out: &Output) -> String {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The vault `id` of `account`, deleted as this drops, saying where it was not
/// and never panicking, since a drop runs while a failed run unwinds.
struct Vault {
    account: String,
    name: String,
    id: String,
}

impl Drop for Vault {
    fn drop(&mut self) {
        let args = ["vault", "delete", &self.id, "--account", &self.account];
        let not = match op(&args).output() {
            Ok(ran) if ran.status.success() => return,
            Ok(ran) => String::from_utf8_lossy(&ran.stderr).into_owned(),
            Err(e) => e.to_string(),
        };
        eprintln!("delete the vault {} yourself: {not}", self.name);
    }
}

#[test]
fn a_vault_and_a_service_account_that_reads_it_are_made() {
    let account = the_setting(
        SETTING,
        "the id of a 1Password account of yours, `account_uuid` in `op account list --format=json`",
    );
    let shipped = shipped().unwrap();
    let definition = shipped.iter().find(|it| it.name == "onepassword").unwrap();
    let of = Of::Place(definition, definition.making.place.as_ref().unwrap());
    let state = TempDir::new().unwrap();
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
    let programs = Programs::new(checkout, shipped.clone(), Some(state.path()));

    let accounts = programs.accounts(of, &Known::new(), None).unwrap();
    assert!(
        accounts.iter().any(|it| it.id == account),
        "{SETTING} names {account}, and op lists {accounts:?}"
    );
    let name = format!("timber-proof-{}", seconds());
    let sign_in = format!("timber proof {name}");
    let mut known = Known::from(
        [
            ("account", account.as_str()),
            ("place", &name),
            ("mark", MARK),
            ("sign_in_name", &sign_in),
        ]
        .map(|(name, value)| (name.to_string(), value.to_string())),
    );
    let id = programs.make_place(of, &known).unwrap();
    let vault = Vault {
        account,
        name,
        id: id.clone(),
    };
    known.insert("place_id".into(), id.clone());

    let listed = programs.list(of, &known).unwrap();
    let found: Vec<_> = listed.iter().filter(|it| it.name == vault.name).collect();
    assert_eq!(found.len(), 1, "{listed:?}");
    assert_eq!(found[0].id, id);
    assert_eq!(programs.mark(of, &known).unwrap(), MARK);

    println!("delete the service account {sign_in:?} yourself: op has no command that does");
    let made = programs.make_sign_in(of, &known).unwrap();
    let token = std::str::from_utf8(made["service_account_token"].secret()).unwrap();
    let reads = op(&["vault", "list", "--format=json"])
        .env("OP_SERVICE_ACCOUNT_TOKEN", token)
        .output()
        .unwrap();
    let reads: Value = serde_json::from_str(&printed(&reads)).unwrap();
    let reads: Vec<&str> = reads
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["id"].as_str().unwrap())
        .collect();
    assert_eq!(reads, [id.as_str()], "the token reads another vault");
}
