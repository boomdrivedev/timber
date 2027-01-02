//! What a person sees at the terminal before an apply puts a version live,
//! and the question that ends it. Every name and every line of the policy
//! came from outside, so each is printed on its one line.

use std::io::{self, BufRead, IsTerminal, Write};

use jiff::tz::TimeZone;
use jiff::Timestamp;
use timber_core::{ApplyShown, PolicyShown, RunsBefore};
use timber_seams::{printable, Version};

use super::in_job;
use crate::commands::now;
use crate::profiles::run::in_terminal;
use crate::render;

/// The person's next line at the terminal, none where it ended.
pub(super) type Typed<'t> = dyn FnMut() -> Option<String> + 't;

/// Whether a person is there to be shown and asked: timber's stdin and its
/// stdout are a terminal, and it runs in no job. An apply asks this here alone,
/// and hands on what it answers.
pub(super) fn person_there() -> bool {
    in_terminal() && io::stdout().is_terminal() && !in_job()
}

/// A line that the person types at timber's own terminal.
pub(super) fn typed() -> Option<String> {
    let mut line = String::new();
    match io::stdin().lock().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line),
    }
}

/// `shown` printed and then asked, or, where the person gave their `yes`
/// beside the command, printed alone: the moment of the yes, none for any
/// other answer and for none. Where it was asked `again`, a line says why.
pub(super) fn asked(
    out: &mut dyn Write,
    shown: &ApplyShown,
    again: bool,
    yes: bool,
    typed: &mut Typed<'_>,
) -> Option<u64> {
    if again {
        writeln!(out, "What was shown moved meanwhile. Now it is:").ok()?;
    }
    out.write_all(lines(shown, &TimeZone::system(), now()).as_bytes())
        .ok()?;
    if !yes {
        write!(out, "Put {} live? [y/N] ", name(&shown.version)).ok()?;
    }
    out.flush().ok()?;
    let said_yes = yes || typed().is_some_and(|line| is_yes(&line));
    said_yes.then(now)
}

fn is_yes(line: &str) -> bool {
    let line = line.trim();
    line.eq_ignore_ascii_case("y") || line.eq_ignore_ascii_case("yes")
}

/// A version as the question names it.
pub(super) fn name(version: &Version) -> String {
    printable(&format!("v{version}"))
}

