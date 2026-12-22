//! The vaults of the setup in 1Password, through its `op` and the
//! operator's own sign-in: `op` finds and makes a vault, and makes the
//! service account that reads it, whose token `op` prints once. `op` has
//! no command that lists or deletes a service account, so each is named
//! for its vault and its place. `op` reads the operator's account from its
//! own `OP_ACCOUNT` where they have several.
//!
//! A vault's keys are never read or written here: they come through
//! SecretSpec alone
//! (a-key-on-the-machine-is-weirs-and-a-key-in-a-vault-comes-through-secretspec).
//! [`holds_item`](Vaults::holds_item) reads the titles of a vault's items
//! and no value.

use std::ffi::OsString;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use timber_seams::{Seam, SeamError, SeamResult, Source};
use zeroize::Zeroizing;

use super::{refused, Hidden, VaultId, VaultName, Vaults, TOKEN_VARIABLE};
use crate::profiles::run::Tool;

/// 1Password's command line, found on `PATH`.
const OP: &str = "op";

fn source() -> Source {
    Source::new(Seam::Host, "1Password")
}

/// 1Password through `op`.
pub struct OnePassword {
    op: Tool,
}

/// A vault as `op` prints it.
#[derive(Deserialize)]
struct Vault {
    id: String,
    name: String,
}

/// An item as `op item list` prints it, by its title.
#[derive(Deserialize)]
struct Item {
    title: String,
}

impl OnePassword {
    /// 1Password by the operator's own sign-in, `var` answering this
    /// process's variables; refused naming `OP_SERVICE_ACCOUNT_TOKEN`, and
    /// nothing of its value, where it is set, since `op` and SecretSpec
    /// would then act as that account, which can make no account.
    pub fn of(var: impl Fn(&str) -> Option<OsString>) -> SeamResult<OnePassword> {
        if var(TOKEN_VARIABLE).is_some_and(|value| !value.is_empty()) {
            return Err(refused(
                &source(),
                format!(
                    "{TOKEN_VARIABLE} is set, so 1Password would act as that service account, which can make no vault and no account: unset it and run timber init by your own sign-in"
                ),
            ));
        }
        Ok(OnePassword {
            op: Tool::new(OP, source()),
        })
    }

    /// What `op` printed for `args`, read as `T`.
    fn read<T: DeserializeOwned>(&self, args: &[&str]) -> SeamResult<T> {
        let ran = self.op.output(None, args, &[], &[], &[0])?;
        serde_json::from_slice(&ran.stdout).map_err(|e| {
            self.op.unreadable(
                args,
                format!("it did not print the JSON timber reads there: {e}"),
            )
        })
    }
}

impl Vaults for OnePassword {
    fn find(&self, vault: &VaultName) -> SeamResult<Option<VaultId>> {
        let listed: Vec<Vault> = self.read(&["vault", "list", "--format", "json"])?;
        let mut named = listed.into_iter().filter(|v| v.name == vault.as_str());
        let found = named.next();
        if named.next().is_some() {
            return Err(refused(
                &source(),
                format!(
                    "1Password holds more than one vault named {vault}: rename or delete each but the installation's own"
                ),
            ));
        }
        Ok(found.map(|v| VaultId(v.id)))
    }

    fn make(&self, vault: &VaultName) -> SeamResult<VaultId> {
        let made: Vault = self.read(&["vault", "create", vault.as_str(), "--format", "json"])?;
        Ok(VaultId(made.id))
    }

    fn holds_item(&self, vault: &VaultId, title: &str) -> SeamResult<bool> {
        let items: Vec<Item> =
            self.read(&["item", "list", "--vault", &vault.0, "--format", "json"])?;
        Ok(items.iter().any(|item| item.title == title))
    }

