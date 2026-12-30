//! timber's own `onepassword` adapter, a definition that deploys nothing: its
//! `place` makes a vault for an installation's keys and a service account that
//! reads that vault alone, through 1Password's own `op`, as `timber init` sets
//! the installation up. The address of an installation's keys picks it, and no
//! `target` does (timbers-setup-makes-each-installations-github-environment, <!-- boom: allow environment -->
//! timber-meets-each-system-through-an-adapter).

use timber_seams::{Installation, TargetPlace};

use super::table::Table;

/// The adapter's name.
pub const NAME: &str = "onepassword";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("onepassword.toml");

/// None: it deploys nothing.
pub fn place(_: &Installation, _: &Table) -> Option<TargetPlace> {
    None
}

#[cfg(test)]
mod tests {
    use super::super::definition::Definition;
    use super::super::making::{taking, Consent};
    use super::*;
    use crate::profiles::run::{Call, Ran};
    use crate::profiles::setup::making::tests::Bench;
    use crate::profiles::setup::making::{Known, Maker as _, Of};
    use crate::profiles::target::shipped;

    const TOKEN: &str = "ops_the_token";

    fn definition() -> Definition {
        let mut shipped = shipped().unwrap().into_iter();
        shipped.find(|it| it.name == NAME).expect("timber ships it")
    }

    fn known() -> Known {
        let known = [
            ("place", "acme-site-live"),
            ("place_id", "v1"),
            ("account", "A2"),
            ("mark", "made by timber init for acme/shop"),
            ("sign_in_name", "timber acme/shop site/live on delta"),
        ];
        let known = known.map(|(name, value)| (name.to_string(), value.to_string()));
        Known::from(known)
    }

    fn op(call: &Call) -> Ran {
        let printed = match call.args_text().join(" ") {
            args if args.starts_with("--version") => "2.34.0\n".to_string(),
            args if args.starts_with("account list") => {
                r#"[{"url":"acme.1password.com","account_uuid":"A2","email":"a@example.com"}]"#
                    .into()
            }
            args if args.starts_with("vault list") => {
                r#"[{"id":"v1","name":"acme-site-live","items":3}]"#.into()
            }
            args if args.starts_with("item list") => {
                r#"[{"id":"i1","title":"secretspec/timber/default/KEY","category":"SECURE_NOTE"}]"#
                    .into()
            }
            args if args.starts_with("vault get") => {
                r#"{"id":"v1","description":"made by timber init for acme/shop"}"#.into()
            }
            args if args.starts_with("vault create") => r#"{"id":"v1"}"#.into(),
            args if args.starts_with("service-account create") => format!("{TOKEN}\n"),
            args => panic!("op was given {args}"),
        };
        Ran::exited(0, printed, "")
    }

    #[test]
    fn the_shipped_definition_reads() {
        let definition = definition();
        assert_eq!(definition.origin, "timber's own onepassword");
        assert!(!definition.deploys());
        let program = &definition.making.programs["op"];
        assert_eq!((program.version.as_str(), program.by_npm), ("2.*", false));
        let place = definition.making.place.as_ref().unwrap();
        assert_eq!(place.consent, Consent::Fingerprint);
        assert_eq!(
            place.opened("A2", "acme-site-live"),
            "onepassword://A2@acme-site-live"
        );
        let definitions = [definition.clone()];
        for (address, account) in [
            ("onepassword+token://acme-site-live", None),
            ("onepassword://acme-site-live", None),
            ("onepassword://A2@acme-site-live", Some("A2")),
        ] {
            let (_, _, taken) = taking(&definitions, address).expect(address);
            assert_eq!(taken.place, "acme-site-live");
            assert_eq!(taken.account.as_deref(), account);
        }
    }

    /// Every run of a place's making is given these arguments and no others:
    /// the sign-in reads the one vault, writes none and makes none.
    #[test]
    fn each_run_is_given_its_arguments_alone() {
        let definition = definition();
        let of = Of::Place(&definition, definition.making.place.as_ref().unwrap());
        let bench = Bench::new(&["op"], op);
        bench.under(&[], |programs| {
            let accounts = programs.accounts(of, &known(), None).unwrap();
            assert_eq!(
                (accounts[0].id.as_str(), accounts[0].name.as_str()),
                ("A2", "acme.1password.com")
            );
            assert_eq!(programs.list(of, &known()).unwrap()[0].id, "v1");
            assert_eq!(
                programs.mark(of, &known()).unwrap(),
                "made by timber init for acme/shop"
            );
            assert_eq!(programs.make_place(of, &known()).unwrap(), "v1");
            let made = programs.make_sign_in(of, &known()).unwrap();
            assert_eq!(made["service_account_token"].secret(), TOKEN.as_bytes());
            assert_eq!(made.len(), 1);
        });
        let calls: Vec<Vec<String>> = bench.calls().iter().map(Call::args_text).collect();
        let expected: [&[&str]; 6] = [
            &["--version"],
            &["account", "list", "--format=json"],
            &["vault", "list", "--account", "A2", "--format=json"],
            &["vault", "get", "v1", "--account", "A2", "--format=json"],
            &[
                "vault",
                "create",
                "acme-site-live",
                "--description",
                "made by timber init for acme/shop",
                "--account",
                "A2",
                "--format=json",
            ],
            &[
                "service-account",
                "create",
                "timber acme/shop site/live on delta",
                "--vault",
                "acme-site-live:read_items",
                "--account",
                "A2",
                "--raw",
            ],
        ];
        assert_eq!(calls, expected);
    }

    /// SecretSpec stores a key by `op item edit`, with the value among its
    /// arguments, where an item of its name is listed so.
    #[test]
    fn items_are_listed_as_secretspec_lists_them() {
        let definition = definition();
        let of = Of::Held(&definition, definition.making.place.as_ref().unwrap());
        let bench = Bench::new(&["op"], op);
        bench.under(&[("OP_SESSION_acme", "old")], |programs| {
            let held = programs.held(of, &known()).unwrap();
            assert_eq!(held[0].name, "secretspec/timber/default/KEY");
        });
        let call = &bench.calls()[1];
        assert_eq!(
            call.args_text(),
            [
                "item",
                "list",
                "--vault",
                "acme-site-live",
                "--format",
                "json"
            ]
        );
        assert_eq!(call.var("OP_SESSION_acme"), None);
        assert_eq!(call.var("OP_ACCOUNT"), Some(std::ffi::OsStr::new("A2")));
    }

    #[test]
    fn no_run_sees_a_sign_in_of_the_shells_and_each_asks_the_app() {
        let definition = definition();
        let of = Of::Place(&definition, definition.making.place.as_ref().unwrap());
        let bench = Bench::new(&["op"], op);
        let shell = [
            ("OP_SERVICE_ACCOUNT_TOKEN", "ops_old"),
            ("OP_SESSION_acme", "old"),
            ("OP_BIOMETRIC_UNLOCK_ENABLED", "false"),
        ];
        bench.under(&shell, |programs| {
            programs.make_place(of, &known()).unwrap();
            programs.make_sign_in(of, &known()).unwrap();
        });
        for call in bench.calls().iter().filter(|call| call.apart.is_some()) {
            assert_eq!(call.var("OP_SERVICE_ACCOUNT_TOKEN"), None);
            assert_eq!(call.var("OP_SESSION_acme"), None);
            let app = call.var("OP_BIOMETRIC_UNLOCK_ENABLED");
            assert_eq!(app, Some(std::ffi::OsStr::new("true")));
        }
        assert_eq!(
            bench
                .calls()
                .iter()
                .filter(|call| call.apart.is_some())
                .count(),
            2
        );
    }
}
