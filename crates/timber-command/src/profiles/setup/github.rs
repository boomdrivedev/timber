//! The setup's reads and writes of GitHub, through `gh` and the
//! operator's own sign-in to it. A place is GitHub's `environment`: <!-- boom: allow environment -->
//! timber's own word for what it holds is the installation, whose component
//! and name its name joins (each-installation-in-github-actions-has-a-github-environment-of-its-own). <!-- boom: allow environment -->
//!
//! Every run names the repository and `github.com`, and sees neither
//! `GH_REPO` nor `GH_HOST` of the shell, so nothing there moves it. Reads
//! and writes are `gh api`, each body on its stdin, and a secret is `gh
//! secret set`, which seals it with the repository's key, the value on its
//! stdin alone (timber-keeps-no-credential). `gh: Not Found (HTTP 404)` is
//! none for a read of one thing by its name; any other failure is
//! unreadable with `gh`'s words
//! (absent-refused-and-unreadable-are-three-answers).

use std::collections::BTreeMap;
use std::ffi::OsStr;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use timber_seams::{RepositoryName, Seam, SeamResult, Source};

use super::{refused, Forge, Hidden, Holding, Pattern, Place, Rule, MARK_VARIABLE};
use crate::profiles::run::{EnvSet, Ran, Tool};

/// GitHub's command line, found on `PATH`.
const GH: &str = "gh";

/// The host every run names.
const HOST: &str = "github.com";

/// What `gh api` says of a path GitHub holds nothing at.
const NOT_FOUND: &str = "gh: Not Found (HTTP 404)";

/// The variables of the shell that would point `gh` at another repository
/// or host, or print more than its answer.
const DROPPED: &[&str] = &[
    "GH_REPO",
    "GH_HOST",
    "GH_DEBUG",
    "GH_FORCE_TTY",
    "CLICOLOR_FORCE",
];

fn source() -> Source {
    Source::new(Seam::Host, "GitHub")
}

/// The variables of each run: `gh` asks nothing and looks for no newer
/// version of itself.
fn quiet() -> [(&'static str, &'static OsStr); 2] {
    [
        ("GH_PROMPT_DISABLED", OsStr::new("1")),
        ("GH_NO_UPDATE_NOTIFIER", OsStr::new("1")),
    ]
}

/// `text` as one segment of a path of GitHub's API.
fn segment(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') => {
                (b as char).to_string()
            }
            b => format!("%{b:02X}"),
        })
        .collect()
}

/// The one repository on GitHub.
pub struct GitHub {
    gh: Tool,
    /// `<owner>/<name>`.
    repository: String,
}

#[derive(Deserialize)]
struct Repository {
    default_branch: String,
}

/// A page of the repository's places.
#[derive(Deserialize)]
struct Places {
    #[serde(rename = "environments")] // boom: allow environment
    places: Vec<Listed>,
}

#[derive(Deserialize)]
struct Listed {
    name: String,
    #[serde(default)]
    protection_rules: Vec<Protection>,
    #[serde(default)]
    deployment_branch_policy: Option<BranchPolicy>,
}

/// One rule of a place, by the parts the kinds that a write replaces hold.
#[derive(Deserialize)]
struct Protection {
    #[serde(default)]
    wait_timer: Option<u64>,
    #[serde(default)]
    prevent_self_review: Option<bool>,
    #[serde(default)]
    reviewers: Vec<Reviewer>,
}

#[derive(Deserialize)]
struct Reviewer {
    #[serde(rename = "type")]
    kind: String,
    reviewer: Identified,
}

#[derive(Deserialize)]
struct Identified {
    id: u64,
}

#[derive(Deserialize)]
struct BranchPolicy {
    custom_branch_policies: bool,
}

/// A page of a place's patterns.
#[derive(Deserialize)]
struct Patterns {
    branch_policies: Vec<ListedPattern>,
}

