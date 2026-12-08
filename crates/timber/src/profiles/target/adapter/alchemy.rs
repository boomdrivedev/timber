//! timber's own `alchemy` adapter, a definition timber ships, read by the
//! one reader as a host's or a repository's is, and bound on every host by
//! its name: a stage of an Alchemy program, deployed with `alchemy deploy
//! <program> --stage <stage> --yes` in the program's folder of the checkout
//! at the version's revision, and read with `alchemy state read
//! <stack>/<stage>/output`. The program returns `timber`, holding
//! `TIMBER_INDEX` as `index` and `TIMBER_AT` as `at`, among its stack's
//! outputs. No run reads the host's own Alchemy or Cloudflare settings:
//! `ALCHEMY_HOME` is the operation's empty folder, and each credential is
//! handed by value in the variable the environment names
//! (timber-meets-each-system-through-an-adapter, timber-keeps-no-credential).

/// The adapter's name.
pub const NAME: &str = "alchemy";

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("alchemy.toml");

#[cfg(test)]
mod tests {
    use super::super::definition::Handed;
    use super::*;
    use crate::profiles::target::shipped;

    #[test]
    fn the_shipped_definition_reads() {
        let shipped = shipped().unwrap();
        let alchemy = shipped
            .iter()
            .find(|d| d.name == NAME)
            .expect("timber ships alchemy");
        assert_eq!(alchemy.origin, "timber's own alchemy");
        let settings: Vec<&str> = alchemy.settings.keys().map(String::as_str).collect();
        assert_eq!(settings, ["folder", "program", "stack", "stage"]);
        assert_eq!(alchemy.settings["stage"].default, None);
        assert_eq!(alchemy.credentials, Some(Handed::Value));
        assert!(alchemy.at_revision);
    }
}
