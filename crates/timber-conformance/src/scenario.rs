//! A scenario and its citations, a group run over a rig made new for each
//! scenario, and the one report every profile gets, a fake included
//! (every-profile-passes-the-one-conformance-suite).

use std::fmt;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

/// One scenario: what it is called, the statement scenario it plays where
/// it plays one, the statement's clauses it exercises, and what it runs
/// over its rig, panicking on an assertion that fails.
pub struct Scenario<R: ?Sized> {
    pub name: &'static str,
    pub plays: Option<&'static str>,
    pub cites: &'static [u16],
    pub run: fn(&R),
}

/// What every rig names: the profile it binds, which a report names.
pub trait Rig {
    fn profile(&self) -> String;
}

/// One scenario that failed: the scenario, what it plays, the clauses it
/// cites, and why, in the words of the assertion that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub scenario: &'static str,
    pub plays: Option<&'static str>,
    pub cites: &'static [u16],
    pub why: String,
}

/// One scenario not applicable to the rig's profile, by the rig's own
/// word: the scenario, what it plays, the clauses it cites, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inapplicable {
    pub scenario: &'static str,
    pub plays: Option<&'static str>,
    pub cites: &'static [u16],
    pub why: String,
}

/// What a scenario unwinds with when it does not apply to its rig.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotApplicable(pub String);

/// Ends the scenario as not applicable to its rig, for `why`. A scenario
/// calls it only on what the rig says of its profile, such as a landing
/// that records no verdicts, never on a setup that went wrong, which is
/// a failure. It unwinds without a panic, so no panic hook prints it.
pub fn not_applicable(why: impl Into<String>) -> ! {
    resume_unwind(Box::new(NotApplicable(why.into())))
}

/// What a group's run came to: the profile, the group, how many scenarios
/// ran, every one that failed, and every one not applicable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub profile: String,
    pub group: String,
    pub ran: usize,
    pub failures: Vec<Failure>,
    pub not_applicable: Vec<Inapplicable>,
}

/// How one scenario ended, when it did not pass.
enum Ended {
    Failed(String),
    NotApplicable(String),
}

/// Runs every scenario of `group` on a rig of its own, made by `make`,
/// and keeps every outcome: a failure, or a rig that cannot be made, does
/// not stop the scenarios after it.
pub fn run<R: Rig + ?Sized>(
    group: &str,
    scenarios: &[Scenario<R>],
    make: &dyn Fn() -> Box<R>,
) -> Report {
    let mut profile = None;
    let mut failures = Vec::new();
    let mut not_applicable = Vec::new();
    for scenario in scenarios {
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let rig = make();
            let name = rig.profile();
            let ran = catch_unwind(AssertUnwindSafe(|| (scenario.run)(&*rig)));
            (name, ran)
        }));
        let ended = match outcome {
            Ok((name, ran)) => {
                profile.get_or_insert(name);
                ran.err()
                    .map(|panic| match panic.downcast::<NotApplicable>() {
                        Ok(not) => Ended::NotApplicable(not.0),
                        Err(panic) => Ended::Failed(said(panic.as_ref())),
                    })
            }
            Err(panic) => Some(Ended::Failed(format!(
                "the rig could not be made: {}",
                said(panic.as_ref())
            ))),
        };
        match ended {
            None => {}
            Some(Ended::Failed(why)) => failures.push(Failure {
                scenario: scenario.name,
                plays: scenario.plays,
                cites: scenario.cites,
                why,
            }),
            Some(Ended::NotApplicable(why)) => not_applicable.push(Inapplicable {
                scenario: scenario.name,
                plays: scenario.plays,
                cites: scenario.cites,
                why,
            }),
        }
    }
    Report {
        profile: profile.unwrap_or_else(|| make().profile()),
        group: group.to_string(),
        ran: scenarios.len(),
        failures,
        not_applicable,
    }
}

/// What a panic said, as the assertion wrote it.
fn said(panic: &(dyn std::any::Any + Send)) -> String {
    if let Some(words) = panic.downcast_ref::<&str>() {
        words.to_string()
    } else if let Some(words) = panic.downcast_ref::<String>() {
        words.clone()
    } else {
        "it panicked with no words".into()
    }
}

impl Report {
    /// Whether no scenario failed; one not applicable fails nothing.
    pub fn passed(&self) -> bool {
        self.failures.is_empty()
    }

    /// Returns when every scenario passed, and panics with the whole
    /// report when any failed, so a profile that fails the suite fails
    /// its test (every-profile-passes-the-one-conformance-suite).
    pub fn assert(&self) {
        if !self.passed() {
            panic!("{self}");
        }
    }
}

fn scenarios(n: usize) -> String {
    match n {
        1 => "1 scenario".into(),
        n => format!("{n} scenarios"),
    }
}

fn clauses(cites: &[u16]) -> String {
    let numbers: Vec<String> = cites.iter().map(u16::to_string).collect();
    match numbers.as_slice() {
        [one] => format!("clause {one}"),
        _ => format!("clauses {}", numbers.join(", ")),
    }
}