#[derive(Deserialize)]
struct ListedPattern {
    id: u64,
    name: String,
    /// `branch` or `tag`; GitHub's older answers leave a branch's out.
    #[serde(rename = "type", default)]
    kind: Option<String>,
}

/// A page of a place's secrets.
#[derive(Deserialize)]
struct Secrets {
    secrets: Vec<Named>,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

/// A page of a place's variables.
#[derive(Deserialize)]
struct Variables {
    variables: Vec<Variable>,
}

#[derive(Deserialize)]
struct Variable {
    name: String,
    value: String,
}

impl Listed {
    fn rule(&self) -> Rule {
        let mut rule = Rule {
            by_pattern: self
                .deployment_branch_policy
                .as_ref()
                .is_some_and(|policy| policy.custom_branch_policies),
            ..Rule::default()
        };
        for protection in &self.protection_rules {
            rule.wait_minutes = rule.wait_minutes.max(protection.wait_timer.unwrap_or(0));
            rule.prevent_self_review |= protection.prevent_self_review.unwrap_or(false);
            rule.reviewers.extend(
                protection
                    .reviewers
                    .iter()
                    .map(|r| (r.kind.clone(), r.reviewer.id)),
            );
        }
        rule
    }
}

/// The body that sets a place's rule to its patterns alone, carrying what
/// else GitHub would replace.
fn by_pattern(rule: &Rule) -> Value {
    let reviewers: Vec<Value> = rule
        .reviewers
        .iter()
        .map(|(kind, id)| json!({ "type": kind, "id": id }))
        .collect();
    json!({
        "wait_timer": rule.wait_minutes,
        "prevent_self_review": rule.prevent_self_review,
        "reviewers": reviewers,
        "deployment_branch_policy": {
            "protected_branches": false,
            "custom_branch_policies": true,
        },
    })
}

impl GitHub {
    pub fn of(repository: &RepositoryName) -> GitHub {
        GitHub {
            gh: Tool::new(GH, source()),
            repository: format!("{}/{}", repository.owner, repository.name),
        }
    }

    /// The path of the repository's `rest`.
    fn at(&self, rest: &str) -> String {
        format!("repos/{}{rest}", self.repository)
    }

    /// The path of `rest` of the place named `name`.
    fn at_place(&self, name: &str, rest: &str) -> String {
        self.at(&format!("/environments/{}{rest}", segment(name))) // boom: allow environment
    }

    fn ran(&self, args: &[&str], input: Option<&[u8]>) -> SeamResult<Ran> {
        let set: EnvSet<'_> = &quiet();
        match input {
            Some(input) => self.gh.fed(None, args, DROPPED, set, input),
            None => self.gh.ran(None, args, DROPPED, set),
        }
    }

    /// What `gh`, run with `args`, printed, which must exit 0.
    fn run(&self, args: &[&str], input: Option<&[u8]>) -> SeamResult<Ran> {
        let ran = self.ran(args, input)?;
        if ran.code == Some(0) {
            return Ok(ran);
        }
        Err(self.gh.failed(args, &ran))
    }

    fn json<T: DeserializeOwned>(&self, args: &[&str], ran: &Ran) -> SeamResult<T> {
        serde_json::from_slice(&ran.stdout).map_err(|e| {
            self.gh.unreadable(
                args,
                format!("it did not print the JSON GitHub answers there: {e}"),
            )
        })
    }

    /// What GitHub holds at `path`; none where it holds nothing there.
    fn found<T: DeserializeOwned>(&self, path: &str) -> SeamResult<Option<T>> {
        let args = ["api", "--hostname", HOST, path];
        let ran = self.ran(&args, None)?;
        if ran.code == Some(0) {
            return self.json(&args, &ran).map(Some);
        }
        let said = String::from_utf8_lossy(&ran.stderr);
        if said.lines().any(|line| line.trim() == NOT_FOUND) {
            return Ok(None);
        }
        Err(self.gh.failed(&args, &ran))
    }

