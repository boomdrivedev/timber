//! The variables that a definition of the repository's mentions on its command
//! lines and that nothing hands them: a run sees the few that timber's
//! reference lists and those that somebody named for it, so such a one is
//! empty there. `timber check` warns of each with the line to add. It is a net
//! and no proof: it reads names, runs nothing and opens no script that a
//! command line names.

use std::collections::BTreeSet;

use serde_json::Value;
use timber_seams::DeclaredInstallation;
use timber_verify::policy::PASS_ENV;

use crate::profiles::policy::file::POLICY_FILE;
use crate::profiles::run::{names, SEEN};

/// What a shell sets by itself.
const SHELLS_OWN: [&str; 14] = [
    "IFS", "PWD", "OLDPWD", "OPTARG", "OPTIND", "PPID", "RANDOM", "SECONDS", "LINENO", "UID",
    "EUID", "SHLVL", "PS4", "REPLY",
];

/// The keys of a definition whose strings are command lines.
const LINES: [&str; 4] = ["apply", "read", "runs", "asking"];

/// A warning for each definition of `adapters`, the policy's own table, whose
/// command lines mention variables that no run of it sees: those that not each of
/// the `installations` that deploy by it names, and, of its tell, those that not each
/// of the `integrations` that tell by it names.
pub fn unseen(
    adapters: &toml::Table,
    installations: &[DeclaredInstallation],
    integrations: &toml::Table,
) -> Vec<String> {
    let mut warned = Vec::new();
    for (name, definition) in adapters {
        let Ok(definition) = serde_json::to_value(definition) else {
            continue;
        };
        let handed = installations.iter().filter_map(|it| it.target.as_ref());
        let handed: Vec<BTreeSet<&str>> = handed
            .filter(|it| it.profile.as_str() == name && it.definition.is_some())
            .map(|it| {
                let credentials = it.settings.get("credentials").and_then(Value::as_object);
                let credentials = credentials.into_iter().flatten();
                let named = listed(it.settings.get(PASS_ENV));
                credentials
                    .map(|(it, _)| it.as_str())
                    .chain(named)
                    .collect()
            })
            .collect();
        let lines = LINES.iter().filter_map(|key| definition.get(key));
        warned.extend(warning(
            &format!("[adapters.{name}]"),
            &definition,
            lines.flat_map(strings).collect(),
            &handed,
            &format!("the target.{name} table of each installation that needs it"),
        ));
        let tell = definition.pointer("/tells/deployment");
        if let Some((tell, program)) = tell.and_then(|it| Some((it, it.get("program")?))) {
            let by: Vec<_> = integrations
                .iter()
                .filter(|(own, it)| {
                    let named = it.get("adapter").and_then(toml::Value::as_str);
                    named.unwrap_or(own) == name
                })
                .collect();
            let handed: Vec<BTreeSet<&str>> = by
                .iter()
                .map(|(_, it)| {
                    let named = it.get(PASS_ENV).and_then(toml::Value::as_array);
                    let named = named.into_iter().flatten();
                    named.filter_map(toml::Value::as_str).collect()
                })
                .collect();
            let tables: Vec<String> = match by.is_empty() {
                true => vec![format!("[integrations.{name}]")],
                false => by
                    .iter()
                    .map(|(own, _)| format!("[integrations.{own}]"))
                    .collect(),
            };
            warned.extend(warning(
                &format!("[adapters.{name}.tells.deployment]"),
                tell,
                strings(program),
                &handed,
                &tables.join(" and in "),
            ));
        }
    }
    warned
}

/// A warning for each definition of `adapters`, the policy's own table, that deploys
/// and says neither where its program keeps its state nor that it runs at the
/// version's revision, as each does: what the program writes beside itself goes away
/// with the worktree of the deploy, and nothing that timber reads says that it does.
pub fn stateless(adapters: &toml::Table) -> Vec<String> {
    let deploys = |it: &toml::Value| ["apply", "code"].iter().any(|key| it.get(key).is_some());
    let says = |it: &toml::Value| {
        it.get("state").is_some() || it.get("at_revision") == Some(&toml::Value::Boolean(true))
    };
    let silent = adapters.iter().filter(|(_, it)| deploys(it) && !says(it));
    silent
        .map(|(name, _)| {
            format!(
                "[adapters.{name}] in {POLICY_FILE} runs in a worktree of the version's commit that \
                 goes away after the deploy, and what its program writes there goes with it. Where \
                 the program keeps its state in a folder beside it, name that folder in state, and \
                 where it needs installed packages, write packages = \"bun\". Where it needs \
                 neither, write at_revision = true."
            )
        })
        .collect()
}