/// One line of a report: the scenario, what it plays, its clauses, and
/// what came of it.
fn line(
    f: &mut fmt::Formatter<'_>,
    scenario: &str,
    plays: Option<&str>,
    cites: &[u16],
    came: &str,
) -> fmt::Result {
    write!(f, "\n- `{scenario}`")?;
    if let Some(plays) = plays {
        write!(f, ", playing {plays}")?;
    }
    write!(f, " ({}): {came}", clauses(cites))
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the {} group over the profile `{}`: ",
            self.group, self.profile
        )?;
        let not_applicable = self.not_applicable.len();
        match (self.passed(), not_applicable) {
            (true, 0) => write!(f, "{} passed", scenarios(self.ran))?,
            (true, n) => write!(f, "{} passed, {n} not applicable", self.ran - n)?,
            (false, 0) => write!(
                f,
                "{} of {} failed",
                self.failures.len(),
                scenarios(self.ran)
            )?,
            (false, n) => write!(
                f,
                "{} of {} failed, {n} not applicable",
                self.failures.len(),
                scenarios(self.ran)
            )?,
        }
        for failure in &self.failures {
            line(
                f,
                failure.scenario,
                failure.plays,
                failure.cites,
                &failure.why,
            )?;
        }
        for not in &self.not_applicable {
            let came = format!("not applicable: {}", not.why);
            line(f, not.scenario, not.plays, not.cites, &came)?;
        }
        Ok(())
    }
}

/// What every profile's suite relies on of the runner: a failing scenario
/// fails the profile's test, every scenario runs after one fails, and one
/// that does not apply fails nothing and is named
/// (every-profile-passes-the-one-conformance-suite).
#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    /// A rig that records which scenarios ran on it.
    struct Probe {
        ran: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Rig for Probe {
        fn profile(&self) -> String {
            "a probe".into()
        }
    }

    fn first(rig: &Probe) {
        rig.ran.borrow_mut().push("first");
        panic!("the first answered absent");
    }

    fn second(rig: &Probe) {
        rig.ran.borrow_mut().push("second");
    }

    fn third(rig: &Probe) {
        rig.ran.borrow_mut().push("third");
        assert_eq!(1, 2, "the third answered {}", "refused");
    }

    fn group() -> Vec<Scenario<Probe>> {
        vec![
            Scenario {
                name: "the first",
                plays: Some("S1"),
                cites: &[14, 17],
                run: first,
            },
            Scenario {
                name: "the second",
                plays: None,
                cites: &[66],
                run: second,
            },
            Scenario {
                name: "the third",
                plays: None,
                cites: &[1],
                run: third,
            },
        ]
    }

    fn probe(ran: &Rc<RefCell<Vec<&'static str>>>) -> impl Fn() -> Box<Probe> {
        let ran = ran.clone();
        move || Box::new(Probe { ran: ran.clone() })
    }

    #[test]
    fn two_failures_are_both_reported_and_every_scenario_runs() {
        let ran = Rc::new(RefCell::new(Vec::new()));
        let report = run("probe", &group(), &probe(&ran));
        assert_eq!(*ran.borrow(), ["first", "second", "third"]);
        assert_eq!(report.profile, "a probe");
        assert_eq!(report.group, "probe");
        assert_eq!(report.ran, 3);
        assert_eq!(
            report.failures,
            [
                Failure {
                    scenario: "the first",
                    plays: Some("S1"),
                    cites: &[14, 17],
                    why: "the first answered absent".into(),
                },
                Failure {
                    scenario: "the third",
                    plays: None,
                    cites: &[1],
                    why: "assertion `left == right` failed: the third answered refused\n  \
                          left: 1\n right: 2"
                        .into(),
                },
            ]
        );
        let text = report.to_string();
        for words in [
            "the probe group over the profile `a probe`: 2 of 3 scenarios failed",
            "- `the first`, playing S1 (clauses 14, 17): the first answered absent",
            "- `the third` (clause 1): assertion",
            "the third answered refused",
        ] {
            assert!(text.contains(words), "{text}\ndoes not say: {words}");
        }
        assert!(!text.contains("the second"), "{text}");
        let asserted = catch_unwind(AssertUnwindSafe(|| report.assert()))
            .expect_err("a report with failures asserted");
        assert_eq!(said(asserted.as_ref()), text);
    }

    fn does_not_apply(rig: &Probe) {
        rig.ran.borrow_mut().push("does not apply");
        not_applicable("the probe records no verdicts");
    }

    #[test]
    fn a_scenario_not_applicable_is_named_and_fails_nothing() {
        let ran = Rc::new(RefCell::new(Vec::new()));
        let three = vec![
            Scenario {
                name: "the second",
                plays: None,
                cites: &[66],
                run: second,
            },
            Scenario {
                name: "not for a probe",
                plays: Some("S13"),
                cites: &[78],
                run: does_not_apply,
            },
            Scenario {
                name: "the second again",
                plays: None,
                cites: &[67],
                run: second,
            },
        ];
        let report = run("probe", &three, &probe(&ran));
        assert_eq!(*ran.borrow(), ["second", "does not apply", "second"]);
        assert!(report.passed(), "{report}");
        assert_eq!(report.failures, []);
        assert_eq!(report.ran, 3);
        report.assert();
        assert_eq!(
            report.to_string(),
            "the probe group over the profile `a probe`: 2 passed, 1 not applicable\n\
             - `not for a probe`, playing S13 (clause 78): not applicable: \
             the probe records no verdicts"
        );
    }
}
