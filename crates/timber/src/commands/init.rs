//! `timber init actions`: the workflow `.github/workflows/timber.yml`,
//! written under the checkout's root from the policy at the branch's
//! landed head, as the core makes it
//! (every-merge-and-each-deploy-runs-one-timber-workflow,
//! the-policy-is-read-from-a-landed-revision). A file already there is
//! read against what timber writes ([`own_step`]): one as timber writes
//! it, its room empty or holding one step of the repository's own, is
//! left; one that differs is left naming its first line, and `--force`
//! writes timber's file with the room's step carried over; one whose room
//! holds what the room does not take is left naming the line, `--force`
//! or not. It is bound to the landing, the policy and the targets alone,
//! opens no store and no credential, signs nothing, and writes nothing but
//! the workflow (timber-keeps-no-credential).

mod own_step;

use std::io::{self, Write};
use std::path::Path;

use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::{json, Value};
use timber_core::{actions, answer_json, ActionsAsk, WorkflowCredential, WORKFLOW};
use timber_seams::{Branch, Revision, Seam, SeamError, SeamResult, Source, Why};

use crate::{render, Binding};
use own_step::{Carry, Differs, Left, Reading};

#[derive(Debug, Args)]
pub struct InitArgs {
    #[command(subcommand)]
    pub command: InitCommand,
}

#[derive(Debug, Subcommand)]
pub enum InitCommand {
    /// Write `.github/workflows/timber.yml` from the policy at the
    /// branch's landed head: one job whose one step is timber's action.
    Actions(ActionsArgs),
}

#[derive(Debug, Args)]
pub struct ActionsArgs {
    /// The branch whose landed head holds the policy.
    #[arg(long, default_value = "main")]
    pub branch: String,
    /// Write timber's file over one that differs, keeping the step
    /// between its `# timber:` lines.
    #[arg(long)]
    pub force: bool,
    /// Print the answer as one JSON document.
    #[arg(long)]
    pub json: bool,
}

/// The workflow as the command left it: its path under the checkout's
/// root, whether it was written or left as timber writes it, whether its
/// room holds a step of the repository's own, the policy's revision it is
/// made from, and each credential its step reads, with its secret.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Initialized {
    pub path: String,
    pub written: bool,
    pub own_step: bool,
    pub branch: Branch,
    pub revision: Revision,
    pub credentials: Vec<WorkflowCredential>,
}

/// A file left as it is: one that differs outside its room, or one whose
/// room holds what the room does not take.
enum Kept {
    Differs(Differs),
    Left(Left),
}

/// What the command did, or why it wrote nothing.
enum Done {
    Answered(Initialized),
    Kept(Kept),
}

/// The source of what the command reads and writes in the checkout.
fn checkout() -> Source {
    Source::new(Seam::Host, "checkout")
}

/// `timber init <command>` over `binding` in the repository at `at`.
pub fn run(args: &InitArgs, binding: &SeamResult<Binding>, at: &Path, out: &mut dyn Write) -> i32 {
    match &args.command {
        InitCommand::Actions(args) => run_actions(args, binding, at, out),
    }
}

/// The workflow written or left over `binding` in the repository at
/// `at`: exit 0 where it is written or left as timber writes it, 1 where
/// a refusal is the answer or a file is left as it is, 3 where an answer
/// cannot be read and 4 where one is absent, writing nothing but the
/// workflow.
fn run_actions(
    args: &ActionsArgs,
    binding: &SeamResult<Binding>,
    at: &Path,
    out: &mut dyn Write,
) -> i32 {
    let done = ask(args, binding, at);
    let _ = if args.json {
        json_of(out, &done)
    } else {
        text(out, &done)
    };
    match &done {
        Ok(Done::Answered(_)) => render::OK,
        Ok(Done::Kept(_)) => render::REFUSED,
        Err(not) => render::code(not),
    }
}

