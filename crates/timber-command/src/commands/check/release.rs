//! The rules of a release that `timber check` holds a checkout to, over
//! plain values: what each component's outputs are, what sluice's gates and
//! the policy's acceptance ask of them, and which workflow signs what
//! (each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it).
//! The rules of the workflows are [`super::workflows`]'. Each break is one
//! [`Broken`], and hides no other.
//!
//! These rules are the check's alone, but for the verdicts that no landing
//! can give ([`not_given`]), which a publish and a move of a channel refuse
//! before they write ([`super::super::asked`]). An apply reads the same policy
//! at a landed revision and judges none of them: a gate's list is a finding
//! for its author, and no reason to stop a deploy.

use std::fmt;

use timber_seams::{
    ChannelId, ChannelPattern, ClaimKind, Declarations, Keeping, NamedSigner, OutputName,
    RequiredClaim, VersionRule, CHANNEL_SLUG,
};
use timber_verify::check::BOLT;
use timber_verify::profiles::signer::workflow::means_workflow;
use timber_verify::written::key;

use super::gates::{Gate, Gates, SLUICE_FILE};
use super::tasks::Makes;
use crate::profiles::policy::file::POLICY_FILE;
use crate::profiles::workflow::github;
use crate::render::length_of_time;

/// The ecosystem an output is packed in as its own bytes.
const FILE: &str = "file";

/// The workflow that publishes, promotes and applies, by its path.
const TIMBER_YML: &str = github::WORKFLOW;

/// The ref a workflow signs at, where a listing names one.
const MAIN_REF: &str = "refs/heads/main";

const OUTPUTS_CLAIM: &str = "a-publish-with-verdicts-asks-the-build-seam-for-nothing";
const GATES_CLAIM: &str = "a-bolts-merge-builds-the-same-files-as-a-merge-into-main";
const ACCEPTANCE_CLAIM: &str = "the-policy-names-the-artifacts-each-claim-is-asked-of";
const RESULTS_CLAIM: &str = "timber-carries-sluices-signed-results-into-its-store";
const VERSIONS_CLAIM: &str = "a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count";
const PREVIEWS_CLAIM: &str = "each-bolt-moves-an-alpha-channel-of-its-own";
const KEEPING_CLAIM: &str = "prune-removes-each-cache-entry-once-its-keeping-time-has-passed";
const SIGNERS_CLAIM: &str = "timber-signs-in-a-ci-job-by-its-workflow-identity";

/// The fewest days that a policy keeps cache entries: an earlier pass
/// answers a check for 7 days, and the files that it made have to outlive
/// it, up to the release of the landing that it let in.
const FEWEST_DAYS: u64 = 14;

/// A rule of a release that a checkout breaks: the file and the entry of it
/// to change, why, and the rule's claim in Boom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    pub file: String,
    pub entry: String,
    pub words: String,
    pub claim: &'static str,
}

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}: {} ({})",
            self.file, self.entry, self.words, self.claim
        )
    }
}

/// The parts of a checkout the rules rest on, each none where it could not
/// be read, whose own refusal then stands. `claims` are those acceptance
/// requires, empty where the policy writes no `[acceptance]`; `kept` the
/// time that cache entries are kept; `patterns` the channel patterns; `channels`
/// each channel in force whose claims read; `gates` is
/// none too where the checkout holds no policy of sluice's, and has no gate
/// and no verdict.
#[derive(Clone, Copy, Debug, Default)]
pub struct Parts<'a> {
    pub declarations: Option<&'a Declarations>,
    pub claims: Option<&'a [RequiredClaim]>,
    pub kept: Option<Keeping>,
    pub patterns: Option<&'a [ChannelPattern]>,
    pub channels: &'a [ChannelId],
    pub signers: Option<&'a [NamedSigner]>,
    pub gates: Option<&'a Gates>,
}

/// Each rule of the outputs, the gates, the acceptance, the keeping time, the
/// channel patterns, the channels' slugs, the prerelease word and the signers that `parts` breaks, in
/// that order, a rule passed over where a part it rests on is none. The verdicts that no landing gives are
/// [`not_given`]'s.
pub fn broken(parts: Parts<'_>) -> Vec<Broken> {
    let mut found = Vec::new();
    if let Some(declarations) = parts.declarations {
        found.extend(outputs(declarations));
        if let Some(gates) = parts.gates {
            found.extend(gates_of(declarations, gates));
            if let Some(claims) = parts.claims {
                found.extend(acceptance(declarations, claims));
            }
        }
    }
    found.extend(parts.kept.and_then(keeping));
    let patterns = parts.patterns.unwrap_or_default();
    found.extend(patterns.iter().filter_map(bolts));
    found.extend(slugs(patterns, parts.channels));
    if let Some(declarations) = parts.declarations {
        found.extend(prerelease(&declarations.rule, patterns));
    }
    if let Some(signers) = parts.signers {
        found.extend(signers_of(signers, parts.gates));
    }
    found
}

/// `names` as words list them: `a`, `a and b`, `a, b and c`.
pub fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [before @ .., last] => format!("{} and {last}", before.join(", ")),
    }
}

/// Each output a component names, once each, in the components' order.
fn named_outputs(declarations: &Declarations) -> Vec<&OutputName> {
    let mut named = Vec::new();
    for output in declarations.components.iter().flat_map(|c| &c.outputs) {
        if !named.contains(&output) {
            named.push(output);
        }
    }
    named
}