    /// Every page of the list at `path`.
    fn pages<T: DeserializeOwned>(&self, path: &str) -> SeamResult<Vec<T>> {
        let args = ["api", "--hostname", HOST, "--paginate", "--slurp", path];
        let ran = self.run(&args, None)?;
        self.json(&args, &ran)
    }

    /// `method` at `path` with `body`; what GitHub answered.
    fn write(&self, method: &str, path: &str, body: &Value) -> SeamResult<Ran> {
        let args = [
            "api",
            "--hostname",
            HOST,
            "--method",
            method,
            path,
            "--input",
            "-",
        ];
        self.run(&args, Some(body.to_string().as_bytes()))
    }

    fn delete(&self, path: &str) -> SeamResult<()> {
        self.run(
            &["api", "--hostname", HOST, "--method", "DELETE", path],
            None,
        )
        .map(drop)
    }

    fn variables_of(&self, name: &str) -> SeamResult<BTreeMap<String, String>> {
        let pages: Vec<Variables> = self.pages(&self.at_place(name, "/variables?per_page=30"))?;
        Ok(pages
            .into_iter()
            .flat_map(|page| page.variables)
            .map(|v| (v.name, v.value))
            .collect())
    }
}

impl Forge for GitHub {
    fn default_branch(&self) -> SeamResult<String> {
        let args = ["api", "--hostname", HOST, &self.at("")];
        let ran = self.run(&args, None)?;
        Ok(self.json::<Repository>(&args, &ran)?.default_branch)
    }

    fn places(&self) -> SeamResult<Vec<Place>> {
        let pages: Vec<Places> = self.pages(&self.at("/environments?per_page=100"))?; // boom: allow environment
        pages
            .into_iter()
            .flat_map(|page| page.places)
            .map(|listed| {
                Ok(Place {
                    variables: self.variables_of(&listed.name)?,
                    rule: listed.rule(),
                    name: listed.name,
                })
            })
            .collect()
    }

    fn holding(&self, place: &Place) -> SeamResult<Holding> {
        let patterns = if place.rule.by_pattern {
            let path = self.at_place(&place.name, "/deployment-branch-policies?per_page=100");
            self.pages::<Patterns>(&path)?
                .into_iter()
                .flat_map(|page| page.branch_policies)
                .map(|p| Pattern {
                    id: p.id,
                    name: p.name,
                    of_tags: p.kind.as_deref() == Some("tag"),
                })
                .collect()
        } else {
            Vec::new()
        };
        let path = self.at_place(&place.name, "/secrets?per_page=100");
        let secrets = self
            .pages::<Secrets>(&path)?
            .into_iter()
            .flat_map(|page| page.secrets)
            .map(|secret| secret.name)
            .collect();
        Ok(Holding { patterns, secrets })
    }

    fn variable(&self, name: &str) -> SeamResult<Option<String>> {
        let path = self.at(&format!("/actions/variables/{}", segment(name)));
        Ok(self.found::<Variable>(&path)?.map(|v| v.value))
    }

    fn make(&self, name: &str) -> SeamResult<Place> {
        let rule = Rule {
            by_pattern: true,
            ..Rule::default()
        };
        self.write("PUT", &self.at_place(name, ""), &by_pattern(&rule))?;
        Ok(Place {
            name: name.to_string(),
            variables: BTreeMap::new(),
            rule,
        })
    }

    fn admit_only(&self, place: &Place, holding: &Holding, branch: &str) -> SeamResult<()> {
        if !place.rule.by_pattern {
            self.write(
                "PUT",
                &self.at_place(&place.name, ""),
                &by_pattern(&place.rule),
            )?;
        }
        let is_the_branch = |p: &Pattern| !p.of_tags && p.name == branch;
        if !holding.patterns.iter().any(is_the_branch) {
            self.write(
                "POST",
                &self.at_place(&place.name, "/deployment-branch-policies"),
                &json!({ "name": branch, "type": "branch" }),
            )?;
        }
        for pattern in holding.patterns.iter().filter(|p| !is_the_branch(p)) {
            self.delete(&self.at_place(
                &place.name,
                &format!("/deployment-branch-policies/{}", pattern.id),
            ))?;
        }
        Ok(())
    }

