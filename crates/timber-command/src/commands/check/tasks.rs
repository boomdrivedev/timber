//! Whether a check makes files, read from the runner's own files in one
//! tree and with no program run. A check makes files where its task declares
//! outputs, and only then does a landing name its signed result
//! (timber-carries-sluices-signed-results-into-its-store). moon's files are
//! read, those that are YAML. Whatever this cannot settle is
//! [`Makes::Unread`] with why, and never a check that makes no file
//! (absent-refused-and-unreadable-are-three-answers).

use std::collections::BTreeSet;

use timber_core::{History, Landed};
use timber_seams::{SeamError, SeamResult};
use yaml_rust2::{Yaml, YamlLoader};

use super::checkout_files_under;
use crate::commands::check::gates;
use crate::profiles::policy::file::in_working_tree;

/// The runner whose tasks this reads.
const MOON: &str = "moon";

/// Where moon's projects are named.
const WORKSPACE: &str = ".moon/workspace.yml";

/// The folder of the tasks that projects inherit, and the one file of them
/// that moon reads beside it.
const INHERITED: &str = ".moon/tasks";
const INHERITED_FILE: &str = ".moon/tasks.yml";

/// The forms beside YAML in which moon reads each of its files.
const OTHER_FORMS: [&str; 6] = ["yaml", "toml", "json", "jsonc", "hcl", "pkl"];

/// What the task of a check makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Makes {
    Files,
    NoFile,
    /// timber cannot read which, and why.
    Unread(String),
}

/// The files of one tree: a checkout's, or a landed revision's.
pub trait Tree {
    /// The file at `path`, none where the tree holds no file there.
    fn file(&self, path: &str) -> SeamResult<Option<Vec<u8>>>;
    /// The path of each file under `folder`, however deep, in their order;
    /// empty where the tree holds no such folder.
    fn under(&self, folder: &str) -> SeamResult<Vec<String>>;
}

/// The working tree whose root is this path.
pub struct Checkout<'a>(pub &'a std::path::Path);

impl Tree for Checkout<'_> {
    fn file(&self, path: &str) -> SeamResult<Option<Vec<u8>>> {
        in_working_tree(&gates::source(), self.0, path)
    }

    fn under(&self, folder: &str) -> SeamResult<Vec<String>> {
        checkout_files_under(self.0, folder)
    }
}

/// The tree of a landed revision
/// (the-policy-is-read-from-a-landed-revision).
pub struct AtLanded<'a>(pub &'a History, pub &'a Landed);

impl Tree for AtLanded<'_> {
    fn file(&self, path: &str) -> SeamResult<Option<Vec<u8>>> {
        match self.0.blob(self.1, path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(SeamError::Absent(_)) => Ok(None),
            Err(not) => Err(not),
        }
    }

    fn under(&self, folder: &str) -> SeamResult<Vec<String>> {
        self.0.files_under(self.1, folder)
    }
}

/// What `check` makes, by the files of `tree`, whose merge queue runs the
/// tasks of `runner`, none where its policy names none.
pub fn makes(tree: &dyn Tree, runner: Option<&str>, check: &str) -> Makes {
    declares_outputs(tree, runner, check).map_or_else(Makes::Unread, |declares| {
        if declares {
            Makes::Files
        } else {
            Makes::NoFile
        }
    })
}

/// Each tag that moon's files give the task of `check`, or why they are not
/// read. A file that projects inherit counts whether or not this project
/// inherits it, which is moon's to say: a tag too many is a check that a gate
/// may run, and never one that it does not.
pub fn tags(
    tree: &dyn Tree,
    runner: Option<&str>,
    check: &str,
) -> Result<BTreeSet<String>, String> {
    let mut found = BTreeSet::new();
    each_entry(tree, runner, check, |_, task| {
        found.extend(tags_of(task)?);
        Ok(None::<()>)
    })?;
    Ok(found)
}

/// Whether the task of `check` declares outputs, or why that is not read.
fn declares_outputs(tree: &dyn Tree, runner: Option<&str>, check: &str) -> Result<bool, String> {
    let declares = each_entry(tree, runner, check, |inherited, task| {
        if !gives_outputs(task)? {
            return Ok(None);
        }
        match inherited {
            // The project's own word decides, whatever it inherits.
            None => Ok(Some(true)),
            // Which projects inherit a file is moon's to say.
            Some((path, name, project)) => Err(format!(
                "{path} gives outputs to a task {name}, and timber does not read whether \
                 {project} inherits it"
            )),
        }
    })?;
    Ok(declares.unwrap_or(false))
}