fn ask(args: &ActionsArgs, binding: &SeamResult<Binding>, at: &Path) -> SeamResult<Done> {
    let binding = binding.as_ref().map_err(SeamError::clone)?;
    let history = binding.history(at)?;
    let workflow = actions(
        &binding.seams,
        &history,
        &ActionsAsk {
            branch: Branch::new(&args.branch),
        },
    )?;
    let root = history
        .workdir()
        .ok_or_else(|| SeamError::absent(&checkout(), "working tree to write the workflow in"))?;
    let path = root.join(WORKFLOW);
    let had = match std::fs::read(&path) {
        Ok(bytes) => Some(String::from_utf8(bytes).map_err(|_| {
            SeamError::unreadable(&checkout(), WORKFLOW, Some("it is not UTF-8".into()))
        })?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => {
            return Err(SeamError::unreadable(
                &checkout(),
                WORKFLOW,
                Some(e.to_string()),
            ))
        }
    };
    let answered = |written: bool, own_step: bool| {
        Done::Answered(Initialized {
            path: WORKFLOW.into(),
            written,
            own_step,
            branch: workflow.branch.clone(),
            revision: workflow.revision.clone(),
            credentials: workflow.credentials.clone(),
        })
    };
    let wants = &workflow.text;
    let Some(had) = had else {
        write(&path, wants)?;
        return Ok(answered(true, false));
    };
    let unreadable =
        |e: anyhow::Error| SeamError::unreadable(&checkout(), WORKFLOW, Some(e.to_string()));
    match own_step::read(&had, wants).map_err(unreadable)? {
        Reading::AsWritten { own_step } => Ok(answered(false, own_step)),
        Reading::Left(left) => Ok(Done::Kept(Kept::Left(left))),
        Reading::Differs(differs) if !args.force => Ok(Done::Kept(Kept::Differs(differs))),
        Reading::Differs(_) => match own_step::carry(&had, wants).map_err(unreadable)? {
            Carry::Carried { text, own_step } => {
                write(&path, &text)?;
                Ok(answered(true, own_step))
            }
            Carry::Left(left) => Ok(Done::Kept(Kept::Left(left))),
        },
    }
}

/// `text` written at `path`, its folders made where there are none.
fn write(path: &Path, text: &str) -> SeamResult<()> {
    let wrote = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, text));
    wrote.map_err(|e| SeamError::unreadable(&checkout(), WORKFLOW, Some(e.to_string())))
}

/// The words of a file left as it is.
fn kept_words(kept: &Kept) -> String {
    match kept {
        Kept::Differs(d) => format!(
            "left {WORKFLOW} as it is: {d}; timber init actions --force writes timber's file in its place, keeping the step between its # timber: lines"
        ),
        Kept::Left(l) => format!("left {WORKFLOW} as it is: {l}"),
    }
}

/// What the command did, as a person reads it: the file written or left
/// as timber writes it, the policy's revision, and each credential the
/// step reads with its secret; a file left as it is, naming its line; or
/// the answer that was not one, with the source's own words.
fn text(out: &mut dyn Write, done: &SeamResult<Done>) -> io::Result<()> {
    match done {
        Ok(Done::Answered(made)) => {
            let did = if made.written {
                format!("wrote {}", made.path)
            } else {
                format!("{} is as timber writes it, left as it is", made.path)
            };
            let own = if made.own_step {
                ", with the repository's own step"
            } else {
                ""
            };
            writeln!(
                out,
                "{did}{own}: from the policy at {}'s landed head, {}",
                made.branch, made.revision
            )?;
            for credential in &made.credentials {
                let named: Vec<String> = credential
                    .installations
                    .iter()
                    .map(|(component, name)| match component {
                        Some(component) => format!("{name} of {component}"),
                        None => name.to_string(),
                    })
                    .collect();
                writeln!(
                    out,
                    "  the credential {} is read from the job's variable or the secret {}, for {}",
                    credential.name,
                    credential.secret,
                    named.join(" and ")
                )?;
            }
            Ok(())
        }
        Ok(Done::Kept(kept)) => writeln!(out, "{}", kept_words(kept)),
        Err(not) => render::not(out, "", not),
    }
}

/// What the command did as one JSON document: the answer in the core's
/// one form, a file left as it is a refusal with its words, beside which
/// `left` names the path and the line it is left for.
fn json_of(out: &mut dyn Write, done: &SeamResult<Done>) -> io::Result<()> {
    let value: Value = match done {
        Ok(Done::Answered(made)) => answer_json::<&Initialized>(&Ok(made)),
        Ok(Done::Kept(kept)) => {
            let refused = SeamError::refused(&checkout(), Why::Said, Some(kept_words(kept)));
            let mut value = answer_json::<()>(&Err(refused));
            value["left"] = match kept {
                Kept::Differs(d) => json!({
                    "path": WORKFLOW,
                    "line": d.line,
                    "holds": d.had,
                    "timber_writes": d.wants,
                }),
                Kept::Left(l) => json!({
                    "path": WORKFLOW,
                    "line": l.line,
                    "holds": l.text,
                    "for": match l.why {
                        own_step::LeftFor::LeavesTheSteps => "a line beyond the job's steps",
                        own_step::LeftFor::SecondStep => "a second step of the repository's own",
                        own_step::LeftFor::NotPinned => "an action at other than its full commit",
                    },
                }),
            };
            value
        }
        Err(not) => answer_json::<()>(&Err(not.clone())),
    };
    render::document(out, &value)
}
