//! The one reading of a workflow's shell script that `timber check` holds
//! its lists of commands to: the commands of a script, each by its words,
//! and where in one a command starts, past assignments, the shell's own
//! words and a command that runs the next. It is a net and no proof: it
//! runs nothing, expands nothing and opens no script that a step names.

/// What a policy names as its one command: commands run one after another,
/// each by its first words, one but where the policy names several.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start(pub Vec<Vec<String>>);

impl Start {
    /// What the shell command `text` starts by.
    pub fn of_command(text: &str) -> Start {
        Start(commands(text))
    }

    /// Whether `script`, a script's commands from one on, begins with these.
    pub fn begins(&self, script: &[Vec<String>]) -> bool {
        !self.0.is_empty()
            && script.len() >= self.0.len()
            && script
                .iter()
                .zip(&self.0)
                .all(|(command, words)| runs_by(command, words))
    }
}

impl std::fmt::Display for Start {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let each: Vec<String> = self.0.iter().map(|words| words.join(" ")).collect();
        f.write_str(&each.join("; "))
    }
}

/// Whether `command` starts, at a place where a command starts, with
/// `words`, options between them passed over.
pub fn runs_by(command: &[String], words: &[String]) -> bool {
    starts(command).into_iter().any(|at| {
        let mut rest = command[at..].iter();
        words.iter().enumerate().all(|(n, word)| {
            rest.by_ref()
                .find(|w| *w == word || n == 0 || !is_option(w))
                == Some(word)
        })
    })
}

/// A word that is an option, or a toolchain as `cargo +nightly` names one.
fn is_option(word: &str) -> bool {
    word.starts_with(['-', '+'])
}

/// Where in `words` a command starts: at the first word, past assignments
/// and the shell's own words; past a command that runs the one after it;
/// and after `--`.
fn starts(words: &[String]) -> Vec<usize> {
    const SHELLS_OWN: [&str; 9] = [
        "if", "then", "else", "elif", "while", "until", "do", "!", "{",
    ];
    const RUNS_THE_NEXT: [&[&str]; 8] = [
        &["npx"],
        &["bunx"],
        &["pnpm", "exec"],
        &["sudo"],
        &["time"],
        &["env"],
        &["exec"],
        &["command"],
    ];
    let word = |at: usize| words.get(at).map(String::as_str);
    let mut starts = Vec::new();
    let after = |w: &(usize, &String)| w.1 == "--";
    let from = words.iter().enumerate().filter(after).map(|(i, _)| i + 1);
    for mut at in std::iter::once(0).chain(from) {
        loop {
            while word(at).is_some_and(|w| SHELLS_OWN.contains(&w) || is_assignment(w)) {
                at += 1;
            }
            if word(at).is_none() {
                break;
            }
            starts.push(at);
            let next = RUNS_THE_NEXT
                .iter()
                .find(|c| c.iter().enumerate().all(|(n, w)| word(at + n) == Some(w)));
            let Some(next) = next else {
                break;
            };
            at += next.len();
            while word(at).is_some_and(|w| w.starts_with('-') && w != "--") {
                at += 1;
            }
        }
    }
    starts
}

/// Whether `word` sets a variable, `NAME=value`.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The commands of the shell's `script`, each by its words, one line at a
/// time: a line that ends in `\` joined to the next, each comment dropped,
/// and the text that `sh -c` or `bash -c` is given read after its own
/// command.
pub fn commands(script: &str) -> Vec<Vec<String>> {
    let mut commands = Vec::new();
    let mut lines = script.lines();
    while let Some(line) = lines.next() {
        let mut line = line.to_string();
        let parts = loop {
            let split = split(&line);
            if !split.continues {
                break split.parts;
            }
            line.pop();
            match lines.next() {
                Some(next) => line.push_str(next),
                None => break self::split(&line).parts,
            }
        };
        for part in parts {
            let words = shlex::split(&part)
                .unwrap_or_else(|| part.split_whitespace().map(String::from).collect());
            if words.is_empty() {
                continue;
            }
            let given = given_to_a_shell(&words);
            commands.push(words);
            for text in given {
                commands.extend(self::commands(&text));
            }
        }
    }
    commands
}

/// The text each `sh -c` and `bash -c` of `words` is given.
fn given_to_a_shell(words: &[String]) -> Vec<String> {
    starts(words)
        .into_iter()
        .filter(|at| ["sh", "bash"].contains(&words[*at].as_str()))
        .filter_map(|at| {
            let mut options = words[at + 1..].iter();
            loop {
                let option = options.next()?;
                let letters = option.strip_prefix('-')?;
                if letters.starts_with('-') {
                    continue;
                }
                if letters.contains('c') {
                    return options.next().cloned();
                }
                // `-o` takes the option's name as its next word.
                if letters.ends_with('o') {
                    options.next();
                }
            }
        })
        .collect()
}

/// One line, split into its commands.
struct Split {
    parts: Vec<String>,
    /// Whether it goes on in the next line, by a `\` at its end.
    continues: bool,
}