/// The file that projects inherit where an entry of a task is written, the
/// task's name there and the project asked about.
type Inherited<'a> = (&'a str, &'a str, &'a str);

/// `see` asked of each entry that moon's files write of the task of `check`
/// and of each task that it extends, the project's own first, until it
/// answers; or why they are not read.
fn each_entry<T>(
    tree: &dyn Tree,
    runner: Option<&str>,
    check: &str,
    mut see: impl FnMut(Option<Inherited<'_>>, &Yaml) -> Result<Option<T>, String>,
) -> Result<Option<T>, String> {
    if check.starts_with('#') {
        return Err(format!(
            "{check} is a tag, and a signed result names a task, never a tag"
        ));
    }
    match runner {
        Some(MOON) => {}
        Some(other) => {
            return Err(format!(
                "{} names the runner {other}, whose tasks timber does not read",
                gates::SLUICE_FILE
            ))
        }
        None => return Err(format!("{} names no runner", gates::SLUICE_FILE)),
    }
    let (project, task) = check
        .split_once(':')
        .ok_or_else(|| format!("{check} names no project of moon's"))?;
    let workspace =
        yaml(tree, WORKSPACE)?.ok_or_else(|| format!("the tree holds no {WORKSPACE}"))?;
    let folder = folder_of(&workspace["projects"], project).ok_or_else(|| {
        format!("{WORKSPACE} gives no folder of the project {project} by its name")
    })?;
    let own = own_tasks(tree, folder)?;
    let inherited = inherited_tasks(tree)?;

    // The task, and each task that it extends.
    let mut names = vec![task.to_string()];
    let mut at = 0;
    while at < names.len() {
        let name = names[at].clone();
        at += 1;
        let mut found = false;
        if let Some(task) = own.get(&name) {
            found = true;
            if let Some(answer) = see(None, task)? {
                return Ok(Some(answer));
            }
            extend(&mut names, task)?;
        }
        for (path, tasks) in &inherited {
            let Some(task) = tasks.get(&name) else {
                continue;
            };
            found = true;
            if let Some(answer) = see(Some((path, &name, project)), task)? {
                return Ok(Some(answer));
            }
            extend(&mut names, task)?;
        }
        if !found {
            return Err(format!("moon's files write no task {name} of {project}"));
        }
    }
    Ok(None)
}

/// The tasks that one file of moon's writes, by their names.
#[derive(Default)]
struct Tasks(Option<Yaml>);

impl Tasks {
    fn of(file: &Yaml) -> Tasks {
        Tasks(Some(file["tasks"].clone()))
    }

    fn get(&self, name: &str) -> Option<&Yaml> {
        let tasks = self.0.as_ref()?.as_hash()?;
        tasks.get(&Yaml::String(name.to_string()))
    }
}

/// The folder that `projects`, of moon's workspace, gives the project
/// `name`; none where only a glob may hold it.
fn folder_of<'a>(projects: &'a Yaml, name: &str) -> Option<&'a str> {
    let folder = projects["sources"][name]
        .as_str()
        .or_else(|| projects[name].as_str())?;
    let folder = folder.strip_prefix("./").unwrap_or(folder);
    Some(folder.trim_end_matches('/'))
}

/// The tasks that the project in `folder` writes itself.
fn own_tasks(tree: &dyn Tree, folder: &str) -> Result<Tasks, String> {
    let path = |form: &str| match folder {
        "." | "" => format!("moon.{form}"),
        folder => format!("{folder}/moon.{form}"),
    };
    if let Some(file) = yaml(tree, &path("yml"))? {
        return Ok(Tasks::of(&file));
    }
    for form in OTHER_FORMS {
        if read(tree, &path(form))?.is_some() {
            return Err(format!(
                "{} is in a form that timber does not read",
                path(form)
            ));
        }
    }
    Ok(Tasks::default())
}

/// The tasks of each file that projects inherit from, by its path.
fn inherited_tasks(tree: &dyn Tree) -> Result<Vec<(String, Tasks)>, String> {
    let mut paths = tree.under(INHERITED).map_err(|not| one_line(&not))?;
    for form in std::iter::once("yml").chain(OTHER_FORMS) {
        let path = format!("{INHERITED}.{form}");
        if read(tree, &path)?.is_some() {
            paths.push(path);
        }
    }
    let mut inherited = Vec::new();
    for path in paths {
        if path != INHERITED_FILE && !path.ends_with(".yml") {
            return Err(format!("{path} is in a form that timber does not read"));
        }
        let Some(file) = yaml(tree, &path)? else {
            continue;
        };
        if !file["extends"].is_badvalue() {
            return Err(format!("{path} extends a file that timber does not read"));
        }
        let tasks = Tasks::of(&file);
        inherited.push((path, tasks));
    }
    Ok(inherited)
}