/// `shown` as it is printed at the moment `now`, its own times those of
/// `zone`: what is put live over what, who built it, what of the policy
/// changed since, and, where the landing's remote does not answer, its words
/// and as of when the policy is known.
pub(super) fn lines(shown: &ApplyShown, zone: &TimeZone, now: u64) -> String {
    let installation = printable(&format!("{}.{}", shown.component, shown.installation));
    let version = name(&shown.version);
    let change = match &shown.before {
        RunsBefore::Nothing => format!("first release, {version}"),
        RunsBefore::Unreported => {
            format!("{version}, over a version that no report that counts names")
        }
        RunsBefore::Version(before) => format!("{} -> {version}", name(before)),
    };
    let mut rows = vec![(installation, change)];
    if shown.built_by.is_empty() {
        rows.push(("built by".into(), "no signer that the policy names".into()));
    }
    for (place, by) in shown.built_by.iter().enumerate() {
        let label = if place == 0 { "built by" } else { "" };
        let sealed = if by.sealed { "sealed" } else { "not sealed" };
        let at = by
            .at
            .map_or_else(String::new, |at| format!(", {}", moment(at, zone, now)));
        let signer = printable(by.signer.as_str());
        rows.push((label.into(), format!("{signer}, {sealed}{at}")));
    }
    let width = rows.iter().map(|(label, _)| label.chars().count()).max();
    let width = width.unwrap_or_default();
    let mut lines: Vec<String> = rows
        .iter()
        .map(|(label, text)| format!("{label:width$}   {text}"))
        .collect();

    let since = match &shown.before {
        RunsBefore::Version(before) => format!(" since {}", name(before)),
        RunsBefore::Nothing | RunsBefore::Unreported => String::new(),
    };
    match &shown.policy {
        PolicyShown::Tables(tables) => {
            lines.push("timber.toml".into());
            lines.extend(tables.iter().map(|line| format!("  {}", printable(line))));
        }
        PolicyShown::Changed(changed) if changed.is_empty() => {
            lines.push(format!("timber.toml unchanged{since}"));
        }
        PolicyShown::Changed(changed) => {
            let count = match changed.len() {
                1 => "1 line".into(),
                many => format!("{many} lines"),
            };
            lines.push(format!("timber.toml, {count} changed{since}"));
            lines.extend(changed.iter().map(|line| {
                let sign = if line.added { '+' } else { '-' };
                format!("  {sign} {}", printable(&line.text))
            }));
        }
        PolicyShown::Unread(not) => {
            lines.push(format!(
                "timber.toml, what changed{since} could not be read"
            ));
            let mut why = Vec::new();
            let _ = render::not(&mut why, "  ", not);
            let why = String::from_utf8_lossy(&why).into_owned();
            lines.extend(why.lines().map(str::to_string));
        }
    }
    if let Some(as_of) = &shown.as_of {
        lines.extend(as_of.lines(|at| moment(at, zone, now)));
    }
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// `at` as a person reads it in `zone`, its year only where it is another
/// than that of `now`.
fn moment(at: u64, zone: &TimeZone, now: u64) -> String {
    let there = |seconds: u64| {
        let seconds = i64::try_from(seconds).ok()?;
        Some(
            Timestamp::from_second(seconds)
                .ok()?
                .to_zoned_datetime(zone.clone()),
        )
    };
    let Some(at_there) = there(at) else {
        return render::utc(at);
    };
    let same_year = there(now).is_some_and(|now| now.year() == at_there.year());
    let form = if same_year {
        "%-d %B %-I:%M %p"
    } else {
        "%-d %B %Y %-I:%M %p"
    };
    at_there.strftime(form).to_string()
}

#[cfg(test)]
mod tests {
    use timber_core::release::AsOf;
    use timber_core::{BuiltBy, ChangedLine};
    use timber_seams::{
        ComponentName, InstallationName, ProvenAt, Revision, Seam, SeamError, SignerId, Source,
    };

    use super::*;

    /// 28 December 2026, 3:41 in the morning in UTC.
    const BUILT: u64 = 1_798_429_260;

    /// Five hours behind UTC.
    fn zone() -> TimeZone {
        TimeZone::fixed(jiff::tz::offset(-5))
    }

    fn shown(before: RunsBefore, policy: PolicyShown) -> ApplyShown {
        ApplyShown {
            installation: InstallationName::new("live"),
            component: ComponentName::new("web"),
            version: Version::new("0.5.0"),
            before,
            built_by: vec![BuiltBy {
                signer: SignerId::new("studio"),
                sealed: false,
                at: Some(BUILT),
            }],
            policy,
            as_of: None,
        }
    }

    fn over(version: &str) -> RunsBefore {
        RunsBefore::Version(Version::new(version))
    }

    fn line(added: bool, text: &str) -> ChangedLine {
        ChangedLine {
            added,
            text: text.into(),
        }
    }

    /// `shown` as a person five hours behind UTC sees it a minute after the build.
    fn seen(shown: &ApplyShown) -> String {
        lines(shown, &zone(), BUILT + 60)
    }

    #[test]
    fn a_changed_policy_is_shown_line_by_line() {
        let changed = vec![
            line(true, "[signers.studio]"),
            line(false, "policy = \"manual\""),
        ];
        insta::assert_snapshot!(seen(&shown(over("0.4.0"), PolicyShown::Changed(changed))), @r#"
        web.live   v0.4.0 -> v0.5.0
        built by   studio, not sealed, 27 December 10:41 PM
        timber.toml, 2 lines changed since v0.4.0
          + [signers.studio]
          - policy = "manual"
        "#);
    }

    /// The remote's words are one line, whatever they hold.
    #[test]
    fn a_policy_as_last_read_is_said_so_beneath_the_remotes_words() {
        let mut shown = shown(over("0.4.0"), PolicyShown::Changed(vec![]));
        shown.as_of = Some(AsOf {
            revision: Revision::new("4e1f0a2c"),
            when: ProvenAt::Read(BUILT),
            said: "ssh: no route to host\nfatal: \u{1b}[2Kno repository\n".into(),
            newer: None,
        });
        insta::assert_snapshot!(seen(&shown), @r"
        web.live   v0.4.0 -> v0.5.0
        built by   studio, not sealed, 27 December 10:41 PM
        timber.toml unchanged since v0.4.0
        ssh: no route to host fatal: \u{1b}[2Kno repository
        The policy and its roots are from 4e1f0a2c, read 27 December 10:41 PM. A newer one may have merged.
        ");
    }

    /// git keeps no moment of its read, so the line says the commit's.
    #[test]
    fn a_policy_that_git_alone_read_is_said_with_the_time_it_merged() {
        let mut shown = shown(over("0.4.0"), PolicyShown::Changed(vec![]));
        shown.as_of = Some(AsOf {
            revision: Revision::new("4e1f0a2c"),
            when: ProvenAt::Merged(BUILT),
            said: "no route to host".into(),
            newer: None,
        });
        let seen = seen(&shown);
        let line = "The policy and its roots are from 4e1f0a2c, merged 27 December 10:41 PM. A \
                    newer one may have merged.\n";
        assert!(seen.ends_with(line), "{seen}");
    }

    #[test]
    fn an_unchanged_policy_is_said_so() {
        insta::assert_snapshot!(seen(&shown(over("0.4.0"), PolicyShown::Changed(vec![]))), @r"
        web.live   v0.4.0 -> v0.5.0
        built by   studio, not sealed, 27 December 10:41 PM
        timber.toml unchanged since v0.4.0
        ");
    }

    #[test]
    fn a_first_release_shows_the_whole_tables() {
        let tables = [
            "[installations.web.live]",
            "channel = \"beta\"",
            "[installations.web.live.target.pushed]",
            "at = \"a place of its own\"",
            "[channels.web.beta]",
            "policy = \"auto\"",
        ];
        let tables = PolicyShown::Tables(tables.map(String::from).to_vec());
        insta::assert_snapshot!(seen(&shown(RunsBefore::Nothing, tables)), @r#"
        web.live   first release, v0.5.0
        built by   studio, not sealed, 27 December 10:41 PM
        timber.toml
          [installations.web.live]
          channel = "beta"
          [installations.web.live.target.pushed]
          at = "a place of its own"
          [channels.web.beta]
          policy = "auto"
        "#);
    }

    /// One changed line, a build whose record says no time beside one of
    /// another year, and names from outside that end no line.
    #[test]
    fn each_line_from_outside_is_one_line() {
        let mut shown = shown(
            over("0.4.0"),
            PolicyShown::Changed(vec![line(true, "a = \"\u{1b}[2K\"")]),
        );
        shown.built_by[0].at = None;
        shown.built_by.push(BuiltBy {
            signer: SignerId::new("forge\nv9"),
            sealed: false,
            at: Some(BUILT - 366 * 86_400),
        });
        insta::assert_snapshot!(seen(&shown), @r#"
        web.live   v0.4.0 -> v0.5.0
        built by   studio, not sealed
                   forge\nv9, not sealed, 26 December 2025 10:41 PM
        timber.toml, 1 line changed since v0.4.0
          + a = "\u{1b}[2K"
        "#);
    }

    #[test]
    fn what_cannot_be_read_is_said_and_not_left_out() {
        let source = Source::new(Seam::Policy, "file");
        let not = SeamError::unreadable(&source, ".config/timber.toml", Some("no table".into()));
        let mut read = shown(over("0.4.0"), PolicyShown::Unread(not));
        read.built_by.clear();
        insta::assert_snapshot!(seen(&read), @r"
        web.live   v0.4.0 -> v0.5.0
        built by   no signer that the policy names
        timber.toml, what changed since v0.4.0 could not be read
          the policy (file) could not read .config/timber.toml
        no table
        ");
        let unreported = shown(RunsBefore::Unreported, PolicyShown::Tables(vec![]));
        let printed = seen(&unreported);
        assert!(
            printed.starts_with(
                "web.live   v0.5.0, over a version that no report that counts names\n"
            ),
            "{printed}"
        );
    }

    /// Only a yes is one: an empty line, another word and the terminal's end
    /// are each a no, and a yes given beside the command asks nothing.
    #[test]
    fn only_a_yes_is_a_yes() {
        let shown = shown(over("0.4.0"), PolicyShown::Changed(vec![]));
        for (answer, is) in [
            (Some("y\n"), true),
            (Some(" YES \n"), true),
            (Some("\n"), false),
            (Some("n\n"), false),
            (Some("yep\n"), false),
            (None, false),
        ] {
            let mut out = Vec::new();
            let mut typed = || answer.map(str::to_string);
            let yes = asked(&mut out, &shown, false, false, &mut typed);
            assert_eq!(yes, is.then(now), "{answer:?}");
            let printed = String::from_utf8(out).unwrap();
            assert!(printed.ends_with("Put v0.5.0 live? [y/N] "), "{printed}");
        }
        let mut out = Vec::new();
        let mut never = || panic!("asked, though the yes was given");
        assert_eq!(
            asked(&mut out, &shown, false, true, &mut never),
            Some(now())
        );
        let printed = String::from_utf8(out).unwrap();
        assert!(!printed.contains("[y/N]"), "{printed}");
        assert!(
            printed.starts_with("web.live   v0.4.0 -> v0.5.0\n"),
            "{printed}"
        );
    }
}