    fn make_reader(&self, vault: &VaultId, account: &str) -> SeamResult<Hidden> {
        let grant = format!("{}:read_items", vault.0);
        let args = [
            "service-account",
            "create",
            account,
            "--vault",
            &grant,
            "--raw",
        ];
        let ran = self.op.output(None, &args, &[], &[], &[0])?;
        let printed = Zeroizing::new(ran.stdout);
        let token = printed.trim_ascii();
        if token.is_empty() {
            return Err(SeamError::unreadable(
                &source(),
                format!("the token of the service account {account}"),
                Some("op made the account and printed no token: delete the account".into()),
            ));
        }
        Ok(Hidden::new(token.to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use timber_seams::{ComponentName, InstallationName, RepositoryName};

    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::Ran;

    fn live() -> VaultName {
        VaultName::of(
            &RepositoryName {
                owner: "acme".into(),
                name: "shop".into(),
            },
            Some(&ComponentName::new("site")),
            &InstallationName::new("live"),
        )
        .unwrap()
    }

    fn signed_in() -> OnePassword {
        OnePassword::of(|_| None).unwrap()
    }

    fn printing(printed: &'static str) -> StandIn {
        StandIn::new(OP, move |_| Ok(Ran::exited(0, printed, "")))
    }

    #[test]
    fn a_vault_is_found_by_its_exact_title() {
        let op = printing(
            r#"[{"id":"v1","name":"acme.shop.site.live2"},{"id":"v2","name":"acme.shop.site.live","content_version":3},{"id":"v3","name":"Private"}]"#,
        );
        assert_eq!(signed_in().find(&live()), Ok(Some(VaultId("v2".into()))));
        assert_eq!(
            op.calls()[0].args_text(),
            ["vault", "list", "--format", "json"]
        );
        drop(op);
        let _op = printing(r#"[{"id":"v1","name":"Acme.Shop.site.live"}]"#);
        assert_eq!(signed_in().find(&live()), Ok(None));
    }

    #[test]
    fn a_vault_is_made_by_its_name() {
        let op = printing(r#"{"id":"v9","name":"acme.shop.site.live","type":"USER_CREATED"}"#);
        assert_eq!(signed_in().make(&live()), Ok(VaultId("v9".into())));
        assert_eq!(
            op.calls()[0].args_text(),
            ["vault", "create", "acme.shop.site.live", "--format", "json"]
        );
    }

    #[test]
    fn two_vaults_of_one_name_are_refused() {
        let _op = printing(
            r#"[{"id":"v1","name":"acme.shop.site.live"},{"id":"v2","name":"acme.shop.site.live"}]"#,
        );
        let Err(SeamError::Refused(r)) = signed_in().find(&live()) else {
            panic!("two vaults of a name were answered")
        };
        assert!(r.said.unwrap().contains("acme.shop.site.live"));
    }

    #[test]
    fn the_reader_reads_the_items_of_its_vault_alone() {
        let op = printing("ops_eyJzaWdu\n");
        let token = signed_in()
            .make_reader(&VaultId("v2".into()), "acme.shop.site.live github")
            .unwrap();
        assert_eq!(token.secret(), b"ops_eyJzaWdu");
        assert_eq!(
            op.calls()[0].args_text(),
            [
                "service-account",
                "create",
                "acme.shop.site.live github",
                "--vault",
                "v2:read_items",
                "--raw"
            ]
        );
        drop(op);
        let _op = printing("\n");
        assert!(matches!(
            signed_in().make_reader(&VaultId("v2".into()), "a"),
            Err(SeamError::Unreadable(_))
        ));
    }

    #[test]
    fn an_item_is_found_by_its_title_and_no_value_is_read() {
        let op = printing(r#"[{"id":"i1","title":"secretspec/timber/default/A"}]"#);
        let (op_password, vault) = (signed_in(), VaultId("v2".into()));
        assert_eq!(
            op_password.holds_item(&vault, "secretspec/timber/default/A"),
            Ok(true)
        );
        assert_eq!(
            op_password.holds_item(&vault, "secretspec/timber/default/B"),
            Ok(false)
        );
        assert_eq!(
            op.calls()[0].args_text(),
            ["item", "list", "--vault", "v2", "--format", "json"]
        );
    }

    #[test]
    fn an_operator_not_signed_in_is_told_in_ops_words() {
        let _op = StandIn::new(OP, |_| {
            Ok(Ran::exited(
                1,
                "",
                "[ERROR] 2026/12/21 10:00:00 No accounts configured for use with 1Password CLI.\n",
            ))
        });
        let Err(SeamError::Unreadable(u)) = signed_in().find(&live()) else {
            panic!("a vault was answered with no sign-in")
        };
        assert_eq!(
            u.said.as_deref(),
            Some("[ERROR] 2026/12/21 10:00:00 No accounts configured for use with 1Password CLI.")
        );
    }

    #[test]
    fn a_service_accounts_token_in_the_process_is_refused_by_name() {
        let answer =
            OnePassword::of(|name| (name == TOKEN_VARIABLE).then(|| "ops_the_value".into()));
        let Err(SeamError::Refused(r)) = answer.map(drop) else {
            panic!("a service account's sign-in was taken")
        };
        let said = r.said.unwrap();
        assert!(said.contains("OP_SERVICE_ACCOUNT_TOKEN"), "{said}");
        assert!(!said.contains("ops_the_value"), "{said}");
    }
}