/// Whether `task` declares an output itself.
fn gives_outputs(task: &Yaml) -> Result<bool, String> {
    // A task may be its command alone.
    let Some(keys) = task.as_hash() else {
        return Ok(false);
    };
    if keys.contains_key(&Yaml::String("<<".into())) {
        return Err("its task is merged from another by YAML, which timber does not read".into());
    }
    match &task["outputs"] {
        Yaml::BadValue | Yaml::Null => Ok(false),
        Yaml::Array(outputs) => Ok(!outputs.is_empty()),
        _ => Err("its task's outputs are no list".into()),
    }
}

/// The tags that `task` gives itself.
fn tags_of(task: &Yaml) -> Result<Vec<String>, String> {
    // A task may be its command alone.
    let Some(keys) = task.as_hash() else {
        return Ok(Vec::new());
    };
    if keys.contains_key(&Yaml::String("<<".into())) {
        return Err("its task is merged from another by YAML, which timber does not read".into());
    }
    let tags = match &task["tags"] {
        Yaml::BadValue | Yaml::Null => return Ok(Vec::new()),
        Yaml::Array(tags) => tags.iter().map(|tag| tag.as_str().map(str::to_string)),
        _ => return Err("its task's tags are no list".into()),
    };
    let tags: Option<Vec<String>> = tags.collect();
    tags.ok_or_else(|| "its task has a tag that is no name".into())
}

/// `names` with each task that `task` extends, each once.
fn extend(names: &mut Vec<String>, task: &Yaml) -> Result<(), String> {
    let extends = match &task["extends"] {
        Yaml::BadValue | Yaml::Null => return Ok(()),
        Yaml::Array(names) => names.iter().map(Yaml::as_str).collect(),
        one => vec![one.as_str()],
    };
    for name in extends {
        let name = name.ok_or("its task extends what is no name of a task")?;
        if !names.iter().any(|held| held == name) {
            names.push(name.to_string());
        }
    }
    Ok(())
}

fn read(tree: &dyn Tree, path: &str) -> Result<Option<Vec<u8>>, String> {
    tree.file(path).map_err(|not| one_line(&not))
}

/// The file at `path`, one YAML document, or none where the tree holds none.
/// An empty file is an empty document.
fn yaml(tree: &dyn Tree, path: &str) -> Result<Option<Yaml>, String> {
    let Some(bytes) = read(tree, path)? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes).map_err(|e| format!("{path}: {e}"))?;
    let mut documents =
        YamlLoader::load_from_str(&text).map_err(|e| format!("{path} is no YAML: {e}"))?;
    if documents.len() > 1 {
        return Err(format!("{path} holds more than one document"));
    }
    Ok(Some(documents.pop().unwrap_or(Yaml::Null)))
}

