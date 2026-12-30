//! What timber's own `cloudflare_workers` definition makes, made at
//! Cloudflare: in the account that the host names in
//! `env.TIMBER_TOOLS_SETUP_CLOUDFLARE` of its `devenv.local.nix`, by its id.
//! The runs are timber's own, over the `cf` that npm fetches at the
//! definition's version, and the person allows timber's session in their
//! browser.
//!
//! In that session the test asks Cloudflare for the name of the permission
//! that the definition gives by its id, and fails before it makes a key where
//! `rights` does not begin with that name. It then makes a key, tries it,
//! deletes it and ends the session, whatever the run answered.
//!
//! Its account is a person's, so it runs by hand under
//! `check-setup-cloudflare` and in no gate task
//! (no-gate-check-needs-a-persons-sign-in), and it refuses to run, naming the
//! setting and starting no `cf`, on a host that names none.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;
use tempfile::TempDir;
use timber_command::profiles::setup::making::programs::Programs;
use timber_command::profiles::setup::making::{Known, Maker, Of};
use timber_command::profiles::target::shipped;

use super::{seconds, the_setting};

/// The setting a host names the account by.
const SETTING: &str = "TIMBER_TOOLS_SETUP_CLOUDFLARE";

const KEY: &str = "CLOUDFLARE_API_TOKEN";

/// The test's own `cf`, in timber's session, on one account.
struct Cf {
    program: PathBuf,
    folder: TempDir,
    account: String,
    /// The name of timber's session.
    session: String,
}

impl Cf {
    /// `cf` fetched at `version`, as timber fetches its own.
    fn fetched(version: &str, account: &str, session: &str) -> Cf {
        let folder = TempDir::new().unwrap();
        let ran = Command::new("npm")
            .args(["install", "--ignore-scripts", "--no-audit", "--no-fund"])
            .arg("--prefix")
            .arg(folder.path())
            .arg(format!("cf@{version}"))
            .current_dir(folder.path())
            .stdin(Stdio::null())
            .output()
            .expect("npm runs");
        assert!(
            ran.status.success(),
            "{}",
            String::from_utf8_lossy(&ran.stderr)
        );
        Cf {
            program: folder.path().join("node_modules/.bin/cf"),
            folder,
            account: account.into(),
            session: session.into(),
        }
    }

    /// What `cf` prints for `args`, or its words where it fails.
    fn run(&self, args: &[&str]) -> Result<String, String> {
        let mut command = Command::new(&self.program);
        for (name, _) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if ["CLOUDFLARE_", "CF_", "WRANGLER_"]
                .iter()
                .any(|it| text.starts_with(it))
            {
                command.env_remove(&name);
            }
        }
        let ran = command
            .args(args)
            .args(["--profile", &self.session])
            .env("CLOUDFLARE_ACCOUNT_ID", &self.account)
            .current_dir(self.folder.path())
            .stdin(Stdio::null())
            .output()
            .map_err(|e| e.to_string())?;
        match ran.status.success() {
            true => Ok(String::from_utf8_lossy(&ran.stdout).into_owned()),
            false => Err(String::from_utf8_lossy(&ran.stderr).into_owned()),
        }
    }

    /// The items that `cf` prints for `args`.
    fn items(&self, args: &[&str]) -> Result<Vec<Value>, String> {
        let printed = self.run(args)?;
        serde_json::from_str(&printed).map_err(|e| format!("{e}: {printed}"))
    }

    /// Each key of the account's by the name `name`, deleted.
    fn delete(&self, name: &str) -> Result<(), String> {
        let keys = self.items(&["accounts", "tokens", "list", "--per-page", "50"])?;
        let found: Vec<&str> = keys
            .iter()
            .filter(|key| key["name"] == name)
            .filter_map(|key| key["id"].as_str())
            .collect();
        if found.is_empty() {
            return Err("the account lists no key of that name".into());
        }
        for id in found {
            self.run(&["accounts", "tokens", "delete", id, "--force"])?;
        }
        Ok(())
    }
}

/// The key that the test makes, deleted as this drops, saying where it was
/// not and never panicking, since a drop runs while a failed run unwinds.
struct Made<'a> {
    cf: &'a Cf,
    name: String,
}

impl Drop for Made<'_> {
    fn drop(&mut self) {
        if let Err(not) = self.cf.delete(&self.name) {
            eprintln!("delete the key {:?} yourself: {not}", self.name);
        }
    }
}

#[test]
fn a_key_with_the_one_right_is_made_tried_and_deleted() {
    let account = the_setting(SETTING, "the id of a Cloudflare account of yours");
    let shipped = shipped().unwrap();
    let definition = shipped
        .iter()
        .find(|it| it.name == "cloudflare_workers")
        .unwrap();
    let (variable, key) = definition.making.keys.get_key_value(KEY).unwrap();
    let of = Of::Key(definition, variable, key);
    let state = TempDir::new().unwrap();
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Declared before the key, so its session ends after the key is deleted.
    let programs = Programs::new(checkout, shipped.clone(), Some(state.path()));
    let version = &definition.making.programs["cf"].version;
    let cf = Cf::fetched(version, &account, programs.session().unwrap());

    println!("your browser opens Cloudflare: allow it there");
    programs.open(of).unwrap();
    let accounts = programs.accounts(of, &Known::new(), None).unwrap();
    assert!(
        accounts.iter().any(|it| it.id == account),
        "{SETTING} names {account}, and Cloudflare lists {accounts:?}"
    );

    let create = &key.makes.as_ref().unwrap().create.run[0];
    let policies: Value = create
        .iter()
        .find_map(|arg| serde_json::from_str(arg).ok().filter(Value::is_array))
        .expect("the policies");
    let id = policies[0]["permission_groups"][0]["id"].as_str().unwrap();
    let groups = cf
        .items(&["accounts", "tokens", "permission-groups", "list"])
        .unwrap();
    let group = groups.iter().find(|it| it["id"] == id);
    let group = group.unwrap_or_else(|| panic!("Cloudflare knows no permission {id}"));
    let (group, rights) = (group["name"].as_str().unwrap(), &key.words.rights);
    assert!(
        rights.split(',').next() == Some(group),
        "Cloudflare names {id} {group:?}, and the definition's rights are {rights:?}"
    );

    let name = format!("timber proof {}", seconds());
    let known = Known::from(
        [("account", account.as_str()), ("key_name", &name)]
            .map(|(name, value)| (name.to_string(), value.to_string())),
    );
    let made = Made { cf: &cf, name };
    let value = programs.make_key(of, &known).unwrap();
    programs.try_key(of, &known, &value, true).unwrap();
    cf.delete(&made.name).unwrap();
    std::mem::forget(made);
    assert_eq!(programs.close(), Vec::<String>::new());
}