/// The warning of `table`, which holds `definition` and runs `lines`, where they
/// mention a variable that nothing hands a run: neither the definition nor each of
/// those that use it, what each names being in `handed`. A definition's own
/// `pass_env` hands none. `place` is where to name one.
fn warning(
    table: &str,
    definition: &Value,
    lines: Vec<&str>,
    handed: &[BTreeSet<&str>],
    place: &str,
) -> Option<String> {
    let env = definition.get("env").and_then(Value::as_object);
    let is_given = |name: &str| {
        name.starts_with("TIMBER_")
            || SHELLS_OWN.contains(&name)
            || SEEN.iter().any(|seen| names(seen, name))
            || env.is_some_and(|env| env.contains_key(name))
            || definition.get("credential").and_then(Value::as_str) == Some(name)
            || (!handed.is_empty() && handed.iter().all(|by| by.contains(name)))
    };
    let mut missing: Vec<&str> = Vec::new();
    for line in &lines {
        for name in mentioned(line) {
            if !is_given(name) && !missing.contains(&name) && !is_set(line, name) {
                missing.push(name);
            }
        }
    }
    if missing.is_empty() {
        return None;
    }
    let all: Vec<String> = missing.iter().map(|name| format!("\"{name}\"")).collect();
    Some(format!(
        "{table} in {POLICY_FILE} mentions {} on its command line, and its run does not see {}, \
         since nothing names {}. Write {PASS_ENV} = [{}] in {place}, or hand a secret as a \
         credential.",
        missing.join(", "),
        if missing.len() == 1 { "it" } else { "them" },
        if missing.len() == 1 { "it" } else { "them" },
        all.join(", "),
    ))
}

/// The strings of `value`, a list of names; none where it is no list.
fn listed(value: Option<&Value>) -> Vec<&str> {
    let items = value.and_then(Value::as_array).into_iter().flatten();
    items.filter_map(Value::as_str).collect()
}

/// Every string that `value` holds, in its order.
fn strings(value: &Value) -> Vec<&str> {
    match value {
        Value::String(text) => vec![text],
        Value::Array(items) => items.iter().flat_map(strings).collect(),
        Value::Object(table) => table.values().flat_map(strings).collect(),
        _ => Vec::new(),
    }
}

/// The variables that `line` mentions, each as a shell does, `$NAME` and
/// `${NAME…}`, or as a program of bun's or node's does, `env.NAME`. Only a name
/// in capitals counts, since a script's own are written small.
fn mentioned(line: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for (at, _) in line.match_indices('$') {
        let escaped = line[..at].ends_with('\\');
        let rest = &line[at + 1..];
        let rest = rest.strip_prefix('{').unwrap_or(rest);
        found.extend(name_at(rest).filter(|_| !escaped));
    }
    for (at, lead) in line.match_indices("env.") {
        found.extend(name_at(&line[at + lead.len()..]));
    }
    found
}

/// The variable's name in capitals that `text` begins with.
fn name_at(text: &str) -> Option<&str> {
    let end = text.find(|c: char| !is_of_a_name(c)).unwrap_or(text.len());
    let name = &text[..end];
    let is_capitals = !name.contains(|c: char| c.is_ascii_lowercase());
    (is_capitals && name.starts_with(|c: char| c.is_ascii_uppercase())).then_some(name)
}