/// `not` on one line, for a part of a sentence.
fn one_line(not: &SeamError) -> String {
    not.to_string()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    struct Files(BTreeMap<&'static str, &'static str>);

    impl Tree for Files {
        fn file(&self, path: &str) -> SeamResult<Option<Vec<u8>>> {
            Ok(self.0.get(path).map(|text| text.as_bytes().to_vec()))
        }

        fn under(&self, folder: &str) -> SeamResult<Vec<String>> {
            let within = |path: &&&str| path.starts_with(&format!("{folder}/"));
            Ok(self
                .0
                .keys()
                .filter(within)
                .map(|p| p.to_string())
                .collect())
        }
    }

    /// The project `web` in `site` and the root project, with `more`.
    fn files(more: &[(&'static str, &'static str)]) -> Files {
        let given = [
            (WORKSPACE, "projects:\n  web: './site/'\n  root: '.'\n"),
            (
                "site/moon.yml",
                "tasks:\n  dist: {command: tar, outputs: [web.tar.gz]}\n  \
                 lint: {command: lint}\n  none: {command: x, outputs: []}\n  \
                 short: 'bun test'\n  again: {extends: dist}\n  strict: {extends: [lint]}\n  \
                 round: {extends: round}\n",
            ),
            ("moon.yml", "tasks:\n  specs: {command: openspec}\n"),
        ];
        Files(given.into_iter().chain(more.iter().copied()).collect())
    }

    // Requirement: The landing says when a merge runs a check

    #[test]
    fn a_tasks_tags_are_its_own_and_those_of_what_it_extends() {
        let tree = files(&[(
            "site/moon.yml",
            "tasks:\n  dist: {command: tar, tags: [slow], extends: base}\n  \
             base: {command: x, tags: [shared]}\n  bare: 'x'\n  odd: {tags: one}\n",
        )]);
        let of = |check: &str| tags(&tree, Some(MOON), check);
        let named = |tags: &[&str]| Ok(tags.iter().map(|tag| tag.to_string()).collect());
        assert_eq!(of("web:dist"), named(&["shared", "slow"]));
        assert_eq!(of("web:bare"), named(&[]));
        assert!(of("web:odd").is_err());
        assert!(of("web:unwritten").is_err());
        assert!(tags(&tree, None, "web:dist").is_err());
    }

    fn unread(tree: &Files, runner: Option<&str>, check: &str, named: &str) {
        match makes(tree, runner, check) {
            Makes::Unread(why) => assert!(why.contains(named), "{check}: {why}"),
            read => panic!("{check} is read as {read:?}"),
        }
    }

    // Requirement: timber reads which checks make files from moon's own files

    #[test]
    fn a_task_makes_files_where_it_or_a_task_that_it_extends_declares_outputs() {
        let tree = files(&[]);
        for (check, expected) in [
            ("web:dist", Makes::Files),
            ("web:again", Makes::Files),
            ("web:lint", Makes::NoFile),
            ("web:none", Makes::NoFile),
            ("web:short", Makes::NoFile),
            ("web:strict", Makes::NoFile),
            ("web:round", Makes::NoFile),
            ("root:specs", Makes::NoFile),
        ] {
            assert_eq!(makes(&tree, Some(MOON), check), expected, "{check}");
        }
    }

    #[test]
    fn projects_named_under_sources_are_found() {
        let tree = files(&[(
            WORKSPACE,
            "projects:\n  globs: ['a/*']\n  sources: {web: site}\n",
        )]);
        assert_eq!(makes(&tree, Some(MOON), "web:lint"), Makes::NoFile);
        unread(&tree, Some(MOON), "api:lint", "the project api");
    }

    #[test]
    fn an_inherited_task_makes_no_file_only_where_no_file_gives_it_outputs() {
        let test = [(".moon/tasks/rust.yml", "tasks:\n  test: {command: cargo}\n")];
        let tree = files(&test);
        assert_eq!(makes(&tree, Some(MOON), "web:test"), Makes::NoFile);
        for path in [".moon/tasks/deep/node.yml", ".moon/tasks.yml"] {
            let gives = (path, "tasks:\n  lint: {command: x, outputs: [report]}\n");
            let tree = files(&[test[0], gives]);
            unread(&tree, Some(MOON), "web:lint", path);
            assert_eq!(makes(&tree, Some(MOON), "web:dist"), Makes::Files);
        }
    }

    #[test]
    fn what_timber_cannot_read_is_never_a_check_that_makes_no_file() {
        let tree = files(&[]);
        unread(&tree, Some("nextest"), "web:lint", "the runner nextest");
        unread(&tree, None, "web:lint", "names no runner");
        unread(&tree, Some(MOON), "#check-fast", "is a tag");
        unread(&tree, Some(MOON), "lint", "names no project");
        unread(&tree, Some(MOON), "api:lint", "the project api");
        unread(&tree, Some(MOON), "web:gone", "no task gone");
        unread(&Files(BTreeMap::new()), Some(MOON), "web:lint", WORKSPACE);
        for (path, text, named) in [
            ("site/moon.yml", "tasks: [", "no YAML"),
            ("site/moon.yml", "tasks:\n  lint: {outputs: x}\n", "no list"),
            ("site/moon.yml", "tasks:\n  lint: {extends: gone}\n", "gone"),
            (
                "site/moon.yml",
                "a: &a {outputs: [x]}\ntasks:\n  lint: {<<: *a}\n",
                "merged",
            ),
            (".moon/tasks/a.toml", "", ".moon/tasks/a.toml"),
            (".moon/tasks.hcl", "", ".moon/tasks.hcl"),
            (".moon/tasks/a.yml", "extends: 'https://x'\n", "extends"),
        ] {
            unread(&files(&[(path, text)]), Some(MOON), "web:lint", named);
        }
        let mut other_form = files(&[("site/moon.toml", "")]);
        other_form.0.remove("site/moon.yml");
        unread(&other_form, Some(MOON), "web:lint", "site/moon.toml");
    }
}
