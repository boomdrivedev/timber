//! `timber init` alone sets up each installation of the policy at the
//! branch's landed head ([`setup`]). `timber init actions` writes the
//! workflow `.github/workflows/timber.yml`, under the checkout's root from
//! the policy in that checkout, committed or not, as the core makes it, so
//! a new repository lands its policy and its workflow in one merge
//! (every-merge-and-each-deploy-runs-one-timber-workflow,
//! the-policy-is-read-from-a-landed-revision). `--branch` names the
//! branch whose pushes the workflow runs on, and not where the policy is
//! read. A file already there is
//! read against what timber writes by its bytes ([`reading`]): one as
//! timber writes it is left; one that differs, a step of the repository's
//! own among it, is left naming its first line that differs, and
//! `--force` writes timber's file in its place. Where it writes the file
//! or leaves it as timber writes it, it names each installation applied
//! in CI with each key its own place holds
//! (timber-gets-each-credential-through-secretspec), and no value. It asks
//! the policy and the targets alone, and the landing nothing, opens no store and no credential, signs nothing, and
//! writes nothing but the workflow (timber-keeps-no-credential).

mod reading;
mod setup;

use std::io::{self, Write};
use std::path::Path;

use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::{json, Value};
use timber_core::{actions, answer_json, ActionsAsk, WorkflowInstallation, WORKFLOW};
use timber_seams::{Branch, Seam, SeamError, SeamResult, Source, Why};

use crate::{render, Binding};
use reading::{Differs, Reading};
pub use setup::SetupArgs;

#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct InitArgs {
    #[command(subcommand)]
    pub command: Option<InitCommand>,
    #[command(flatten)]
    pub setup: SetupArgs,
}

#[derive(Debug, Subcommand)]
pub enum InitCommand {
    /// Write `.github/workflows/timber.yml` from the policy in this
    /// checkout, committed or not: one job whose one step is timber's action.
    Actions(ActionsArgs),
}

impl InitArgs {
    /// The drive the setup names on GitHub; the workflow's write takes
    /// none.
    pub fn drive(&self) -> Option<&str> {
        self.setup.drive.as_deref()
    }
}

/// The branch the workflow runs on where `--branch` names none.
const BRANCH: &str = "main";

#[derive(Debug, Args)]
pub struct ActionsArgs {
    /// The branch whose pushes the workflow runs on.
    #[arg(long, default_value = BRANCH)]
    pub branch: String,
    /// Write timber's file over one that differs.
    #[arg(long)]
    pub force: bool,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// The workflow as the command left it: its path under the checkout's
/// root, whether it was written or left as timber writes it, the branch
/// whose pushes it runs on, and each installation applied in
/// CI with the keys its own place holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Initialized {
    pub path: String,
    pub written: bool,
    pub branch: Branch,
    pub installations: Vec<WorkflowInstallation>,
}

/// What the command did, or the file it left because it differs.
enum Done {
    Answered(Initialized),
    Left(Differs),
}

/// The source of what the command reads and writes in the checkout.
fn checkout() -> Source {
    Source::new(Seam::Host, "checkout")
}

/// `timber init`, or `timber init <command>`, over `binding` in the repository at `at`.
pub fn run(args: &InitArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    match &args.command {
        None => setup::run(&args.setup, binding, at, out),
        Some(InitCommand::Actions(args)) => run_actions(args, binding, at, out),
    }
}

/// The workflow written or left over `binding` in the repository at
/// `at`: exit 0 where it is written or left as timber writes it, 1 where
/// a refusal is the answer or a file that differs is left, 3 where an
/// answer cannot be read and 4 where one is absent, writing nothing but
/// the workflow.
fn run_actions(
    args: &ActionsArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let done = ask(args, binding, at);
    let _ = if args.json {
        json_of(out, args, &done)
    } else {
        text(out, args, &done)
    };
    match &done {
        Ok(Done::Answered(_)) => render::OK,
        Ok(Done::Left(_)) => render::REFUSED,
        Err(not) => render::code(not),
    }
}

fn ask(args: &ActionsArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Done> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let root = binding
        .history(at)?
        .workdir()
        .ok_or_else(|| SeamError::absent(&checkout(), "working tree to write the workflow in"))?;
    let workflow = actions(
        &binding.seams,
        &ActionsAsk {
            branch: Branch::new(&args.branch),
        },
    )?;
    let path = root.join(WORKFLOW);
    let had = match std::fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => {
            return Err(SeamError::unreadable(
                &checkout(),
                WORKFLOW,
                Some(e.to_string()),
            ))
        }
    };
    let wants = workflow.text.as_bytes();
    let written = match had.map(|had| reading::read(&had, wants)) {
        Some(Reading::AsWritten) => false,
        Some(Reading::Differs(differs)) if !args.force => return Ok(Done::Left(differs)),
        Some(Reading::Differs(_)) | None => {
            write(&path, wants)?;
            true
        }
    };
    Ok(Done::Answered(Initialized {
        path: WORKFLOW.into(),
        written,
        branch: workflow.branch,
        installations: workflow.installations,
    }))
}