fn is_of_a_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether the script `line` sets `name` itself: by an assignment, or as the
/// name that a `for` or a `read` fills.
fn is_set(line: &str, name: &str) -> bool {
    line.match_indices(name).any(|(at, _)| {
        let (before, after) = (&line[..at], &line[at + name.len()..]);
        if before.ends_with(|c: char| is_of_a_name(c) || "${.".contains(c)) {
            return false;
        }
        let last = before.split_whitespace().next_back();
        after.starts_with('=')
            || (!after.starts_with(is_of_a_name) && matches!(last, Some("for" | "read" | "-r")))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is warned of the definition `text` of `fly`, with no installation.
    fn warned(text: &str) -> Vec<String> {
        let adapters: toml::Table = toml::from_str(text).unwrap();
        let of = |key: &str| adapters.get(key).and_then(toml::Value::as_table).cloned();
        let integrations = of("integrations").unwrap_or_default();
        unseen(&of("adapters").unwrap(), &[], &integrations)
    }

    #[test]
    fn a_variable_that_a_command_line_mentions_and_nothing_names_is_warned_of() {
        let said = warned(
            "[adapters.fly]\npass_env = [\"FLY_ORG\"]\n\
             apply = [[\"sh\", \"-c\", \"flyctl deploy -r $FLY_REGION -o $FLY_ORG ${FLY_APP:-a}\"]]\n",
        );
        assert_eq!(
            said,
            [
                "[adapters.fly] in .config/timber.toml mentions FLY_REGION, FLY_ORG, FLY_APP on its command \
              line, and its run does not see them, since nothing names them. Write pass_env = \
              [\"FLY_REGION\", \"FLY_ORG\", \"FLY_APP\"] in the target.fly table of each \
              installation that needs it, or hand a secret as a credential."
            ]
        );
    }

    #[test]
    fn a_variable_that_a_run_sees_is_not_warned_of() {
        for line in [
            "echo $PATH $HOME $LC_ALL $https_proxy $TIMBER_INDEX $PWD",
            "FLY_REGION=west; echo $FLY_REGION",
            "for FILE in *; do echo $FILE; done",
            "read -r ANSWER; echo $ANSWER",
            "echo \\\\$FLY_REGION $1 $? $small",
            "echo $FLY_HOME $FLY_API_TOKEN",
        ] {
            let said = warned(&format!(
                "[adapters.fly]\ncredentials = \"value\"\ncredential = \"FLY_API_TOKEN\"\n\
                 env = {{ FLY_HOME = \"a\" }}\napply = [[\"sh\", \"-c\", \"{line}\"]]\n"
            ));
            assert_eq!(said, [""; 0], "{line}");
        }
    }

    #[test]
    fn a_read_and_a_tell_are_read_too() {
        let said = warned(
            "[adapters.fly]\napply = [[\"bun\", \"-e\", \"process.env.FLY_ORG\"]]\n\
             read = { run = [[\"sh\", \"-c\", \"$FLY_REGION\"]], index = \"/i\", at = \"/a\" }\n\
             [adapters.tracker.tells.deployment]\nprogram = [\"sh\", \"-c\", \"$TRACKER_SITE\"]\n",
        );
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(
            said[0].contains("mentions FLY_ORG, FLY_REGION on"),
            "{said:?}"
        );
        assert!(
            said[1].starts_with("[adapters.tracker.tells.deployment] in"),
            "{said:?}"
        );
        assert!(
            said[1].contains("pass_env = [\"TRACKER_SITE\"] in [integrations.tracker]"),
            "{said:?}"
        );
    }

    /// A tell serves each integration that names its adapter, and the table of each
    /// passes what it names.
    #[test]
    fn a_tells_variable_is_named_by_the_table_of_each_integration() {
        const TELL: &str = "[adapters.tracker.tells.deployment]\n\
                            program = [\"sh\", \"-c\", \"$TRACKER_SITE\"]\n";
        const NAMES: &str = "pass_env = [\"TRACKER_SITE\"]\n";
        let two = |other: &str| {
            warned(&format!(
                "{TELL}[integrations.tracker]\n{NAMES}[integrations.alerts]\n\
                 adapter = \"tracker\"\n{other}"
            ))
        };
        assert_eq!(two(NAMES), [""; 0]);
        let said = two("");
        let tables = "in [integrations.alerts] and in [integrations.tracker]";
        assert!(said.len() == 1 && said[0].contains(tables), "{said:?}");
    }
}