/// Each task that makes an output a component names, with the outputs it
/// makes, in the order the components name them. An output with no task is
/// [`outputs`]' to refuse.
fn tasks(declarations: &Declarations) -> Vec<(&str, Vec<&str>)> {
    let mut tasks: Vec<(&str, Vec<&str>)> = Vec::new();
    for output in named_outputs(declarations) {
        let Some(task) = declarations.tasks.get(output) else {
            continue;
        };
        match tasks.iter_mut().find(|(named, _)| *named == task.as_str()) {
            Some((_, made)) => made.push(output.as_str()),
            None => tasks.push((task.as_str(), vec![output.as_str()])),
        }
    }
    tasks
}

/// `pattern`, where its `branches` names others than bolts: no version is made of
/// such a branch, so nothing would move its channel.
fn bolts(pattern: &ChannelPattern) -> Option<Broken> {
    if pattern.branches.of_bolts() {
        return None;
    }
    Some(Broken {
        file: POLICY_FILE.into(),
        entry: channels_table(&pattern.followed()),
        words: format!(
            "branches = \"{}\" names branches that are neither main nor bolts, and timber makes \
             versions of main and of bolts alone: write branches = \"bolt/*\", or take the table \
             out",
            pattern.branches
        ),
        claim: VERSIONS_CLAIM,
    })
}

/// The table of `channel`, or of the pattern that it names, as a file heads it.
fn channels_table(channel: &ChannelId) -> String {
    let component = channel.component.as_ref();
    let of = component.map_or_else(String::new, |c| format!("{}.", key(c.as_str())));
    format!("[channels.{of}{}]", key(channel.name.as_str()))
}

/// Each of `channels`, and each of `patterns`, whose `{{channel_slug}}` a branch
/// of another pattern can have: at a place that the slug names, one would go out
/// over the other.
fn slugs(patterns: &[ChannelPattern], channels: &[ChannelId]) -> Vec<Broken> {
    let declared = channels.iter().map(|c| (channels_table(c), c.clone()));
    let made = patterns
        .iter()
        .map(|p| (channels_table(&p.followed()), p.sample()));
    declared
        .chain(made)
        .filter_map(|(entry, channel)| {
            let meets = |p: &ChannelPattern| Some((p.followed(), p.of_one_slug_with(&channel)?));
            let (pattern, other) = patterns.iter().find_map(meets)?;
            Some(Broken {
                file: POLICY_FILE.into(),
                entry,
                words: format!(
                    "{} and {}, which {} can make, have one {{{{{CHANNEL_SLUG}}}}}, {}, so one could \
                     go out over the other: give one of the two tables another name",
                    channel.name,
                    other.name,
                    channels_table(&pattern),
                    channel.name.slug()
                ),
                claim: PREVIEWS_CLAIM,
            })
        })
        .collect()
}

/// The word that `rule` gives main's prereleases, where a channel of `patterns`
/// takes bolts and the word does not sort after a bolt's `bolt`: npm and Cargo
/// order by semantic version precedence alone, and take a bolt's version for
/// newer than main's of the same number.
fn prerelease(rule: &VersionRule, patterns: &[ChannelPattern]) -> Option<Broken> {
    let word = &rule.prerelease;
    // A number sorts before every word, and a word by its bytes.
    let first = word.split('.').next().unwrap_or_default();
    let number = first.bytes().all(|b| b.is_ascii_digit());
    if !(number || first <= BOLT) || !patterns.iter().any(|p| p.branches.of_bolts()) {
        return None;
    }
    let works = VersionRule::default().prerelease;
    Some(Broken {
        file: POLICY_FILE.into(),
        entry: "[version]".into(),
        words: format!(
            "prerelease = \"{word}\" does not sort after {BOLT}, so npm and Cargo take a bolt's \
             version for newer than main's of the same number: write prerelease = \"{works}\", \
             or take the line out"
        ),
        claim: VERSIONS_CLAIM,
    })
}

/// Each output packed as anything but a file, and each with no task.
fn outputs(declarations: &Declarations) -> Vec<Broken> {
    let broken = |entry: String, words: String| Broken {
        file: POLICY_FILE.into(),
        entry,
        words,
        claim: OUTPUTS_CLAIM,
    };
    let mut found = Vec::new();
    for component in &declarations.components {
        let packed = declarations.projections.get(&component.name);
        for output in &component.outputs {
            let does = match packed.and_then(|p| p.get(output)) {
                Some(ecosystem) if ecosystem.as_str() == FILE => continue,
                Some(ecosystem) => format!("packs {output} as {ecosystem}"),
                None => format!("names no projection of {output}"),
            };
            found.push(broken(
                format!("component {}", component.name),
                format!(
                    "{does}, and an output is packed as a file: write projections = {{ {} = \"{FILE}\" }}",
                    key(output.as_str())
                ),
            ));
        }
    }
    for output in named_outputs(declarations) {
        if !declarations.tasks.contains_key(output) {
            found.push(broken(
                format!("[build.outputs.{}]", key(output.as_str())),
                format!(
                    "names no task that makes {output}, so no gate builds it before a publish: write task = \"<the task that makes it>\""
                ),
            ));
        }
    }
    found
}