/// `line` split at `;`, `&&`, `||`, `|`, a lone `&`, a backtick and
/// parentheses outside quotes, up to its comment. A `&` beside a `>` is part
/// of a redirection, as in `2>&1`, and a redirection begins a word of its
/// own, as in `test>log`.
fn split(line: &str) -> Split {
    let mut parts = vec![String::new()];
    let mut quote = None;
    let mut continues = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let part = parts.last_mut().expect("one part at least");
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (Some('\''), _) => {}
            (_, '\\') => {
                part.push(c);
                match chars.next() {
                    Some(escaped) => part.push(escaped),
                    None => continues = true,
                }
                continue;
            }
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '#') if part.is_empty() || part.ends_with(char::is_whitespace) => break,
            (None, ';' | '|' | '(' | ')' | '`') => {
                parts.push(String::new());
                continue;
            }
            (None, '&') if chars.peek() == Some(&'&') => {
                chars.next();
                parts.push(String::new());
                continue;
            }
            (None, '&') if !part.ends_with('>') && chars.peek() != Some(&'>') => {
                parts.push(String::new());
                continue;
            }
            (None, '<' | '>')
                if part.ends_with(|c: char| !c.is_whitespace() && !"<>&0123456789".contains(c)) =>
            {
                part.push(' ');
            }
            (None, _) => {}
        }
        part.push(c);
    }
    Split { parts, continues }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether some command of `script` starts with the words `command`.
    fn runs(script: &str, command: &str) -> bool {
        let words: Vec<String> = command.split(' ').map(String::from).collect();
        commands(script).iter().any(|c| runs_by(c, &words))
    }

    #[test]
    fn a_command_is_read_where_a_command_starts() {
        for (script, command) in [
            ("devenv shell -- moon ci", "moon ci"),
            ("npx --yes eslint .", "eslint"),
            ("pnpm exec vitest run", "vitest"),
            ("sudo -E env -i A=b time cargo test", "cargo test"),
            ("CI=1 RUST_LOG=debug cargo --locked test", "cargo test"),
            ("cargo +nightly fmt --check", "cargo fmt"),
            ("sh -c 'cd app && npm run lint'", "npm run lint"),
            ("bash -euo pipefail -c \"go vet ./...\"", "go vet"),
            ("set -eu\ncargo test --workspace", "cargo test"),
            ("cargo \\\n  test", "cargo test"),
            ("# a note \\\ncargo test", "cargo test"),
            ("if ! moon run app:test; then exit 1; fi", "moon run"),
            ("out=$(moon check app)", "moon check"),
            ("(cd app; tox)", "tox"),
            ("true && ruff check | tee out", "ruff"),
            ("jest --name \"it's", "jest"),
            ("nix --print-build-logs flake check", "nix flake check"),
        ] {
            assert!(runs(script, command), "{script}");
        }
    }

    #[test]
    fn words_that_start_no_command_are_not_read_as_one() {
        for (script, command) in [
            ("echo \"moon run app:test\"", "moon run"),
            ("echo 'a; moon run app:test'", "moon run"),
            ("# cargo test", "cargo test"),
            ("true # cargo test", "cargo test"),
            ("npm install eslint", "eslint"),
            ("cargo build --release", "cargo test"),
            ("cargo run test", "cargo test"),
            ("moon --version", "moon run"),
            ("sh -eu script.sh -c 'cargo test'", "cargo test"),
            ("", "cargo test"),
        ] {
            assert!(!runs(script, command), "{script}");
        }
    }

    #[test]
    fn a_backtick_and_a_lone_ampersand_end_a_command() {
        for script in [
            "out=`npm test`",
            "echo `npm test` done",
            "serve & npm test",
            "serve&npm test&",
        ] {
            assert!(runs(script, "npm test"), "{script}");
        }
        assert!(!runs("echo 'a & npm test'", "npm test"));
        assert!(!runs("echo a \\& npm test", "npm test"));
    }

    #[test]
    fn a_redirection_ends_no_command_and_begins_a_word_of_its_own() {
        for (script, words) in [
            ("npm test 2>&1", vec!["npm", "test", "2>&1"]),
            ("npm test &>log", vec!["npm", "test", "&>log"]),
            ("npm test >&2", vec!["npm", "test", ">&2"]),
            ("npm test>log", vec!["npm", "test", ">log"]),
        ] {
            assert_eq!(commands(script), [words], "{script}");
        }
    }

    #[test]
    fn a_policys_one_command_is_read_of_one_part_and_of_two() {
        let one = Start::of_command("sh run-tests.sh");
        assert!(one.begins(&commands("sh run-tests.sh")));
        assert!(!one.begins(&commands("sh other.sh")));
        assert_eq!(one.to_string(), "sh run-tests.sh");
        let two = Start::of_command("cd app && make test");
        assert!(two.begins(&commands("cd app\nmake test")));
        assert!(!two.begins(&commands("cd app\nmake")));
        assert!(!two.begins(&commands("cd app")));
        assert_eq!(two.to_string(), "cd app; make test");
        assert!(!Start::of_command("").begins(&commands("ls")));
    }
}