    fn set_place_variable(&self, place: &Place, name: &str, value: &str) -> SeamResult<()> {
        let body = json!({ "name": name, "value": value });
        if place.variables.contains_key(name) {
            let path = self.at_place(&place.name, &format!("/variables/{}", segment(name)));
            self.write("PATCH", &path, &body)
        } else {
            self.write("POST", &self.at_place(&place.name, "/variables"), &body)
        }
        .map(drop)
    }

    fn make_variable(&self, name: &str, value: &str) -> SeamResult<()> {
        let body = json!({ "name": name, "value": value });
        self.write("POST", &self.at("/actions/variables"), &body)
            .map(drop)
    }

    fn put_secret(&self, place: &Place, name: &str, value: &Hidden) -> SeamResult<()> {
        let repository = format!("{HOST}/{}", self.repository);
        let args = [
            "secret",
            "set",
            name,
            "--env",
            &place.name,
            "--repo",
            &repository,
        ];
        self.run(&args, Some(value.secret())).map(drop)
    }

    fn remove(&self, place: &Place) -> SeamResult<()> {
        self.delete(&self.at_place(&place.name, ""))
    }
}

/// Whether `place` has the name `joined`, whose case GitHub ignores.
fn is_named(place: &Place, joined: &str) -> bool {
    place.name.to_lowercase() == joined.to_lowercase()
}

/// The place of `places` that is the installation `mark`'s own, by its
/// joined name `joined` and its mark; none where none has the name.
/// Refused naming it, as GitHub holds it, where it has no mark, since a
/// person or another tool made it
/// (timbers-setup-changes-only-the-github-environments-it-marked), <!-- boom: allow environment -->
/// and where its mark is another installation's, whose sign-in it holds.
pub fn own<'p>(places: &'p [Place], joined: &str, mark: &str) -> SeamResult<Option<&'p Place>> {
    let Some(place) = places.iter().find(|place| is_named(place, joined)) else {
        return Ok(None);
    };
    let name = &place.name;
    let said = match place.mark() {
        Some(held) if held == mark => return Ok(Some(place)),
        Some(held) => format!(
            "GitHub holds {name}, which timber made for {held} and did not remove: agree to its removal where timber init asks at a terminal, or delete it, and run timber init again"
        ),
        None => format!(
            "GitHub holds {name}, which timber's setup did not make: it has no variable {MARK_VARIABLE}. Delete it once nothing uses it, and run timber init again"
        ),
    };
    Err(refused(&source(), said))
}

/// Each marked place of `places` that no installation needs: `needed` has
/// each installation that `github-actions` runs, by its mark and its
/// joined name, and a place is needed where both are one installation's.
pub fn unneeded<'p>(places: &'p [Place], needed: &[(String, String)]) -> Vec<&'p Place> {
    let is_needed = |place: &Place, held: &str| {
        needed
            .iter()
            .any(|(mark, joined)| mark == held && is_named(place, joined))
    };
    places
        .iter()
        .filter(|place| place.mark().is_some_and(|mark| !is_needed(place, mark)))
        .collect()
}

#[cfg(test)]
mod fixtures {
    use super::*;
    use crate::profiles::run::stand_in::StandIn;

    pub fn shop() -> GitHub {
        GitHub::of(&RepositoryName {
            owner: "Acme".into(),
            name: "shop".into(),
        })
    }

