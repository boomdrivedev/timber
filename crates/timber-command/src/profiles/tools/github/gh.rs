//! The reads and writes of GitHub's deployments, behind a trait of the
//! code's own, which is no seam. [`Gh`] runs each as the run that
//! `github_deployment.toml` names for its role: the program, the arguments,
//! the variables and the token are that file's
//! (timber-meets-each-system-through-an-adapter). A body goes in a file, and
//! the token in no argument. A test's scripted GitHub answers in its place.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use timber_seams::{RepositoryName, Seam, Secret, Source};

use crate::profiles::run::Tool;
use crate::profiles::target::adapter::definition::filled;
use crate::profiles::target::adapter::runs::DROPPED;
use crate::profiles::tools::exited;

/// The definition, as timber ships it.
pub const DEFINITION: &str = include_str!("github_deployment.toml");

/// How long a run may still take.
pub(super) type Left<'a> = &'a dyn Fn() -> Duration;

/// What timber writes of a deploy in its deployment on GitHub, by which it
/// knows its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Payload {
    pub drive: String,
    pub component: String,
    pub installation: String,
    pub channel: String,
    pub version: String,
}

/// One deployment as GitHub holds it: its number, its state, the tag it is
/// of, where GitHub still holds that, and what timber wrote in it, none
/// where another made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Record {
    pub number: u64,
    pub state: String,
    pub tag: Option<String>,
    pub payload: Option<Payload>,
}

/// A deployment to make.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct New {
    #[serde(rename = "ref")]
    pub tag: String,
    #[serde(rename = "environment")] // boom: allow environment
    pub of: String,
    pub payload: Payload,
    pub auto_merge: bool,
    pub required_contexts: [String; 0],
}

/// A status to set. GitHub's own marking of others is always off: it leaves
/// production out and looks at the name alone.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(super) struct Status {
    pub state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_url: Option<String>,
    #[serde(
        rename = "environment_url", // boom: allow environment
        skip_serializing_if = "Option::is_none"
    )]
    pub address: Option<String>,
    pub auto_inactive: bool,
}

