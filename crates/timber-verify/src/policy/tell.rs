//! `[adapters.<name>.tells.deployment]`, how an integration's adapter tells
//! its tool of a deploy: in the policy, a program and how it is handed its
//! key; in timber's own definitions, a code of timber's, and `settings`, the
//! keys of the integration's table that it takes beside the key.
//!
//! ```toml
//! [adapters.tracker.tells.deployment]
//! program     = ["tracker", "deploys", "add"]
//! credentials = "value"
//! credential  = "TRACKER_TOKEN"  # the variable that holds the key
//! ```
//!
//! The variables of the host's that the program sees beside the few are named by
//! the table of the integration, `pass_env`, and by no definition.

use toml::{Table, Value};

use super::json_of;
use super::pass_env::{pass_env, PASS_ENV};

/// The variables that a program needs as the host gives them, which no
/// credential stands in.
pub const HOST_VARIABLES: [&str; 3] = ["PATH", "HOME", "TMPDIR"];

/// The prefix of the variables that timber sets for the programs it runs.
pub const TIMBER_VARIABLES: &str = "TIMBER_";

/// Why no credential is handed in `variable`, which a definition's
/// `credential` names: `names credential = …` and what is wrong with it;
/// none where one may be.
pub fn no_variable_of_a_credential(variable: &str) -> Option<String> {
    if variable.is_empty() || variable.contains(['=', '\0']) {
        return Some(format!(
            "names credential = {variable:?}, which is no variable's name"
        ));
    }
    if HOST_VARIABLES.contains(&variable) {
        return Some(format!(
            "names credential = {variable}, which a run needs as the host gives it"
        ));
    }
    if variable.starts_with(TIMBER_VARIABLES) {
        return Some(format!(
            "names credential = {variable}, and a variable beginning {TIMBER_VARIABLES} is timber's to set"
        ));
    }
    None
}

/// What a definition's `tells` holds, as an answer says it.
const HOLDS: &str = "tells holds deployment, the program that tells the tool of a deploy";

/// How an adapter tells its tool of a deploy: `written`, the policy's own
/// definition as written, none for one of timber's own code; whether the
/// telling takes a key; and the settings that one of timber's own code takes
/// from the integration's table, each required.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Tell {
    pub written: Option<serde_json::Value>,
    pub takes_a_key: bool,
    pub settings: Vec<String>,
}

/// The tell that the `tells` of the definition named `adapter` holds;
/// `own` where the definition is one of timber's; `by`, the names of the
/// integrations that tell by it. A table outside its form is the words that
/// refuse it.
pub(super) fn tell_of(
    adapter: &str,
    tells: &Value,
    own: bool,
    by: &[&str],
) -> Result<Tell, String> {
    let named = format!("[adapters.{adapter}]");
    let held = tells
        .as_table()
        .ok_or_else(|| format!("{named} names tells, which is no table: {HOLDS}"))?;
    if let Some(key) = held.keys().find(|key| *key != "deployment") {
        return Err(format!("{named} names tells.{key}, and {HOLDS} alone"));
    }
    let tell = held
        .get("deployment")
        .ok_or_else(|| format!("{named} names tells with nothing in it, and {HOLDS}"))?;
    let tell = tell
        .as_table()
        .ok_or_else(|| format!("{named} names tells.deployment, which is no table: {HOLDS}"))?;
    if own && tell.contains_key("code") {
        let settings = tell.get("settings").and_then(Value::as_array);
        let names = settings.into_iter().flatten().filter_map(Value::as_str);
        return Ok(Tell {
            written: None,
            takes_a_key: true,
            settings: names.map(str::to_string).collect(),
        });
    }
    let table = format!("[adapters.{adapter}.tells.deployment]");
    if let Some(names) = tell.get(PASS_ENV) {
        return Err(passes_nothing(&table, names, adapter, by));
    }
    program_of(&table, tell)
}

/// The words that refuse `names`, the `pass_env` of the tell `table` of `adapter`,
/// with the line to write in the table of each integration of `by`, or in that of
/// the adapter's own name where there is none.
fn passes_nothing(table: &str, names: &Value, adapter: &str, by: &[&str]) -> String {
    let items = names.as_array();
    let items = items.map(|items| items.iter().map(Value::as_str));
    let line = match pass_env(items) {
        Ok(_) => names.to_string(),
        Err(_) => "[\"<variable>\"]".to_string(),
    };
    let by = if by.is_empty() { &[adapter] } else { by };
    let tables: Vec<String> = by
        .iter()
        .map(|name| format!("[integrations.{name}]"))
        .collect();
    format!(
        "{table} names {PASS_ENV}, and a definition passes nothing of the host's to its program: write {PASS_ENV} = {line} in {} in its place",
        tables.join(" and in ")
    )
}

/// The tell that `tell`, the table named `table`, gives by a program.
fn program_of(table: &str, tell: &Table) -> Result<Tell, String> {
    let keys = super::keys::TELL_KEYS;
    if let Some(key) = tell.keys().find(|key| !keys.contains(&key.as_str())) {
        return Err(format!(
            "{table} names {key}, and it holds program, credentials and credential alone"
        ));
    }
    let strings = |value: &Value| {
        let items = value.as_array()?;
        (!items.is_empty() && items.iter().all(Value::is_str)).then_some(())
    };
    if tell.get("program").and_then(strings).is_none() {
        return Err(format!(
            "{table} names no program: program is a list of strings, the program found on PATH and its arguments"
        ));
    }
    let credential = tell.get("credential");
    match tell.get("credentials") {
        None if credential.is_some() => {
            return Err(format!(
                "{table} names credential and no credentials: credential is the variable that the key is handed in, by its path or its value as credentials says"
            ))
        }
        None => {}
        Some(Value::String(handed)) if handed == "path" || handed == "value" => {
            let variable = credential.and_then(Value::as_str).ok_or_else(|| {
                format!(
                    "{table} names credentials and no credential: credential is the variable that the key is handed in, a string"
                )
            })?;
            if let Some(why) = no_variable_of_a_credential(variable) {
                return Err(format!("{table} {why}"));
            }
        }
        Some(other) => {
            return Err(format!(
                "{table} names credentials = {other}, and credentials is path, the key handed as the path of a file that holds it, or value, as its text"
            ))
        }
    }
    let written = json_of(&Value::Table(tell.clone()), &|n| {
        format!("{table} holds {n}, a number a definition cannot carry")
    })?;
    Ok(Tell {
        written: Some(written),
        takes_a_key: credential.is_some(),
        settings: Vec::new(),
    })
}
