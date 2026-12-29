//! `timber verify --proof <file>`: a version's proof checked with the
//! reader's own policy file and nothing of the host's: no bindings file,
//! store, checkout, landing or service
//! (a-bundle-is-verified-under-a-given-root-with-no-service).
//!
//! It exits 0 only where the last move counts and nothing is not checked, so
//! a script that reads the exit alone takes no "not checked" for a yes.

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::time::UNIX_EPOCH;

use timber_seams::{
    printable, Audience, Branch, ChannelName, ClaimKind, ComponentName, Proof, SeamError,
    SeamResult, SignerId, Source,
};
use timber_verify::profiles::signer::workflow::Root;
use timber_verify::proof::{check, Anchors, Answer, Checked, ClaimTold, Given, Taken};

use super::VerifyArgs;
use crate::{clock, render};

/// The proof that `args` names checked, its files found from `at`, each
/// workflow's signature told under Sigstore's trusted root `root`; the answer
/// written to `out`. Answers the exit code: 0 where the last move counts and
/// nothing is not checked, 1 where a check is refused or something is not
/// checked, 2 where `--policy` names no channel or neither the move last taken
/// nor a first use is given, and then no file is read, 3
/// where the proof or the policy file does not read, and 4 where either is
/// absent.
pub fn run(args: &VerifyArgs, at: &Path, root: &Root, out: &mut dyn Write) -> i32 {
    let (channel, last_taken) = match channel(args).and_then(|c| Ok((c, last_taken(args)?))) {
        Ok(given) => given,
        Err(wrong) => {
            let _ = writeln!(io::stderr().lock(), "error: {wrong}");
            return render::ARGUMENTS;
        }
    };
    let taken = "clap takes each of these with a proof";
    let proof = at.join(args.proof.as_ref().expect(taken));
    let policy = at.join(args.policy_file.as_ref().expect(taken));
    let given = read_proof(&proof).and_then(|proof| Ok((proof, read_policy(&policy)?)));
    let answer = given.and_then(|(proof, policy)| {
        let anchors = Anchors {
            policy: &policy,
            repository: args.repository.as_ref().expect(taken),
            earlier: &args.earlier_repository,
            component: &ComponentName::new(args.component.as_ref().expect(taken)),
            channel,
            branch: &Branch::new(&args.branch),
            taken: last_taken,
        };
        let now = clock::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        let now = i64::try_from(now.as_secs()).unwrap_or(i64::MAX);
        check(&proof, &anchors, root, now)
    });
    let _ = if args.json {
        render::json(out, &answer)
    } else {
        text(out, &answer)
    };
    match &answer {
        Err(not) => render::code(not),
        Ok(checked) if checked.holds => render::OK,
        Ok(_) => render::REFUSED,
    }
}

/// The channel that `--policy` names, whose moves the proof holds; why the
/// arguments are wrong where it names another audience, as its default does.
fn channel(args: &VerifyArgs) -> Result<&ChannelName, &'static str> {
    match &args.policy {
        Audience::Channel(channel) => Ok(&channel.name),
        _ => Err("a proof is checked for a channel: name it with --policy channel:<name>"),
    }
}

/// The move that the reader last took, or that this is their first use; why
/// the arguments are wrong where they say neither.
pub(super) fn last_taken(args: &VerifyArgs) -> Result<Taken<'_>, &'static str> {
    match &args.from {
        Some(last) => Ok(Taken::Move(last)),
        None if args.first_use => Ok(Taken::FirstUse),
        None => Err(
            "an old proof is true too, so say which move you last took: give it with --from \
             <move>, `move` in the answer to the proof before this one, or give --first-use where \
             you never took one",
        ),
    }
}

/// The bytes of `file`, a `what`; absent naming both where it is not there.
fn bytes(file: &Path, what: &str) -> SeamResult<Vec<u8>> {
    fs::read(file).map_err(|e| {
        let source = Source::host(file);
        match e.kind() {
            io::ErrorKind::NotFound => SeamError::absent(&source, what),
            _ => SeamError::unreadable(&source, format!("the {what}"), Some(e.to_string())),
        }
    })
}

fn read_proof(file: &Path) -> SeamResult<Proof> {
    serde_json::from_slice(&bytes(file, "proof")?)
        .map_err(|e| SeamError::unreadable(&Source::host(file), "the proof", Some(e.to_string())))
}