/// What the code asks of GitHub, each within `left` or the last words.
pub(super) trait Backend {
    /// The newest 100 deployments of the name `of`, newest first.
    fn records(&self, of: &str, left: Left<'_>) -> Result<Vec<Record>, String>;

    /// The number of the deployment made as `new` says.
    fn create(&self, new: &New, left: Left<'_>) -> Result<u64, String>;

    /// `status` set on the deployment `number`.
    fn status(&self, number: u64, status: &Status, left: Left<'_>) -> Result<(), String>;
}

/// `github_deployment.toml`, as the code runs it: `credential` is the
/// variable that the token's text is handed in.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    credential: String,
    drop: Vec<String>,
    env: BTreeMap<String, String>,
    runs: BTreeMap<String, Vec<String>>,
}

/// GitHub through the definition's runs of `gh`.
pub(super) struct Gh {
    definition: Definition,
    checkout: PathBuf,
    repository: RepositoryName,
    /// The token, and the name it has where timber read it, which no run
    /// sees.
    token: Secret,
    named: String,
}

impl Gh {
    /// GitHub through the runs that `definition` names, the text of
    /// [`DEFINITION`]'s form.
    pub fn new(
        definition: &str,
        checkout: &Path,
        repository: RepositoryName,
        token: Secret,
        named: String,
    ) -> Result<Gh, String> {
        #[derive(Deserialize)]
        struct File {
            adapters: Adapters,
        }
        #[derive(Deserialize)]
        struct Adapters {
            github_deployment: Definition,
        }
        let file: File = toml::from_str(definition).map_err(|e| e.to_string())?;
        Ok(Gh {
            definition: file.adapters.github_deployment,
            checkout: checkout.to_path_buf(),
            repository,
            token,
            named,
        })
    }

    /// What the run of `role` printed, `fills` in its placeholders and
    /// `body` in a file of its own.
    fn run(
        &self,
        role: &str,
        fills: &[(&str, &str)],
        body: Option<&[u8]>,
        left: Left<'_>,
    ) -> Result<Vec<u8>, String> {
        let folder = |name: &str| {
            let made = tempfile::Builder::new().prefix(name).tempdir();
            made.map_err(|e| format!("a folder for gh could not be made: {e}"))
        };
        let (scratch, input) = (folder("timber-scratch-")?, folder("timber-body-")?);
        let file = input.path().join("body.json");
        if let Some(body) = body {
            std::fs::write(&file, body)
                .map_err(|e| format!("gh's body could not be written: {e}"))?;
        }
        let repository = &self.repository;
        let mut values: BTreeMap<String, String> = [
            ("scratch", scratch.path().display().to_string()),
            ("body", file.display().to_string()),
            ("repository", repository.to_string()),
            ("repository_owner", repository.owner.clone()),
            ("repository_name", repository.name.clone()),
        ]
        .map(|(name, value)| (name.to_string(), value))
        .into();
        values.extend(fills.iter().map(|(n, v)| (n.to_string(), v.to_string())));
        let fill = |text: &String| {
            filled(text, &values).ok_or_else(|| format!("runs.{role} names no value of {text:?}"))
        };
        let definition = &self.definition;
        let run = definition.runs.get(role);
        let run = run.ok_or_else(|| format!("no run is named for {role}"))?;
        let args = run.iter().map(fill).collect::<Result<Vec<_>, _>>()?;
        let (program, args) = args.split_first().ok_or("a run names no program")?;
        let mut env = Vec::new();
        for (name, text) in &definition.env {
            env.push((name.as_str(), fill(text)?));
        }
        let mut set: Vec<(&str, &OsStr)> = env
            .iter()
            .map(|(name, value)| (*name, OsStr::new(value)))
            .collect();
        set.push((
            &definition.credential,
            OsStr::from_bytes(self.token.as_bytes()),
        ));
        let mut drop: Vec<&str> = definition.drop.iter().map(String::as_str).collect();
        drop.extend([DROPPED, self.named.as_str()]);
        let tool = Tool::new(program, Source::new(Seam::Target, "github"));
        let ran = tool.within(left(), &self.checkout, args, &drop, &set)?;
        Ok(exited(ran)?.stdout)
    }

    /// `printed`, the answer of `role`, as the JSON that GitHub answers
    /// there.
    fn read<T: for<'de> Deserialize<'de>>(role: &str, printed: &[u8]) -> Result<T, String> {
        serde_json::from_slice(printed)
            .map_err(|e| format!("GitHub's answer to {role} is not the JSON expected there: {e}"))
    }
}

/// `value` as the body of a write.
fn body(value: &impl Serialize) -> Result<Vec<u8>, String> {
    serde_json::to_vec(value).map_err(|e| e.to_string())
}

/// What timber wrote in the payload that GitHub answers as `text`, JSON
/// that GitHub may have written as text once more; none where it is
/// another's.
fn payload_of(text: &str) -> Option<Payload> {
    match serde_json::from_str(text).ok()? {
        serde_json::Value::String(inner) => serde_json::from_str(&inner).ok(),
        value => serde_json::from_value(value).ok(),
    }
}

#[derive(Deserialize)]
struct Graphed {
    data: Data,
}

#[derive(Deserialize)]
struct Data {
    repository: Deployments,
}

#[derive(Deserialize)]
struct Deployments {
    deployments: Nodes,
}

#[derive(Deserialize)]
struct Nodes {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Node {
    database_id: u64,
    state: String,
    payload: Option<String>,
    #[serde(rename = "ref")]
    tag: Option<Ref>,
}

#[derive(Deserialize)]
struct Ref {
    name: String,
}

#[derive(Deserialize)]
struct Made {
    id: u64,
}

impl Backend for Gh {
    fn records(&self, of: &str, left: Left<'_>) -> Result<Vec<Record>, String> {
        let printed = self.run("records", &[("of", of)], None, left)?;
        let read: Graphed = Gh::read("records", &printed)?;
        let nodes = read.data.repository.deployments.nodes;
        let record = |node: Node| Record {
            number: node.database_id,
            state: node.state,
            tag: node.tag.map(|tag| tag.name),
            payload: node.payload.as_deref().and_then(payload_of),
        };
        Ok(nodes.into_iter().map(record).collect())
    }

    fn create(&self, new: &New, left: Left<'_>) -> Result<u64, String> {
        let printed = self.run("create", &[], Some(&body(new)?), left)?;
        Ok(Gh::read::<Made>("create", &printed)?.id)
    }

    fn status(&self, number: u64, status: &Status, left: Left<'_>) -> Result<(), String> {
        let number = number.to_string();
        let fills = [("number", number.as_str())];
        self.run("status", &fills, Some(&body(status)?), left)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use serde_json::{json, Value};

    use super::*;
    use crate::profiles::run::stand_in::StandIn;
    use crate::profiles::run::{under_env, Call, Ran};

    const TOKEN: &str = "ghs_1a2b3c";

    /// One run of `gh`: its call, the body its `--input` named, and whether
    /// its configuration folder was there and empty.
    struct Run {
        call: Call,
        body: Value,
    }

    fn run_of(call: &Call) -> Run {
        let config = PathBuf::from(call.var("GH_CONFIG_DIR").unwrap());
        assert_eq!(std::fs::read_dir(&config).unwrap().count(), 0, "not empty");
        let args = call.args_text();
        let input = args.iter().position(|arg| arg == "--input");
        let body = input.map(|at| std::fs::read(&args[at + 1]).unwrap());
        Run {
            call: call.clone(),
            body: body.map_or(Value::Null, |body| serde_json::from_slice(&body).unwrap()),
        }
    }

    /// What `f` answers over a `gh` that exits as `ran`, on a host with
    /// tokens of its own, and the one run it made.
    fn over<T>(ran: Ran, f: impl FnOnce(&Gh) -> T) -> (T, Run) {
        let runs = Rc::new(RefCell::new(Vec::new()));
        let kept = runs.clone();
        let _gh = StandIn::new("gh", move |call| {
            kept.borrow_mut().push(run_of(call));
            Ok(ran.clone())
        });
        let repository = RepositoryName {
            owner: "acme".into(),
            name: "site".into(),
        };
        let token = Secret::new(TOKEN.as_bytes().to_vec());
        let named = "TIMBER_GITHUB_TOKEN".to_string();
        let gh = Gh::new(
            DEFINITION,
            Path::new("/work/site"),
            repository,
            token,
            named,
        )
        .unwrap();
        let host = [
            ("GH_TOKEN", "the host's"),
            ("GITHUB_TOKEN", "the job's"),
            ("TIMBER_GITHUB_TOKEN", TOKEN),
        ];
        let answer = under_env(&host, || f(&gh));
        let run = runs.borrow_mut().remove(0);
        assert!(runs.borrow().is_empty(), "gh ran twice");
        (answer, run)
    }

    /// `run` reached github.com in the checkout with timber's token alone,
    /// in no argument, and within the time it had.
    fn of_its_own(run: &Run) {
        let call = &run.call;
        assert_eq!(call.dir.as_deref(), Some(Path::new("/work/site")));
        assert_eq!(call.var("GH_TOKEN"), Some(OsStr::new(TOKEN)));
        assert_eq!(call.var("GH_PROMPT_DISABLED"), Some(OsStr::new("1")));
        assert_eq!(call.var("GITHUB_TOKEN"), None);
        assert_eq!(call.var("TIMBER_GITHUB_TOKEN"), None);
        assert_eq!(call.limit, Some(Duration::from_secs(9)));
        let args = call.args_text();
        assert!(args.windows(2).any(|a| a == ["--hostname", "github.com"]));
        assert!(!args.iter().any(|arg| arg.contains(TOKEN)), "{args:?}");
    }

    const LEFT: Left<'static> = &|| Duration::from_secs(9);

    fn payload() -> Payload {
        Payload {
            drive: "drv_home".into(),
            component: "site".into(),
            installation: "production".into(),
            channel: "stable".into(),
            version: "1.2.0".into(),
        }
    }

    #[test]
    fn records_are_read_newest_first_with_what_timber_wrote_in_each() {
        let own = serde_json::to_string(&payload()).unwrap();
        let printed = json!({ "data": { "repository": { "deployments": { "nodes": [
            { "databaseId": 9, "state": "ACTIVE", "payload": own, "ref": { "name": "site-v1.2.0" } },
            { "databaseId": 8, "state": "INACTIVE", "payload": json!(own).to_string(), "ref": null },
            { "databaseId": 7, "state": "ACTIVE", "payload": null, "ref": null },
            { "databaseId": 6, "state": "ACTIVE", "payload": "{\"theirs\":1}", "ref": null },
        ] } } } });
        let ran = Ran::exited(0, printed.to_string(), "");
        let (read, run) = over(ran, |gh| gh.records("site-production", LEFT));
        let record = |number, state: &str, tag: Option<&str>, payload| Record {
            number,
            state: state.into(),
            tag: tag.map(str::to_string),
            payload,
        };
        assert_eq!(
            read.unwrap(),
            [
                record(9, "ACTIVE", Some("site-v1.2.0"), Some(payload())),
                record(8, "INACTIVE", None, Some(payload())),
                record(7, "ACTIVE", None, None),
                record(6, "ACTIVE", None, None),
            ]
        );
        of_its_own(&run);
        let args = run.call.args_text();
        for field in ["owner=acme", "name=site", "of=site-production"] {
            assert!(args.windows(2).any(|a| a == ["-f", field]), "{args:?}");
        }
    }

    #[test]
    fn a_deployment_is_made_by_a_body_in_a_file() {
        let new = New {
            tag: "site-v1.2.0".into(),
            of: "site-production".into(),
            payload: payload(),
            auto_merge: false,
            required_contexts: [],
        };
        let ran = Ran::exited(0, r#"{"id":42,"url":"x"}"#, "");
        let (made, run) = over(ran, |gh| gh.create(&new, LEFT));
        assert_eq!(made, Ok(42));
        of_its_own(&run);
        assert!(run
            .call
            .args_text()
            .contains(&"repos/acme/site/deployments".to_string()));
        assert_eq!(
            run.body,
            json!({
                "ref": "site-v1.2.0",
                "environment": "site-production", // boom: allow environment
                "payload": payload(),
                "auto_merge": false,
                "required_contexts": [],
            })
        );
    }

    #[test]
    fn a_status_is_set_on_its_deployment_with_what_it_has() {
        let status = Status {
            state: "success",
            address: Some("https://acme.example".into()),
            ..Status::default()
        };
        let ran = Ran::exited(0, "{}", "");
        let (set, run) = over(ran, |gh| gh.status(42, &status, LEFT));
        assert_eq!(set, Ok(()));
        of_its_own(&run);
        let path = "repos/acme/site/deployments/42/statuses".to_string();
        assert!(run.call.args_text().contains(&path));
        assert_eq!(
            run.body,
            json!({
                "state": "success",
                "environment_url": "https://acme.example", // boom: allow environment
                "auto_inactive": false,
            })
        );
    }

    #[test]
    fn a_refusal_is_githubs_own_words() {
        let refused = "gh: Resource not accessible by personal access token (HTTP 403)";
        let ran = Ran::exited(1, r#"{"message":"no"}"#, format!("{refused}\n"));
        let (read, _) = over(ran, |gh| gh.records("site-production", LEFT));
        assert_eq!(read, Err(refused.into()));
    }

    #[test]
    fn an_answer_that_is_no_deployment_is_said_to_be_none() {
        let ran = Ran::exited(0, r#"{"message":"Auto-merged"}"#, "");
        let new = New {
            tag: "site-v1.2.0".into(),
            of: "site-production".into(),
            payload: payload(),
            auto_merge: false,
            required_contexts: [],
        };
        let (made, _) = over(ran, |gh| gh.create(&new, LEFT));
        assert!(made.unwrap_err().starts_with("GitHub's answer to create"));
    }
}