/// `bytes` written at `path`, its folders made where there are none.
fn write(path: &Path, bytes: &[u8]) -> SeamResult<()> {
    let wrote = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, bytes));
    wrote.map_err(|e| SeamError::unreadable(&checkout(), WORKFLOW, Some(e.to_string())))
}

/// The command that writes over a file left, as a person types it: the
/// branch asked for is named in it, since it alone of the options changes
/// the file that timber writes. The equals sign has a name that starts with
/// a dash read as the branch and not as an option.
fn forced(args: &ActionsArgs) -> String {
    if args.branch == BRANCH {
        return "timber init actions --force".into();
    }
    let branch = shlex::try_quote(&args.branch).expect("an argument holds no NUL");
    format!("timber init actions --branch={branch} --force")
}

/// The words of a file left because it differs.
fn left_words(args: &ActionsArgs, differs: &Differs) -> String {
    format!(
        "left {WORKFLOW} as it is: {differs}; {} writes timber's file in its place",
        forced(args)
    )
}

/// What one installation's place holds, as a person reads it: `<name>` or
/// `<name> of <component>`, and each key its place holds, or none; and each
/// credential that is the job's own token, which needs no place.
fn installation_words(installation: &WorkflowInstallation) -> String {
    let named = match &installation.component {
        Some(component) => format!("{} of {component}", installation.name),
        None => installation.name.to_string(),
    };
    let listed = |names: &[timber_seams::CredentialName]| -> String {
        let names: Vec<&str> = names.iter().map(|name| name.as_str()).collect();
        match names.as_slice() {
            [first @ .., last] if !first.is_empty() => format!("{} and {last}", first.join(", ")),
            names => names.concat(),
        }
    };
    let says = match (
        installation.credentials.as_slice(),
        installation.job_token.as_slice(),
    ) {
        ([], []) => "its target names no credential".to_string(),
        ([], token) => {
            let is = if token.len() == 1 { "is" } else { "are each" };
            format!(
                "{} {is} the job's own token, which no place holds",
                listed(token)
            )
        }
        (held, _) => format!(
            "its place, which its SECRETSPEC_PROVIDER names, holds {}",
            listed(held)
        ),
    };
    format!("{named}: {says}")
}

/// What the command did, as a person reads it: the file written or left
/// as timber writes it, from the policy in the checkout, and each installation
/// applied in CI with the keys its place holds; a file
/// left because it differs, naming its line; or the answer that was not
/// one, with the source's own words.
fn text(out: &mut dyn Write, args: &ActionsArgs, done: &SeamResult<Done>) -> io::Result<()> {
    match done {
        Ok(Done::Answered(made)) => {
            let did = if made.written {
                format!("wrote {}", made.path)
            } else {
                format!("{} is as timber writes it, left as it is", made.path)
            };
            writeln!(out, "{did}: from the policy in this checkout")?;
            for installation in &made.installations {
                writeln!(out, "  {}", installation_words(installation))?;
            }
            Ok(())
        }
        Ok(Done::Left(differs)) => writeln!(out, "{}", left_words(args, differs)),
        Err(not) => render::not(out, "", not),
    }
}

/// What the command did as one JSON document: the answer in the core's
/// one form, a file left a refusal with its words as the message, the
/// command that writes it over as what helps, and `left`, which names the
/// path, the line, what it holds and what timber writes there.
fn json_of(out: &mut dyn Write, args: &ActionsArgs, done: &SeamResult<Done>) -> io::Result<()> {
    let value: Value = match done {
        Ok(Done::Answered(made)) => answer_json::<&Initialized>(&Ok(made)),
        Ok(Done::Left(differs)) => {
            let words = left_words(args, differs);
            let refused = SeamError::refused(&checkout(), Why::Said, Some(words.clone()));
            let mut value = answer_json::<()>(&Err(refused));
            let error = &mut value["error"];
            error["message"] = json!(words);
            error["next"] = json!([forced(args)]);
            error["left"] = json!({
                "path": WORKFLOW,
                "line": differs.line,
                "holds": differs.had,
                "timber_writes": differs.wants,
            });
            value
        }
        Err(not) => answer_json::<()>(&Err(not.clone())),
    };
    render::document(out, &value)
}