/// The reader's policy file, each root file that it names taken from its own
/// folder.
fn read_policy(file: &Path) -> SeamResult<Given> {
    let text = bytes(file, "policy file")?;
    let folder = file.parent().unwrap_or(Path::new("."));
    Given::read(&file.display().to_string(), text, &|path| match bytes(
        &folder.join(path),
        "root file",
    ) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(SeamError::Absent(_)) => Ok(None),
        Err(not) => Err(not),
    })
}

/// What a claim or the last move is answered, in words; what is refused and
/// what is not checked begin differently.
fn answered(answer: &Answer) -> String {
    match answer {
        Answer::Counts => "counts".into(),
        Answer::Refused { why } => format!("refused: {}", printable(why)),
        Answer::NotChecked { why } => format!("not checked: {}", printable(why)),
    }
}

/// Who made a claim or a move, where the policy given tells that.
fn by(signer: Option<&SignerId>) -> String {
    match signer {
        Some(signer) => format!("by {}", printable(signer.as_str())),
        None => "by no signer that the policy tells".into(),
    }
}

fn claim(told: &ClaimTold) -> [String; 3] {
    let what = match &told.check {
        Some(check) if told.kind == ClaimKind::Verdict => format!("{} {check}", told.kind.name()),
        _ => told.kind.name().to_string(),
    };
    let expired = if told.expired { " (expired)" } else { "" };
    [
        printable(&told.about).to_string(),
        format!("{} {}{expired}", printable(&what), by(told.signer.as_ref())),
        answered(&told.answer),
    ]
}

/// The answer as text: a line for the index, for where the moves begin, for
/// each file, each claim, each move and each thing not checked, and last the
/// last move's digest and its time, since no file shows a newer one.
fn text(out: &mut dyn Write, answer: &SeamResult<Checked>) -> io::Result<()> {
    let checked = match answer {
        Ok(checked) => checked,
        Err(not) => return render::not(out, "", not),
    };
    writeln!(
        out,
        "proof of {}, index {}, for {} of {}",
        printable(checked.version.as_str()),
        checked.index,
        printable(checked.component.as_str()),
        checked.repository
    )?;
    writeln!(
        out,
        "  starts at the {}move to {}, {}",
        if checked.start.first {
            "channel's first "
        } else {
            ""
        },
        printable(checked.start.version.as_str()),
        if checked.start.compared {
            "holds the move given"
        } else {
            "first use, compared with no move"
        }
    )?;
    for file in &checked.files {
        let name = printable(file.name.as_str());
        writeln!(out, "  file {name}  {}", file.digest)?;
    }
    if let Some(notes) = &checked.notes {
        writeln!(out, "  notes, no file to install, manifest {notes}")?;
    }
    let mut lines: Vec<[String; 3]> = checked.claims.iter().map(claim).collect();
    let about = lines.iter().map(|[about, ..]| about.chars().count()).max();
    let about = about.unwrap_or(0);
    let mut lines: Vec<(String, String)> = lines
        .drain(..)
        .map(|[named, what, answer]| (format!("{named:<about$}  {what}"), answer))
        .collect();
    for told in &checked.earlier {
        let version = printable(told.version.as_str());
        let of = match &told.repository {
            Some(earlier) => format!(", of the earlier address {earlier}"),
            None => String::new(),
        };
        lines.push((
            format!("move to {version} {}", by(told.signer.as_ref())),
            format!("before the last, not judged{of}"),
        ));
    }
    let last = &checked.last;
    let person = match &last.person {
        Some(person) => format!("a person's move, signed by {}", printable(person.as_str())),
        None => "no person's signature".into(),
    };
    lines.push((
        format!(
            "move to {} {}",
            printable(last.version.as_str()),
            by(last.signer.as_ref())
        ),
        match &last.answer {
            // Each thing not checked has a line of its own.
            Answer::NotChecked { .. } => format!("not checked; {person}"),
            told => format!("{}; {person}", answered(told)),
        },
    ));
    let wide = lines.iter().map(|(what, _)| what.chars().count()).max();
    let wide = wide.unwrap_or(0);
    for (what, answer) in &lines {
        writeln!(out, "  {what:<wide$}  {answer}")?;
    }
    for what in &checked.not_checked {
        writeln!(out, "  not checked: {}", printable(what))?;
    }
    for told in &checked.unknown {
        let named = printable(&told.named);
        writeln!(out, "  record {named}  {}", answered(&told.answer))?;
    }
    writeln!(out, "last move {}", checked.last_move)?;
    writeln!(out, "as of {}", checked.as_of)
}
