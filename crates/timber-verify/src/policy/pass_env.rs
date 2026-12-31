//! `pass_env`, the host's variables that somebody names for a program that
//! timber runs, beside the few that each run sees: one reading of it for a
//! definition, an installation's table and `tells.deployment`
//! (an-adapter-definitions-runs-run-in-the-checkout-and-its-read-knows-no-version@7ae9f7b3580e).

use super::tell::TIMBER_VARIABLES;

/// The key.
pub const PASS_ENV: &str = "pass_env";

/// What a definition that names `drop` writes in its place.
pub const PASS_ENV_IN_PLACE_OF_DROP: &str =
    "a list of the variables of the host's that its runs need beside the few that each run sees, \
     such as [\"NIX_CONFIG\"]";

/// The variables that `items`, the value of a `pass_env`, names, each by its
/// whole name; none for a value that is no list, and for an item that is no
/// string. Otherwise the words that refuse it, which follow the table's name.
pub fn pass_env<'a>(
    items: Option<impl IntoIterator<Item = Option<&'a str>>>,
) -> Result<Vec<String>, String> {
    let names: Option<Vec<&str>> = items.and_then(|items| items.into_iter().collect());
    let names = names.ok_or_else(|| {
        format!(
            "names {PASS_ENV}, which is no list of strings: {PASS_ENV} names variables of the \
             host's, each by its whole name"
        )
    })?;
    for name in &names {
        if name.is_empty() || name.contains(['=', '\0', '*']) || name.contains(char::is_whitespace)
        {
            return Err(format!(
                "names {name:?} in {PASS_ENV}, and {PASS_ENV} names variables, each by its whole \
                 name"
            ));
        }
        if name.starts_with(TIMBER_VARIABLES) {
            return Err(format!(
                "names {name} in {PASS_ENV}, and a variable beginning {TIMBER_VARIABLES} is \
                 timber's to set"
            ));
        }
    }
    Ok(names.into_iter().map(str::to_string).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Requirement: pass_env names what a run sees beside the few

    #[test]
    fn a_list_of_whole_names_is_read_in_its_order() {
        let read = pass_env(Some([Some("NIX_CONFIG"), Some("http_proxy")]));
        assert_eq!(read, Ok(vec!["NIX_CONFIG".into(), "http_proxy".into()]));
        assert_eq!(pass_env(Some([])), Ok(Vec::new()));
    }

    #[test]
    fn a_value_that_names_no_whole_variable_is_refused() {
        for (items, words) in [
            (None, "no list of strings"),
            (Some(vec![Some("NIX_CONFIG"), None]), "no list of strings"),
            (Some(vec![Some("")]), "whole name"),
            (Some(vec![Some("AWS_*")]), "names \"AWS_*\" in pass_env"),
            (Some(vec![Some("NIX_CONFIG=x")]), "whole name"),
            (Some(vec![Some("NIX CONFIG")]), "whole name"),
            (Some(vec![Some("TIMBER_INDEX")]), "timber's to set"),
        ] {
            let said = pass_env(items).unwrap_err();
            assert!(said.contains(words), "{said}");
        }
    }
}