/// Each output's task that main's gate or a bolt's does not require by its
/// name, and main with no gate at all.
fn gates_of(declarations: &Declarations, gates: &Gates) -> Vec<Broken> {
    if named_outputs(declarations).is_empty() {
        return Vec::new();
    }
    let broken = |entry: String, words: String| Broken {
        file: SLUICE_FILE.into(),
        entry,
        words,
        claim: GATES_CLAIM,
    };
    let lacks = |gate: &Gate, why: &str| -> Vec<Broken> {
        let tagged = gate.require.iter().any(|check| check.starts_with('#'));
        tasks(declarations)
            .into_iter()
            .filter(|(task, _)| !gate.require.iter().any(|check| check == task))
            .map(|(task, made)| {
                let verb = if made.len() == 1 { "makes" } else { "make" };
                let which = if made.len() == 1 {
                    "which"
                } else {
                    "whose runs"
                };
                let tag = if tagged {
                    format!("; a tag counts for no task, so name {task} beside the tag")
                } else {
                    String::new()
                };
                broken(
                    gate.table(),
                    format!(
                        "requires no {task}, {which} {verb} {}, and {why}{tag}",
                        listed(&made)
                    ),
                )
            })
            .collect()
    };
    let mut found = match &gates.main {
        Some(gate) => lacks(gate, "a version carries the files that its own merge built"),
        None => vec![broken(
            "[branches.main]".into(),
            "is not written, and no other table gives main a gate, which requires the task of each output".into(),
        )],
    };
    for bolt in &gates.bolts {
        found.extend(lacks(
            bolt,
            "a bolt's version carries each output that main's carries",
        ));
    }
    found
}

/// Each output's task whose verdict acceptance does not require, and
/// acceptance that requires no provenance.
fn acceptance(declarations: &Declarations, claims: &[RequiredClaim]) -> Vec<Broken> {
    let broken = |words: String| Broken {
        file: POLICY_FILE.into(),
        entry: "[acceptance]".into(),
        words,
        claim: ACCEPTANCE_CLAIM,
    };
    let asks = |task: &str| {
        claims.iter().any(|claim| {
            claim.kind == ClaimKind::Verdict
                && claim.check.as_ref().is_some_and(|c| c.as_str() == task)
        })
    };
    if named_outputs(declarations).is_empty() {
        return Vec::new();
    }
    let mut found: Vec<Broken> = tasks(declarations)
        .into_iter()
        .filter(|(task, _)| !asks(task))
        .map(|(task, made)| {
            broken(format!(
                "requires no verdict of {task}, the task of {}, and each output is asked its own task's verdict",
                listed(&made)
            ))
        })
        .collect();
    if !claims.iter().any(|c| c.kind == ClaimKind::Provenance) {
        found.push(broken(
            "requires no provenance, which tells the output each artifact is of".into(),
        ));
    }
    found
}

/// What a part of the policy requires: the claims of `[acceptance]`, of
/// `[layout]` and of each channel in force, each empty where it writes none or
/// could not be read, whose own refusal then stands.
#[derive(Clone, Copy, Debug, Default)]
pub struct Requires<'a> {
    pub acceptance: &'a [RequiredClaim],
    pub layout: &'a [RequiredClaim],
    pub channels: &'a [(ChannelId, Vec<RequiredClaim>)],
}

/// A verdict that the policy requires and that no landing can give: the entry
/// that requires it, the check, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotGiven {
    pub entry: String,
    pub check: String,
    pub of_channels: bool,
    /// Why timber cannot read whether the check makes files; none where it
    /// makes none.
    pub unread: Option<String>,
}

impl NotGiven {
    /// The refusal of the line, and the way on.
    pub fn words(&self) -> String {
        let check = &self.check;
        let line = format!("{{ kind = \"verdict\", check = \"{check}\" }}");
        let later = if self.of_channels {
            "; a check that runs after the release is required with kind = \"check\""
        } else {
            ""
        };
        match &self.unread {
            None => format!(
                "requires {line}, and {check} makes no file, so no landing names a signed result \
                 of it and no release carries one: take that line out, since the merge queue has \
                 judged {check} already, before the landing{later}"
            ),
            Some(why) => format!(
                "requires {line}, and timber cannot read whether {check} makes files, without \
                 which no landing names a signed result of it: {why}; take that line out, since \
                 the merge queue judges each check of its gate before the landing{later}"
            ),
        }
    }

    /// The refusal as a rule of a release, where the check makes no file.
    pub fn broken(&self) -> Broken {
        Broken {
            file: POLICY_FILE.into(),
            entry: self.entry.clone(),
            words: self.words(),
            claim: RESULTS_CLAIM,
        }
    }
}

/// Each verdict that `requires` asks of a check that makes no file, or of one
/// that timber cannot read, once for `[acceptance]`, once for `[layout]` and
/// once for the channels together, in that order. `makes` says what a check
/// makes, and is not asked of the task of an output, which makes that output.
pub fn not_given(
    declarations: &Declarations,
    requires: Requires<'_>,
    makes: &dyn Fn(&str) -> Makes,
) -> Vec<NotGiven> {
    let checks = |claims: &[RequiredClaim]| -> Vec<String> {
        let mut checks: Vec<String> = Vec::new();
        for claim in claims.iter().filter(|c| c.kind == ClaimKind::Verdict) {
            let Some(check) = claim.check.as_ref().map(|check| check.as_str()) else {
                continue;
            };
            let makes_an_output = declarations.tasks.values().any(|t| t.as_str() == check);
            if !makes_an_output && !checks.iter().any(|held| held == check) {
                checks.push(check.to_string());
            }
        }
        checks
    };
    let mut asked: Vec<(String, String, bool)> = Vec::new();
    for (table, claims) in [
        ("[acceptance]", requires.acceptance),
        ("[layout]", requires.layout),
    ] {
        asked.extend(checks(claims).into_iter().map(|c| (table.into(), c, false)));
    }
    let mut by_check: Vec<(String, Vec<String>)> = Vec::new();
    for (channel, claims) in requires.channels {
        for check in checks(claims) {
            match by_check.iter_mut().find(|(named, _)| *named == check) {
                Some((_, by)) => by.push(channel.to_string()),
                None => by_check.push((check, vec![channel.to_string()])),
            }
        }
    }
    asked.extend(by_check.into_iter().map(|(check, by)| {
        let by: Vec<&str> = by.iter().map(String::as_str).collect();
        (format!("channel {}", listed(&by)), check, true)
    }));
    asked
        .into_iter()
        .filter_map(|(entry, check, of_channels)| {
            let unread = match makes(&check) {
                Makes::Files => return None,
                Makes::NoFile => None,
                Makes::Unread(why) => Some(why),
            };
            Some(NotGiven {
                entry,
                check,
                of_channels,
                unread,
            })
        })
        .collect()
}