    /// A `gh` that answers each path of its API with the JSON beside it, a
    /// path it is not given a 404.
    pub fn answering(answers: Vec<(&'static str, Value)>) -> StandIn {
        StandIn::new(GH, move |call| {
            let args = call.args_text();
            let path = args.iter().find(|a| a.starts_with("repos/"));
            let found = path.and_then(|path| answers.iter().find(|(at, _)| at == path));
            Ok(match found {
                Some((_, answer)) => Ran::exited(0, answer.to_string(), ""),
                None => Ran::exited(1, r#"{"message":"Not Found"}"#, format!("{NOT_FOUND}\n")),
            })
        })
    }

    /// A place of `name` holding `variables`, its rule by pattern.
    pub fn place(name: &str, variables: &[(&str, &str)]) -> Place {
        Place {
            name: name.into(),
            variables: variables
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
            rule: Rule {
                by_pattern: true,
                ..Rule::default()
            },
        }
    }
}

#[cfg(test)]
mod reads {
    use timber_seams::SeamError;

    use super::fixtures::{answering, place, shop};
    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::under_env;

    const LIST: &str = "repos/Acme/shop/environments?per_page=100"; // boom: allow environment
    const LIVE: &str = "repos/Acme/shop/environments/live/variables?per_page=30"; // boom: allow environment
    const PAGES: &str = "repos/Acme/shop/environments/github-pages/variables?per_page=30"; // boom: allow environment
    const PATTERNS: &str =
        "repos/Acme/shop/environments/live/deployment-branch-policies?per_page=100"; // boom: allow environment
    const SECRETS: &str = "repos/Acme/shop/environments/live/secrets?per_page=100"; // boom: allow environment

    /// The list's pages, each a list of places.
    fn listing(pages: Vec<Value>) -> Value {
        pages
            .into_iter()
            .map(|places| json!({ "total_count": 2, "environments": places })) // boom: allow environment
            .collect()
    }

    fn no_variables() -> Value {
        json!([{ "total_count": 0, "variables": [] }])
    }

    #[test]
    fn two_pages_are_one_list() {
        let gh = answering(vec![
            (
                LIST,
                listing(vec![
                    json!([{ "id": 1, "name": "live" }]),
                    json!([{ "id": 2, "name": "github-pages" }]),
                ]),
            ),
            (LIVE, no_variables()),
            (PAGES, no_variables()),
        ]);
        let shell = [("GH_REPO", "other/repo"), ("GH_HOST", "ghe.example.com")];
        let places = under_env(&shell, || shop().places()).unwrap();
        let names: Vec<&str> = places.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["live", "github-pages"]);
        for call in gh.calls() {
            let args = call.args_text();
            assert_eq!(args[..3], ["api", "--hostname", "github.com"], "{args:?}");
            assert_eq!(call.var("GH_REPO"), None);
            assert_eq!(call.var("GH_HOST"), None);
        }
    }

    #[test]
    fn one_with_no_mark_answers_none() {
        let _gh = answering(vec![
            (LIST, listing(vec![json!([{ "name": "github-pages" }])])),
            (
                PAGES,
                json!([{ "variables": [{ "name": "OTHER", "value": "1" }] }]),
            ),
        ]);
        let places = shop().places().unwrap();
        assert_eq!(places[0].mark(), None);
        assert_eq!(places[0].address(), None);
        assert_eq!(places[0].rule, Rule::default());
    }

    #[test]
    fn a_marked_one_answers_its_installation_and_its_address() {
        let _gh = answering(vec![
            (LIST, listing(vec![json!([{ "name": "live" }])])),
            (
                LIVE,
                json!([
                    { "variables": [{ "name": "TIMBER_INSTALLATION", "value": "site/live" }] },
                    { "variables": [{ "name": "SECRETSPEC_PROVIDER", "value": "vault://kv/site-live" }] },
                ]),
            ),
        ]);
        let places = shop().places().unwrap();
        assert_eq!(places[0].mark(), Some("site/live"));
        assert_eq!(places[0].address(), Some("vault://kv/site-live"));
    }

    #[test]
    fn a_rule_with_tags_a_reviewer_and_a_wait_is_read_whole() {
        let _gh = answering(vec![
            (
                LIST,
                listing(vec![json!([{
                    "name": "live",
                    "protection_rules": [
                        { "id": 1, "type": "wait_timer", "wait_timer": 30 },
                        { "id": 2, "type": "required_reviewers", "prevent_self_review": true,
                          "reviewers": [
                            { "type": "User", "reviewer": { "id": 7, "login": "alice" } },
                            { "type": "Team", "reviewer": { "id": 8, "slug": "ops" } } ] },
                        { "id": 3, "type": "branch_policy" },
                    ],
                    "deployment_branch_policy": { "protected_branches": false, "custom_branch_policies": true },
                }])]),
            ),
            (LIVE, no_variables()),
            (
                PATTERNS,
                json!([{ "total_count": 2, "branch_policies": [
                    { "id": 11, "name": "main" },
                    { "id": 12, "name": "v*", "type": "tag" } ] }]),
            ),
            (
                SECRETS,
                json!([{ "secrets": [{ "name": "TIMBER_CREDENTIALS" }] }]),
            ),
        ]);
        let places = shop().places().unwrap();
        assert_eq!(
            places[0].rule,
            Rule {
                by_pattern: true,
                reviewers: vec![("User".into(), 7), ("Team".into(), 8)],
                prevent_self_review: true,
                wait_minutes: 30,
            }
        );
        let holding = shop().holding(&places[0]).unwrap();
        assert_eq!(
            holding.patterns,
            [
                Pattern {
                    id: 11,
                    name: "main".into(),
                    of_tags: false
                },
                Pattern {
                    id: 12,
                    name: "v*".into(),
                    of_tags: true
                },
            ]
        );
        assert_eq!(holding.secrets, ["TIMBER_CREDENTIALS"]);
    }

    #[test]
    fn a_404_of_one_variable_is_none() {
        let gh = answering(vec![(
            "repos/Acme/shop",
            json!({ "default_branch": "trunk" }),
        )]);
        assert_eq!(shop().default_branch().unwrap(), "trunk");
        assert_eq!(shop().variable("TIMBER_DRIVE"), Ok(None));
        assert_eq!(
            gh.calls()[1].args_text().last().unwrap(),
            "repos/Acme/shop/actions/variables/TIMBER_DRIVE"
        );
        drop(gh);
        let _gh = answering(vec![(
            "repos/Acme/shop/actions/variables/TIMBER_DRIVE",
            json!({ "name": "TIMBER_DRIVE", "value": "d1" }),
        )]);
        assert_eq!(shop().variable("TIMBER_DRIVE"), Ok(Some("d1".into())));
    }

    #[test]
    fn a_403_is_unreadable_in_ghs_words() {
        const WORDS: &str = "gh: Resource not accessible by personal access token (HTTP 403)";
        let _gh = StandIn::new(GH, |_| {
            Ok(Ran::exited(1, r#"{"message":"no"}"#, format!("{WORDS}\n")))
        });
        for answer in [
            shop().places().map(drop),
            shop().variable("TIMBER_DRIVE").map(drop),
            shop().holding(&place("live", &[])).map(drop),
        ] {
            let Err(SeamError::Unreadable(u)) = answer else {
                panic!("answered {answer:?}, not unreadable")
            };
            assert_eq!(u.said.as_deref(), Some(WORDS));
        }
    }

    #[test]
    fn a_name_is_one_segment_of_the_path() {
        assert_eq!(segment("a/b c?"), "a%2Fb%20c%3F");
        assert_eq!(segment("site-live_1.x"), "site-live_1.x");
    }
}

#[cfg(test)]
mod writes {
    use super::fixtures::{place, shop};
    use super::*;
    use crate::profiles::run::stand_in::StandIn;

    /// Each run of `gh` while `f` ran: its arguments, less the host's, and
    /// the JSON on its stdin.
    fn runs(f: impl FnOnce(&GitHub)) -> Vec<(Vec<String>, Option<Value>)> {
        let gh = StandIn::quiet(GH);
        f(&shop());
        gh.calls()
            .iter()
            .map(|call| {
                let args = call.args_text();
                assert_eq!(args[..4], ["api", "--hostname", "github.com", "--method"]);
                let body = call.input.as_ref().map(|input| {
                    assert_eq!(args[6..], ["--input", "-"], "{args:?}");
                    serde_json::from_slice(input).unwrap()
                });
                (args[4..6].to_vec(), body)
            })
            .collect()
    }

    fn at(method: &str, path: &str) -> Vec<String> {
        vec![
            method.into(),
            format!("repos/Acme/shop/environments/{path}"), // boom: allow environment
        ]
    }

    #[test]
    fn one_is_made_admitting_nothing_yet() {
        let ran = runs(|github| {
            let made = github.make("live").unwrap();
            assert!(made.rule.by_pattern);
            assert!(made.variables.is_empty());
        });
        assert_eq!(
            ran,
            [(
                at("PUT", "live"),
                Some(json!({
                    "wait_timer": 0,
                    "prevent_self_review": false,
                    "reviewers": [],
                    "deployment_branch_policy": {
                        "protected_branches": false,
                        "custom_branch_policies": true,
                    },
                }))
            )]
        );
    }

    #[test]
    fn a_variable_is_made_or_changed() {
        let ran = runs(|github| {
            let live = place("live", &[("TIMBER_INSTALLATION", "api/live")]);
            github
                .set_place_variable(&live, "TIMBER_INSTALLATION", "site/live")
                .unwrap();
            github
                .set_place_variable(&live, "SECRETSPEC_PROVIDER", "vault://kv/site-live")
                .unwrap();
            github.make_variable("TIMBER_DRIVE", "d1").unwrap();
        });
        assert_eq!(
            ran,
            [
                (
                    at("PATCH", "live/variables/TIMBER_INSTALLATION"),
                    Some(json!({ "name": "TIMBER_INSTALLATION", "value": "site/live" }))
                ),
                (
                    at("POST", "live/variables"),
                    Some(json!({ "name": "SECRETSPEC_PROVIDER", "value": "vault://kv/site-live" }))
                ),
                (
                    vec!["POST".into(), "repos/Acme/shop/actions/variables".into()],
                    Some(json!({ "name": "TIMBER_DRIVE", "value": "d1" }))
                ),
            ]
        );
    }

    #[test]
    fn a_wider_rule_is_narrowed_and_its_reviewer_kept() {
        let mut live = place("live", &[]);
        live.rule = Rule {
            by_pattern: false,
            reviewers: vec![("User".into(), 7)],
            prevent_self_review: true,
            wait_minutes: 30,
        };
        let ran = runs(|github| {
            github
                .admit_only(&live, &Holding::default(), "main")
                .unwrap();
        });
        assert_eq!(
            ran,
            [
                (
                    at("PUT", "live"),
                    Some(json!({
                        "wait_timer": 30,
                        "prevent_self_review": true,
                        "reviewers": [{ "type": "User", "id": 7 }],
                        "deployment_branch_policy": {
                            "protected_branches": false,
                            "custom_branch_policies": true,
                        },
                    }))
                ),
                (
                    at("POST", "live/deployment-branch-policies"),
                    Some(json!({ "name": "main", "type": "branch" }))
                ),
            ]
        );
    }

    #[test]
    fn each_other_pattern_is_removed() {
        let pattern = |id, name: &str, of_tags| Pattern {
            id,
            name: name.into(),
            of_tags,
        };
        let holding = Holding {
            patterns: vec![
                pattern(11, "main", false),
                pattern(12, "v*", true),
                pattern(13, "main", true),
            ],
            secrets: vec![],
        };
        let ran = runs(|github| {
            github
                .admit_only(&place("live", &[]), &holding, "main")
                .unwrap();
        });
        assert_eq!(
            ran,
            [
                (at("DELETE", "live/deployment-branch-policies/12"), None),
                (at("DELETE", "live/deployment-branch-policies/13"), None),
            ]
        );
    }

    #[test]
    fn the_sign_in_is_on_ghs_stdin_and_in_no_argument() {
        let gh = StandIn::quiet(GH);
        let sign_in = Hidden::new(b"s.the_sign_in".to_vec());
        shop()
            .put_secret(&place("live", &[]), "TIMBER_SIGN_IN_ACCESS_TOKEN", &sign_in)
            .unwrap();
        let call = gh.calls().remove(0);
        assert_eq!(
            call.args_text(),
            [
                "secret",
                "set",
                "TIMBER_SIGN_IN_ACCESS_TOKEN",
                "--env",
                "live",
                "--repo",
                "github.com/Acme/shop"
            ]
        );
        assert_eq!(call.input.as_deref(), Some(&b"s.the_sign_in"[..]));
        assert!(call
            .env
            .iter()
            .all(|(_, value)| !value.to_string_lossy().contains("s.the_sign_in")));
    }

    #[test]
    fn one_is_removed_by_its_name() {
        let ran = runs(|github| github.remove(&place("pre view", &[])).unwrap());
        assert_eq!(ran, [(at("DELETE", "pre%20view"), None)]);
    }
}

#[cfg(test)]
mod marked {
    use timber_seams::SeamError;

    use super::fixtures::place;
    use super::*;

    /// The place `name` marked as `mark`'s.
    fn marked(name: &str, mark: &str) -> Place {
        place(name, &[(MARK_VARIABLE, mark)])
    }

    /// Each installation of `marks`, `<component>/<installation>`.
    fn needed(marks: &[&str]) -> Vec<(String, String)> {
        marks
            .iter()
            .map(|mark| (mark.to_string(), mark.replace('/', "-")))
            .collect()
    }

    fn names(places: Vec<&Place>) -> Vec<&str> {
        places.into_iter().map(|p| p.name.as_str()).collect()
    }

    fn refused_said(answer: SeamResult<Option<&Place>>) -> String {
        match answer {
            Err(SeamError::Refused(r)) => r.said.expect("the words"),
            other => panic!("answered {other:?}, not refused"),
        }
    }

    #[test]
    fn an_unmarked_one_of_the_name_is_refused_as_github_holds_it() {
        let places = [place("Site-Live", &[])];
        let said = refused_said(own(&places, "site-live", "site/live"));
        assert!(said.contains("GitHub holds Site-Live,"), "{said}");
        assert!(unneeded(&places, &[]).is_empty());
    }

    #[test]
    fn those_of_other_tools_are_left() {
        let places = [
            place("sluice", &[("OTHER", "1")]),
            place("github-pages", &[]),
        ];
        assert_eq!(own(&places, "site-live", "site/live"), Ok(None));
        assert!(unneeded(&places, &needed(&["site/live"])).is_empty());
    }

    #[test]
    fn one_whose_installation_is_gone_is_unneeded() {
        let places = [
            marked("Site-live", "site/live"),
            marked("site-preview", "site/preview"),
        ];
        let needed = needed(&["site/live"]);
        assert_eq!(names(unneeded(&places, &needed)), ["site-preview"]);
        assert_eq!(own(&places, "site-live", "site/live"), Ok(Some(&places[0])));
    }

    #[test]
    fn one_whose_name_another_installation_takes_over_is_unneeded() {
        let places = [marked("a-b-c", "a/b-c")];
        assert_eq!(names(unneeded(&places, &needed(&["a-b/c"]))), ["a-b-c"]);
        let said = refused_said(own(&places, "a-b-c", "a-b/c"));
        assert!(said.contains("a-b-c") && said.contains("a/b-c"), "{said}");
    }

    #[test]
    fn one_of_an_older_name_is_unneeded_though_its_mark_is_an_installations() {
        let places = [marked("live", "site/live")];
        assert_eq!(names(unneeded(&places, &needed(&["site/live"]))), ["live"]);
    }

    #[test]
    fn one_whose_installation_a_kind_now_runs_is_unneeded() {
        let places = [marked("site-live", "site/live")];
        assert_eq!(names(unneeded(&places, &[])), ["site-live"]);
    }
}