/// A keeping time of fewer than [`FEWEST_DAYS`] days.
fn keeping(kept: Keeping) -> Option<Broken> {
    (kept.seconds < FEWEST_DAYS * 86_400).then(|| Broken {
        file: POLICY_FILE.into(),
        entry: "[cache]".into(),
        words: format!(
            "expire_after = \"{}\" removes a check's files while a release can still name them: \
             write \"{FEWEST_DAYS}d\" or more, or leave expire_after out for the given time",
            length_of_time(kept.seconds)
        ),
        claim: KEEPING_CLAIM,
    })
}

/// A signer's listing that is a workflow of GitHub Actions, taken apart:
/// the repository's address, the workflow's path in it, and the ref, none
/// where the listing names none.
struct Listing<'a> {
    repository: &'a str,
    path: &'a str,
    at: Option<&'a str>,
}

/// The workflow `signer` is listed as; none for a key's or a member's
/// listing, which is the repository's own choice.
fn workflow_of(signer: &NamedSigner) -> Option<Listing<'_>> {
    let text = signer.verified_by.as_str();
    if signer.root.is_some() || !means_workflow(text) {
        return None;
    }
    let (text, at) = match text.split_once('@') {
        Some((text, at)) => (text, Some(at)),
        None => (text, None),
    };
    let cut = text.find("/.github/workflows/")?;
    Some(Listing {
        repository: &text[..cut],
        path: &text[cut + 1..],
        at,
    })
}

/// The path of the workflow that `signer` is listed as, as the listing
/// writes it; none where it is listed as none.
pub fn workflow_path(signer: &NamedSigner) -> Option<&str> {
    workflow_of(signer).map(|listing| listing.path)
}

/// Whether `signers` list a workflow `timber.yml`.
pub fn signs_as_timber_yml(signers: &[NamedSigner]) -> Option<&NamedSigner> {
    signers
        .iter()
        .find(|signer| workflow_path(signer) == Some(TIMBER_YML))
}

/// Each workflow signer that is not the workflow that signs its kind, and
/// each at another ref than main's. With no `gates` there is no verdict, so
/// a signer of verdicts alone is not judged.
fn signers_of(signers: &[NamedSigner], gates: Option<&Gates>) -> Vec<Broken> {
    let publishes = |signer: &NamedSigner| {
        signer
            .kinds
            .iter()
            .any(|k| matches!(k, ClaimKind::Provenance | ClaimKind::Promotion))
    };
    let repositories: Vec<&str> = signers
        .iter()
        .filter_map(workflow_of)
        .filter(|w| w.path == TIMBER_YML)
        .map(|w| w.repository)
        .collect();
    let mut found = Vec::new();
    for signer in signers {
        let Some(listing) = workflow_of(signer) else {
            continue;
        };
        let mut broken = |words: String| {
            found.push(Broken {
                file: POLICY_FILE.into(),
                entry: format!("[signers.{}]", key(signer.id.as_str())),
                words,
                claim: SIGNERS_CLAIM,
            })
        };
        if publishes(signer) && listing.path != TIMBER_YML {
            broken(format!(
                "claims a provenance or a promotion as {}, and {TIMBER_YML} alone publishes and promotes",
                listing.path
            ));
        }
        let claims_verdict = signer.kinds.contains(&ClaimKind::Verdict);
        if let (true, Some(gates)) = (claims_verdict, gates) {
            let pools: Vec<String> = gates
                .pools
                .iter()
                .map(|pool| format!("{} signs as {}@{}", pool.pool, pool.workflow, pool.at))
                .collect();
            if !gates.pools.iter().any(|pool| pool.workflow == listing.path) {
                let pools: Vec<&str> = pools.iter().map(String::as_str).collect();
                let which = if pools.is_empty() {
                    format!("no pool of {SLUICE_FILE} signs as a workflow")
                } else {
                    format!("of {SLUICE_FILE}'s pools, {}", listed(&pools))
                };
                broken(format!("claims a verdict as {}, and {which}", listing.path));
            } else if !repositories.is_empty() && !repositories.contains(&listing.repository) {
                broken(format!(
                    "claims a verdict as a workflow of {}, and {TIMBER_YML}'s signer is of {}",
                    listing.repository,
                    listed(&repositories)
                ));
            }
        }
        let judged = gates.is_some() || !claims_verdict || signer.kinds.len() > 1;
        if let Some(at) = listing.at.filter(|at| judged && *at != MAIN_REF) {
            broken(format!(
                "names {} at {at}, and a workflow signs at {MAIN_REF}, or is listed with no ref",
                listing.path
            ));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use timber_seams::{
        AskedOf, BranchPattern, BuildTask, ChannelName, Check, Component, ComponentName, Ecosystem,
        Root, SignerId,
    };

    use super::super::gates::PoolWorkflow;
    use super::*;

    const ARCHIVE: &str = "web.tar.gz";
    const TIMBER: &str = "https://github.com/acme/web/.github/workflows/timber.yml";
    const SLUICE: &str = "https://github.com/acme/web/.github/workflows/sluice.yml";

    /// The component `web`, its one output [`ARCHIVE`] packed as a file and
    /// made by `web:dist`.
    fn web() -> Declarations {
        with_outputs(&[(ARCHIVE, Some("file"), Some("web:dist"))])
    }

    /// The component `web` of `outputs`, each with its projection and its
    /// task.
    fn with_outputs(outputs: &[(&str, Option<&str>, Option<&str>)]) -> Declarations {
        let name = ComponentName::new("web");
        let output = |o: &str| OutputName::new(o);
        Declarations {
            components: vec![Component {
                name: name.clone(),
                outputs: outputs.iter().map(|(o, _, _)| output(o)).collect(),
                paths: vec!["site/**".into()],
                prefix: "site-v".into(),
            }],
            tasks: outputs
                .iter()
                .filter_map(|(o, _, task)| Some((output(o), BuildTask::new((*task)?))))
                .collect(),
            projections: BTreeMap::from([(
                name,
                outputs
                    .iter()
                    .filter_map(|(o, packed, _)| Some((output(o), Ecosystem::new((*packed)?))))
                    .collect(),
            )]),
            ..Declarations::one_component()
        }
    }

    fn gate(pattern: &str, require: &[&str]) -> Gate {
        Gate {
            pattern: pattern.into(),
            require: require.iter().map(|r| r.to_string()).collect(),
        }
    }

    /// main's gate and `bolt/*`'s, with a pool that signs as `sluice.yml`.
    fn gates(main: &[&str], bolt: &[&str]) -> Gates {
        Gates {
            main: Some(gate("main", main)),
            bolts: vec![gate("bolt/*", bolt)],
            pools: vec![PoolWorkflow {
                pool: "forge".into(),
                workflow: ".github/workflows/sluice.yml".into(),
                at: MAIN_REF.into(),
            }],
            runner: Some("moon".into()),
            command: None,
        }
    }

    fn claim(kind: ClaimKind, check: Option<&str>) -> RequiredClaim {
        RequiredClaim {
            kind,
            check: check.map(Check::new),
            installation: None,
            suite: None,
            soak_time: None,
            signers: vec![],
            asked_of: AskedOf::Every,
        }
    }

    fn accepts(task: &str) -> Vec<RequiredClaim> {
        vec![
            claim(ClaimKind::Provenance, None),
            claim(ClaimKind::Verdict, Some(task)),
        ]
    }

    fn signer(id: &str, verified_by: &str, kinds: &[ClaimKind]) -> NamedSigner {
        NamedSigner {
            id: SignerId::new(id),
            verified_by: verified_by.into(),
            kinds: kinds.to_vec(),
            checks: vec![],
            root: None,
            installations: None,
            machines: None,
        }
    }

    /// The signers that a repository of the family lists.
    fn signers() -> Vec<NamedSigner> {
        vec![
            signer(
                "main",
                &format!("{TIMBER}@{MAIN_REF}"),
                &[ClaimKind::Provenance, ClaimKind::Promotion],
            ),
            signer(
                "forge",
                &format!("{SLUICE}@{MAIN_REF}"),
                &[ClaimKind::Verdict],
            ),
        ]
    }

    /// The one refusal of `found`, which names each of `named`.
    fn one(found: Vec<Broken>, file: &str, entry: &str, named: &[&str]) {
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].file, file);
        assert_eq!(found[0].entry, entry);
        for named in named {
            assert!(found[0].words.contains(named), "{}", found[0]);
        }
    }

    // Requirement: Each output that a component names is packed as a file
    // and names its task

    #[test]
    fn an_output_with_no_projection_or_another_is_refused() {
        let none = with_outputs(&[(ARCHIVE, None, Some("web:dist"))]);
        one(
            outputs(&none),
            POLICY_FILE,
            "component web",
            &[ARCHIVE, "file"],
        );
        let npm = with_outputs(&[(ARCHIVE, Some("npm"), Some("web:dist"))]);
        one(
            outputs(&npm),
            POLICY_FILE,
            "component web",
            &[ARCHIVE, "as npm", "file"],
        );
    }

    #[test]
    fn an_output_with_no_task_is_refused_naming_its_table() {
        let none = with_outputs(&[(ARCHIVE, Some("file"), None)]);
        one(
            outputs(&none),
            POLICY_FILE,
            "[build.outputs.\"web.tar.gz\"]",
            &[ARCHIVE],
        );
    }

    #[test]
    fn a_component_with_no_output_breaks_no_rule() {
        let parts = Parts {
            declarations: Some(&with_outputs(&[])),
            claims: Some(&[]),
            signers: Some(&[]),
            gates: Some(&Gates::default()),
            ..Parts::default()
        };
        assert_eq!(broken(parts), []);
    }

    // Requirement: A channel pattern names bolts alone

    /// The pattern `lts/*` of `component`, moved by `branches`.
    fn pattern(component: Option<&str>, branches: &str) -> ChannelPattern {
        ChannelPattern {
            component: component.map(ComponentName::new),
            name: "lts/*".into(),
            branches: BranchPattern::new(branches),
        }
    }

    #[test]
    fn a_pattern_of_branches_that_are_no_bolts_is_refused_naming_its_table_and_key() {
        let judged = |component, branches: &str| {
            let patterns = [pattern(component, branches)];
            broken(Parts {
                patterns: Some(&patterns),
                ..Parts::default()
            })
        };
        for (component, entry) in [
            (None, "[channels.\"lts/*\"]"),
            (Some("api"), "[channels.api.\"lts/*\"]"),
        ] {
            one(
                judged(component, "release/*"),
                POLICY_FILE,
                entry,
                &["branches = \"release/*\"", "neither main nor bolts"],
            );
        }
        for (branches, breaks) in [
            ("bolt/*", 0),
            ("bolt/web/*", 0),
            ("bolts/*", 1),
            ("teams/bolt/*", 1),
        ] {
            assert_eq!(judged(None, branches).len(), breaks, "{branches}");
        }
    }

    // Requirement: timber check refuses a channel whose slug a pattern's can be

    /// What the channels `declared` of `web` break beside the patterns `named`.
    fn beside(named: &[&str], declared: &[&str]) -> Vec<Broken> {
        let web = Some(ComponentName::new("web"));
        let patterns: Vec<ChannelPattern> = named
            .iter()
            .map(|name| ChannelPattern {
                component: web.clone(),
                name: name.to_string(),
                branches: BranchPattern::new("bolt/*"),
            })
            .collect();
        let channels: Vec<ChannelId> = declared
            .iter()
            .map(|name| ChannelId::new(web.clone(), ChannelName::new(*name)))
            .collect();
        broken(Parts {
            patterns: Some(&patterns),
            channels: &channels,
            ..Parts::default()
        })
    }

    #[test]
    fn a_channel_whose_slug_a_bolts_can_be_is_refused_naming_both() {
        one(
            beside(&["alpha/*"], &["beta", "alpha-x", "stable"]),
            POLICY_FILE,
            "[channels.web.alpha-x]",
            &["alpha/x", "[channels.web.\"alpha/*\"]", "{{channel_slug}}"],
        );
        one(
            beside(&["alpha/*", "alpha-b/*"], &["beta"]),
            POLICY_FILE,
            "[channels.web.\"alpha-b/*\"]",
            &["alpha/b-x", "[channels.web.\"alpha/*\"]"],
        );
        // `alpha/x` by hand is the pattern's own channel, and a slug that lost
        // something ends in a hash of the whole name.
        for apart in ["alpha/x", "alpha", "alphax", "alpha-", "Alpha-x"] {
            assert_eq!(beside(&["alpha/*"], &[apart]), [], "{apart}");
        }
        assert_eq!(beside(&["alpha/*", "lts/*"], &["beta"]), []);
    }

    // Requirement: Main's prereleases sort after a bolt's version

    /// What the word `word` for main's prereleases breaks beside `patterns`.
    fn named(word: &str, patterns: &[ChannelPattern]) -> Vec<Broken> {
        let mut declared = web();
        declared.rule.prerelease = word.into();
        broken(Parts {
            declarations: Some(&declared),
            patterns: Some(patterns),
            ..Parts::default()
        })
    }

    /// Refused exactly where semantic version precedence puts main's first
    /// prerelease before a bolt's version of the number.
    #[test]
    fn a_prerelease_word_that_sorts_before_a_bolts_is_refused_naming_one_that_works() {
        let bolts = [pattern(None, "bolt/*")];
        let bolt = semver::Version::parse("1.4.0-bolt.x.1").unwrap();
        for (word, breaks) in [
            ("alpha", true),
            ("beta", true),
            ("beta.x", true),
            ("RC", true),
            ("7", true),
            ("bolt", true),
            ("bolts", false),
            ("canary", false),
            ("dev", false),
            ("next", false),
            ("pre", false),
            ("rc", false),
        ] {
            let mains = semver::Version::parse(&format!("1.4.0-{word}.1")).unwrap();
            assert_eq!(mains < bolt, breaks, "{word}");
            let found = named(word, &bolts);
            if breaks {
                let written = format!("prerelease = \"{word}\"");
                let way_out = ["bolt", "prerelease = \"pre\""];
                let named = [&[written.as_str()][..], &way_out[..]].concat();
                one(found, POLICY_FILE, "[version]", &named);
            } else {
                assert_eq!(found, [], "{word}");
            }
        }
    }

    #[test]
    fn a_prerelease_word_is_any_where_no_channel_takes_bolts() {
        assert_eq!(named("alpha", &[]), []);
        // The pattern is refused for its branches, and the word is not.
        let found = named("alpha", &[pattern(None, "release/*")]);
        one(found, POLICY_FILE, "[channels.\"lts/*\"]", &["release/*"]);
    }

    // Requirement: Main's gate and each bolt's gate require each output's
    // task

    #[test]
    fn a_bolt_that_builds_less_than_main_is_refused_and_main_is_not() {
        let gates = gates(&["#check-static", "web:dist"], &["#check-static"]);
        one(
            gates_of(&web(), &gates),
            SLUICE_FILE,
            "[branches.\"bolt/*\"]",
            &["web:dist", ARCHIVE],
        );
    }

    #[test]
    fn a_gate_with_no_tag_is_refused_in_the_words_of_the_design() {
        let found = gates_of(&web(), &gates(&["web:dist"], &["web:check"]));
        assert_eq!(
            found[0].to_string(),
            ".config/sluice.toml: [branches.\"bolt/*\"]: requires no web:dist, which makes \
             web.tar.gz, and a bolt's version carries each output that main's carries \
             (a-bolts-merge-builds-the-same-files-as-a-merge-into-main)"
        );
    }

    #[test]
    fn a_tag_counts_for_no_task_and_the_refusal_says_so() {
        let found = gates_of(&web(), &gates(&["#check-binary"], &["web:dist"]));
        one(
            found,
            SLUICE_FILE,
            "[branches.main]",
            &["web:dist", "a tag counts for no task", "beside the tag"],
        );
    }

    #[test]
    fn no_gate_for_main_is_refused_naming_main() {
        let gates = Gates {
            main: None,
            ..gates(&[], &["web:dist"])
        };
        one(
            gates_of(&web(), &gates),
            SLUICE_FILE,
            "[branches.main]",
            &["main"],
        );
    }

    #[test]
    fn a_task_that_makes_two_outputs_is_one_refusal_naming_both() {
        let both = with_outputs(&[
            ("a.tar.gz", Some("file"), Some("web:dist")),
            ("b.tar.gz", Some("file"), Some("web:dist")),
        ]);
        one(
            gates_of(&both, &gates(&["web:dist"], &[])),
            SLUICE_FILE,
            "[branches.\"bolt/*\"]",
            &["a.tar.gz and b.tar.gz"],
        );
    }

    // Requirement: The acceptance asks each output its own task's verdict

    #[test]
    fn another_tasks_verdict_is_refused_naming_the_outputs_own() {
        let found = acceptance(&web(), &accepts("web:check"));
        one(found, POLICY_FILE, "[acceptance]", &["web:dist", ARCHIVE]);
    }

    // Requirement: The policy asks no verdict of a check that makes no file

    /// The channel `name` of `web`, which requires the verdict of `check`.
    fn requires(name: &str, check: &str) -> (ChannelId, Vec<RequiredClaim>) {
        let web = Some(ComponentName::new("web"));
        let channel = ChannelId::new(web, ChannelName::new(name));
        (channel, vec![claim(ClaimKind::Verdict, Some(check))])
    }

    /// `web:docs` makes a file, `api:lint` is not read, and any other check
    /// makes none.
    fn makes(check: &str) -> Makes {
        match check {
            "web:docs" => Makes::Files,
            "api:lint" => Makes::Unread("no folder of api".into()),
            "web:dist" => panic!("an output's own task is asked about"),
            _ => Makes::NoFile,
        }
    }

    #[test]
    fn each_part_that_asks_for_a_check_that_makes_no_file_is_named_once() {
        let mut claims = accepts("web:dist");
        for check in ["web:docs", "web:lint", "web:lint"] {
            claims.push(claim(ClaimKind::Verdict, Some(check)));
        }
        let later = claim(ClaimKind::Check, Some("web:browser-suite"));
        let channels = [
            requires("stable", "web:lint"),
            requires("lts", "web:lint"),
            requires("live", "web:dist"),
            (requires("next", "").0, vec![later]),
        ];
        let found = not_given(
            &web(),
            Requires {
                acceptance: &claims,
                layout: &claims,
                channels: &channels,
            },
            &makes,
        );
        let entries: Vec<&str> = found.iter().map(|f| f.entry.as_str()).collect();
        let channels = "channel web/stable and web/lts";
        assert_eq!(entries, ["[acceptance]", "[layout]", channels]);
        for one in &found {
            assert_eq!((one.check.as_str(), &one.unread), ("web:lint", &None));
            assert_eq!(one.words().contains("kind = \"check\""), one.of_channels);
        }
    }

    #[test]
    fn a_check_that_cannot_be_read_is_said_as_such() {
        let claims = [claim(ClaimKind::Verdict, Some("api:lint"))];
        let requires = Requires {
            acceptance: &claims,
            ..Requires::default()
        };
        let found = not_given(&with_outputs(&[]), requires, &makes);
        assert_eq!(found.len(), 1, "{found:?}");
        let words = found[0].words();
        assert!(
            words.contains("cannot read whether api:lint makes files"),
            "{words}"
        );
        assert!(words.contains("no folder of api"), "{words}");
        assert!(!words.contains("makes no file"), "{words}");
    }

    fn kept(days: u64) -> Keeping {
        Keeping {
            seconds: days * 86_400,
            given: false,
        }
    }

    #[test]
    fn acceptance_with_no_provenance_is_refused() {
        one(
            acceptance(&web(), &[claim(ClaimKind::Verdict, Some("web:dist"))]),
            POLICY_FILE,
            "[acceptance]",
            &["provenance"],
        );
        assert_eq!(acceptance(&web(), &accepts("web:dist")), []);
    }

    // Requirement: Each workflow signer is the workflow that signs its kind

    fn judged(signer: NamedSigner) -> Vec<Broken> {
        signers_of(&[signer], Some(&gates(&[], &[])))
    }

    #[test]
    fn another_workflow_that_publishes_is_refused() {
        let publish = "https://github.com/acme/web/.github/workflows/publish.yml@refs/heads/main";
        for kind in [ClaimKind::Provenance, ClaimKind::Promotion] {
            one(
                judged(signer("main", publish, &[kind])),
                POLICY_FILE,
                "[signers.main]",
                &["publish.yml", "timber.yml"],
            );
        }
    }

    #[test]
    fn a_verdict_of_a_workflow_that_no_pool_signs_as_is_refused() {
        let ci = "https://github.com/acme/web/.github/workflows/ci.yml";
        let forge = signer("forge", ci, &[ClaimKind::Verdict]);
        one(
            judged(forge.clone()),
            POLICY_FILE,
            "[signers.forge]",
            &[
                ".github/workflows/ci.yml",
                ".github/workflows/sluice.yml",
                "forge",
            ],
        );
        one(
            signers_of(std::slice::from_ref(&forge), Some(&Gates::default())),
            POLICY_FILE,
            "[signers.forge]",
            &["no pool"],
        );
    }

    #[test]
    fn a_pools_workflow_of_another_repository_is_refused() {
        let mut signers = signers();
        signers[1].verified_by = SLUICE.replace("acme/web", "acme/other");
        let gates = gates(&[], &[]);
        one(
            signers_of(&signers, Some(&gates)),
            POLICY_FILE,
            "[signers.forge]",
            &["acme/other", "acme/web"],
        );
        // With no signer of timber.yml there is no address to compare.
        assert_eq!(signers_of(&signers[1..], Some(&gates)), []);
    }

    #[test]
    fn another_branchs_ref_is_refused_and_a_listing_with_none_passes() {
        let at = |listing: String| judged(signer("main", &listing, &[ClaimKind::Provenance]));
        one(
            at(format!("{TIMBER}@refs/heads/release")),
            POLICY_FILE,
            "[signers.main]",
            &["refs/heads/release", "refs/heads/main"],
        );
        assert_eq!(at(TIMBER.into()), []);
        assert_eq!(at(format!("{TIMBER}@{MAIN_REF}")), []);
    }

    #[test]
    fn a_hosts_key_and_a_members_listing_pass() {
        let key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOv sluice@laptop";
        assert_eq!(judged(signer("sluice", key, &[ClaimKind::Verdict])), []);
        let member = NamedSigner {
            root: Some(Root {
                name: "acme".into(),
                domain: timber_seams::Digest::of(b"the first entry"),
            }),
            ..signer(
                "casey",
                &format!("{}@acme", timber_seams::Digest::of(b"casey")),
                &[ClaimKind::Promotion],
            )
        };
        assert_eq!(judged(member), []);
    }

    // Requirement: timber check reads sluice's policy as sluice reads it

    #[test]
    fn a_checkout_with_no_merge_queue_has_no_gate_and_no_verdict() {
        let ci = "https://github.com/acme/web/.github/workflows/ci.yml@refs/heads/next";
        let verdicts = [signer("forge", ci, &[ClaimKind::Verdict])];
        let parts = Parts {
            declarations: Some(&web()),
            claims: Some(&[]),
            signers: Some(&verdicts),
            ..Parts::default()
        };
        assert_eq!(broken(parts), []);
    }

    // Requirement: timber check refuses each rule of a release that a
    // checkout breaks

    #[test]
    fn each_break_is_said_in_the_order_of_the_rules_and_hides_no_other() {
        let declarations = with_outputs(&[
            ("a.tar.gz", Some("npm"), None),
            (ARCHIVE, Some("file"), Some("web:dist")),
        ]);
        let publish = "https://github.com/acme/web/.github/workflows/publish.yml";
        let signers = [signer("main", publish, &[ClaimKind::Provenance])];
        let gates = gates(&["web:dist"], &[]);
        let claims = accepts("web:check");
        let patterns = [pattern(None, "release/*")];
        let all = Parts {
            channels: &[],
            declarations: Some(&declarations),
            claims: Some(&claims),
            signers: Some(&signers),
            gates: Some(&gates),
            kept: Some(kept(13)),
            patterns: Some(&patterns),
        };
        let entries =
            |parts| -> Vec<String> { broken(parts).into_iter().map(|b| b.entry).collect() };
        assert_eq!(
            entries(all),
            [
                "component web",
                "[build.outputs.\"a.tar.gz\"]",
                "[branches.\"bolt/*\"]",
                "[acceptance]",
                "[cache]",
                "[channels.\"lts/*\"]",
                "[signers.main]",
            ]
        );
        // A part that could not be read passes over the rules on it alone.
        let unread = Parts {
            declarations: None,
            ..all
        };
        let left = ["[cache]", "[channels.\"lts/*\"]", "[signers.main]"];
        assert_eq!(entries(unread), left);
        let unread = Parts {
            claims: None,
            signers: None,
            kept: None,
            patterns: None,
            ..all
        };
        assert_eq!(entries(unread).len(), 3);
    }

    // Requirement: A repository's own choices are not checked again

    /// The prefix of [`web`] is the repository's own, and no rule reads the
    /// systems of a task or of a signer: sluice's policy is read without
    /// them.
    #[test]
    fn a_policy_that_breaks_no_rule_passes_whatever_it_chooses() {
        let (web, claims, signers) = (web(), accepts("web:dist"), signers());
        for system in ["linux-x64", "linux-arm64"] {
            let text = format!(
                "[systems]\nlinux-x64 = {{ os = \"linux\", arch = \"x86_64\" }}\n\
                 linux-arm64 = {{ os = \"linux\", arch = \"aarch64\" }}\n\n\
                 [signers.forge]\ngithub = {{ workflow = \".github/workflows/sluice.yml\" }}\n\
                 systems = [\"{system}\"]\n\n\
                 [pools.forge]\ngithub = {{ workflow = \".github/workflows/sluice.yml\" }}\n\
                 signer = \"forge\"\nrunners = {{ {system} = \"ubuntu\" }}\n\n\
                 [branches.\"bolt/*\"]\nrequired = [\"web:dist\"]\nsystems = [\"{system}\"]\n\n\
                 [branches.main]\nrequired = [\"web:dist\"]\nsystems = [\"{system}\"]\n"
            );
            let gates = super::super::gates::read(&text).unwrap();
            let parts = Parts {
                channels: &[],
                declarations: Some(&web),
                claims: Some(&claims),
                signers: Some(&signers),
                gates: Some(&gates),
                kept: Some(kept(14)),
                patterns: None,
            };
            assert_eq!(broken(parts), [], "{system}");
        }
    }
}
