//! The conformance suite's policy group over the policy file, each policy
//! the group asks for written as a commit of a scratch repository of its
//! own, and the file read with git at the revision asked alone; and
//! `timber policy` as the built binary at a landed head, showing the
//! trust domain its file pins or that it pins none
//! (a-policy-pins-its-trust-domain-by-its-first-entry). Runs git, so it
//! is in the binary tier; the profile's judgment of the text is its unit
//! tests'.

use std::collections::BTreeMap;
use std::fs;

use crate::scratch::{git_fails, Scratch, POLICY_FILE};
use timber::profiles::policy::file::PolicyFile;
use timber_conformance::seams::policy::{self, Declares, PolicyRig};
use timber_conformance::{run, Rig};
use timber_seams::{
    AppliedBy, Approvers, Audience, ChannelId, ChannelName, ComponentName, DeclaredChannel,
    HeldChannel, NamedSigner, Policy, PromotionPolicy, Required, Revision, Root, Seam, SeamError,
    Source,
};

/// The root an installation's approvers are listed under, as the rig
/// writes them.
const ROOT: &str = "acme";

/// Where the repository commits the root named `name`.
fn root_path(name: &str) -> String {
    format!(".config/timber/roots/{name}.json")
}

/// The `[roots.<name>]` table naming the root at [`root_path`].
fn root_table(name: &str) -> String {
    format!(
        "[roots.{name}]\ntrusted_root = {}\n\n",
        quoted(&root_path(name))
    )
}

/// A trusted root the policy file reads: Sigstore's public-good one,
/// naming a certificate authority and a log.
fn trusted_root(name: &str) -> Root {
    Root {
        name: name.into(),
        bytes: sigstore_trust_root::SIGSTORE_PRODUCTION_TRUSTED_ROOT
            .as_bytes()
            .to_vec(),
    }
}

/// The given channels as timber ships them, beside the profile.
const GIVENS: &str = include_str!("../../src/profiles/policy/file/givens.toml");

/// A scratch repository and the policy file over it.
struct PolicyFileRig {
    scratch: Scratch,
    policy: PolicyFile,
}

impl PolicyFileRig {
    fn new() -> PolicyFileRig {
        let scratch = Scratch::new();
        let policy = PolicyFile::new(&scratch.repo.path);
        PolicyFileRig { scratch, policy }
    }
}

/// `text` as a TOML string.
fn quoted(text: &str) -> String {
    toml::Value::from(text).to_string()
}

fn list<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let items: Vec<String> = items.into_iter().map(quoted).collect();
    format!("[{}]", items.join(", "))
}

/// The policy file declaring what each of `policies` requires: every
/// signer they name, as a claim's signer or as one that may sign a
/// person's move, under `[signers]`, verified by the text, a member by
/// `passkey` under its root's `[roots]` table, and claiming the kinds
/// each is named with; each audience's table, a channel's naming its
/// approvers where it names any; and a channel one of them is bound to
/// and `policies` names no policy for, requiring nothing, since the file
/// binds a channel only to one it declares
/// (a-channel-is-its-component-and-its-name). The file names no
/// promoters: it answers them from the signers and the channel's origin.
/// Beside the text, each root a member is listed under, whose file the
/// repository commits.
fn policy_file(policies: &[(Audience, Required)]) -> (String, Vec<Root>) {
    let mut signers: BTreeMap<String, &NamedSigner> = BTreeMap::new();
    for named in policies
        .iter()
        .flat_map(|(_, required)| required.claims())
        .flat_map(|claim| &claim.signers)
        .chain(
            policies
                .iter()
                .filter_map(|(_, required)| required.approvers())
                .flat_map(Approvers::signers),
        )
    {
        let held = signers.entry(named.id.to_string()).or_insert(named);
        assert_eq!(
            *held, named,
            "one signer is named with two reaches, which one [signers] table cannot hold"
        );
    }
    let mut text = String::new();
    let mut roots: Vec<Root> = Vec::new();
    for named in signers.values() {
        if let Some(root) = &named.root {
            if !roots.iter().any(|r| r.name == root.name) {
                text.push_str(&root_table(&root.name));
                roots.push(root.clone());
            }
        }
    }
    for (id, named) in &signers {
        let verifier = if named.root.is_some() {
            "passkey"
        } else {
            "key"
        };
        text.push_str(&format!(
            "[signers.{id}]\n{verifier} = {}\nkinds = {}\nchecks = {}\n\n",
            quoted(&named.verified_by),
            list(named.kinds.iter().map(|k| k.name())),
            list(named.checks.iter().map(|c| c.as_str())),
        ));
    }
    for (audience, required) in policies {
        let table = match audience {
            Audience::Acceptance => "acceptance".to_string(),
            Audience::Layout => "layout".to_string(),
            Audience::Channel(channel) => match &channel.component {
                Some(component) => format!("channels.{component}.{}", channel.name),
                None => format!("channels.{}", channel.name),
            },
        };
        text.push_str(&format!("[{table}]\n"));
        if let Some(bound_to) = required.bound_to() {
            text.push_str(&format!("bound_to = {}\n", quoted(bound_to.as_str())));
        }
        if let Some(approvers) = required.approvers().and_then(Approvers::named) {
            // Only a manual channel waits for an approval, so a channel
            // naming its approvers is manual.
            text.push_str("policy = \"manual\"\n");
            text.push_str(&format!(
                "approvers = {}\n",
                list(approvers.iter().map(|s| s.id.as_str()))
            ));
        }
        text.push_str("require = [\n");
        for claim in required.claims() {
            let check = claim
                .check
                .as_ref()
                .map_or_else(String::new, |c| format!(", check = {}", quoted(c.as_str())));
            text.push_str(&format!(
                "  {{ kind = {}{check}, signers = {} }},\n",
                quoted(claim.kind.name()),
                list(claim.signers.iter().map(|s| s.id.as_str())),
            ));
        }
        text.push_str("]\n\n");
    }
    let declared: Vec<&Audience> = policies.iter().map(|(audience, _)| audience).collect();
    let mut bound: Vec<&ChannelName> = policies
        .iter()
        .filter_map(|(_, required)| required.bound_to())
        .filter(|channel| {
            !declared.contains(&&Audience::Channel(ChannelId::new(
                None,
                (*channel).clone(),
            )))
        })
        .collect();
    bound.sort_unstable();
    bound.dedup();
    for channel in bound {
        text.push_str(&format!(
            "[channels.{channel}]\nrequire = []\npolicy = \"manual\"\n\n"
        ));
    }
    (text, roots)
}

/// The policy file declaring `components`, each with every key the core
/// requires, and each of `channels` requiring nothing, naming its
/// `policy`, its `bound_to` where it is bound and `prereleases` where it
/// takes them, in the per-component form where components are declared.
fn declaring_file(components: &[ComponentName], channels: &[DeclaredChannel]) -> String {
    let mut text = String::new();
    for name in components {
        text.push_str(&format!(
            "[[component]]\nname = {}\noutputs = []\npaths = {}\nprefix = {}\n\n",
            quoted(name.as_str()),
            list([format!("{name}/**").as_str()]),
            quoted(&format!("{name}-v")),
        ));
    }
    for channel in channels {
        let table = match &channel.channel.component {
            Some(component) => format!("{component}.{}", channel.channel.name),
            None => channel.channel.name.to_string(),
        };
        text.push_str(&format!("[channels.{table}]\nrequire = []\n"));
        text.push_str(&format!(
            "policy = {}\n",
            quoted(&channel.policy.to_string())
        ));
        if let Some(to) = &channel.bound_to {
            text.push_str(&format!("bound_to = {}\n", quoted(to.as_str())));
        }
        if channel.prereleases {
            text.push_str("prereleases = true\n");
        }
        text.push('\n');
    }
    text
}

/// The policy file declaring `installations`, no component declared:
/// each installation's table naming its channel, and where it waits
/// `policy = "manual"` and its signers as approvers, each under
/// `[signers]` as a member under [`ROOT`] that may claim a promotion,
/// since a member signs a person's move; its target under its profile's one key, the target's
/// settings as an inline table; what runs its apply as `runs`, one key
/// naming it, and no `runs` where it names none; its address as
/// `address`, and no `address` where it names none; and each channel one of
/// them names that is not among `given`, declared manual.
fn installations_file(installations: &[Declares], given: &[DeclaredChannel]) -> String {
    let mut text = String::new();
    let mut approvers: Vec<&str> = installations
        .iter()
        .flat_map(|e| e.waits_on.iter().flatten())
        .map(|a| a.as_str())
        .collect();
    approvers.sort_unstable();
    approvers.dedup();
    if !approvers.is_empty() {
        text.push_str(&root_table(ROOT));
    }
    for id in approvers {
        text.push_str(&format!(
            "[signers.{id}]\npasskey = {}\nkinds = [\"promotion\"]\n\n",
            quoted(&format!("{id}@{ROOT}"))
        ));
    }
    let mut named: Vec<&ChannelName> = installations
        .iter()
        .map(|e| &e.channel)
        .filter(|c| !given.iter().any(|g| g.channel.name == **c))
        .collect();
    named.sort_unstable();
    named.dedup();
    for channel in named {
        text.push_str(&format!(
            "[channels.{channel}]\nrequire = []\npolicy = \"manual\"\n\n"
        ));
    }
    for installation in installations {
        text.push_str(&format!(
            "[installations.{}]\nchannel = {}\n",
            installation.name,
            quoted(installation.channel.as_str())
        ));
        if let Some(waits_on) = &installation.waits_on {
            text.push_str("policy = \"manual\"\n");
            if !waits_on.is_empty() {
                text.push_str(&format!(
                    "approvers = {}\n",
                    list(waits_on.iter().map(|a| a.as_str()))
                ));
            }
        }
        if let Some(target) = &installation.target {
            let settings = toml::Value::try_from(&target.settings)
                .expect("the settings the suite declares are TOML's");
            text.push_str(&format!("target.{} = {settings}\n", target.profile));
        }
        if let Some(applied_by) = &installation.applied_by {
            let (key, name) = match applied_by {
                AppliedBy::Ci(name) => ("ci", name),
                AppliedBy::Kind(name) => ("kind", name),
                AppliedBy::Schedule(name) => ("schedule", name),
            };
            text.push_str(&format!("runs = {{ {key} = {} }}\n", quoted(name)));
        }
        if let Some(address) = &installation.address {
            text.push_str(&format!("address = {}\n", quoted(address.as_str())));
        }
        text.push('\n');
    }
    text
}

/// Each channel the shipped fragment declares, of every component of
/// `components`, or of the one where none is declared, with the gate its
/// table writes, `policy` auto where it writes none, its binding and its
/// prereleases, with whether the fragment marks it held and its table's
/// header in the file's form, in the order the channels answer them.
fn fragment(components: &[ComponentName]) -> Vec<(DeclaredChannel, bool, String)> {
    let fragment: toml::Table = toml::from_str(GIVENS).expect("the shipped fragment parses");
    let tables = fragment["channels"]
        .as_table()
        .expect("the fragment's channels");
    let scopes: Vec<Option<ComponentName>> = if components.is_empty() {
        vec![None]
    } else {
        components.iter().cloned().map(Some).collect()
    };
    let mut channels = Vec::new();
    for (name, table) in tables {
        let key = |key: &str| table.get(key);
        let held = key("held").and_then(toml::Value::as_bool) == Some(true);
        let bound_to = key("bound_to")
            .and_then(toml::Value::as_str)
            .map(ChannelName::new);
        let policy = match key("policy").and_then(toml::Value::as_str) {
            Some("manual") => PromotionPolicy::Manual,
            _ => PromotionPolicy::Auto,
        };
        let prereleases = key("prereleases").and_then(toml::Value::as_bool) == Some(true);
        for component in &scopes {
            let header = match component {
                Some(component) => format!("[channels.{component}.{name}]"),
                None => format!("[channels.{name}]"),
            };
            channels.push((
                DeclaredChannel {
                    channel: ChannelId::new(component.clone(), ChannelName::new(name)),
                    policy,
                    bound_to: bound_to.clone(),
                    after: vec![],
                    prereleases,
                },
                held,
                header,
            ));
        }
    }
    channels.sort_by(|a, b| a.0.channel.cmp(&b.0.channel));
    channels
}

impl Rig for PolicyFileRig {
    fn profile(&self) -> String {
        "policy file".into()
    }
}

impl PolicyRig for PolicyFileRig {
    fn policy(&self) -> &dyn Policy {
        &self.policy
    }

    /// The policy file declaring `policies`, committed with the file of
    /// each root it names.
    fn at(&self, policies: &[(Audience, Required)]) -> Revision {
        let repo = &self.scratch.repo;
        let (text, roots) = policy_file(policies);
        repo.write(POLICY_FILE, &text);
        for root in roots {
            repo.write(
                &root_path(&root.name),
                std::str::from_utf8(&root.bytes).expect("a trusted root is UTF-8 JSON"),
            );
        }
        Revision::new(repo.commit("chore: the policy"))
    }

    /// The policy file declaring `components` and `channels`, committed.
    fn declaring(&self, components: &[ComponentName], channels: &[DeclaredChannel]) -> Revision {
        let repo = &self.scratch.repo;
        repo.write(POLICY_FILE, &declaring_file(components, channels));
        Revision::new(repo.commit("chore: the channels"))
    }

    /// Each channel the shipped fragment declares and does not mark
    /// held.
    fn given(&self, components: &[ComponentName]) -> Vec<DeclaredChannel> {
        fragment(components)
            .into_iter()
            .filter(|(_, held, _)| !held)
            .map(|(channel, ..)| channel)
            .collect()
    }

    /// Each channel the shipped fragment marks held, with its table's
    /// header as the line that switches it on.
    fn held(&self, components: &[ComponentName]) -> Vec<HeldChannel> {
        fragment(components)
            .into_iter()
            .filter(|(_, held, _)| *held)
            .map(|(channel, _, switch)| HeldChannel { channel, switch })
            .collect()
    }

    /// The policy file declaring `installations`, committed with the root
    /// their approvers are listed under.
    fn installations(&self, installations: &[Declares]) -> Revision {
        let repo = &self.scratch.repo;
        repo.write(
            POLICY_FILE,
            &installations_file(installations, &self.given(&[])),
        );
        let root = trusted_root(ROOT);
        repo.write(
            &root_path(ROOT),
            std::str::from_utf8(&root.bytes).expect("a trusted root is UTF-8 JSON"),
        );
        Revision::new(repo.commit("chore: the installations"))
    }

    /// The policy file writing `declarations`, committed.
    fn declares(&self, declarations: &timber_seams::Declarations) -> Revision {
        let repo = &self.scratch.repo;
        repo.write(POLICY_FILE, &declarations_file(declarations));
        Revision::new(repo.commit("chore: the declarations"))
    }

    /// Sigstore's public-good trusted root under `name`, which the policy
    /// file reads as a root naming an authority and a log.
    fn root(&self, name: &str) -> Root {
        trusted_root(name)
    }

    /// The repository removed, and git's words for reading it.
    fn unreachable(&self) -> String {
        let repo = &self.scratch.repo.path;
        fs::remove_dir_all(repo).unwrap();
        git_fails(repo, &["rev-parse", "--git-common-dir"])
    }
}

/// `declarations` as the policy file writes them: the rule as
/// `[version]`, the one component's outputs and projections at the top
/// level or each component as a `[[component]]`, and each task as
/// `[build.outputs.<output>] task`
/// (a-version-belongs-to-a-declared-component).
fn declarations_file(declarations: &timber_seams::Declarations) -> String {
    use toml::{Table, Value};
    let strings =
        |items: &[String]| Value::Array(items.iter().cloned().map(Value::String).collect());
    let packed = |component: &timber_seams::ComponentName| {
        let mut table = Table::new();
        for (output, ecosystem) in declarations
            .projections
            .get(component)
            .into_iter()
            .flatten()
        {
            table.insert(output.to_string(), Value::String(ecosystem.to_string()));
        }
        table
    };
    let mut file = Table::new();
    let rule = &declarations.rule;
    let mut version = Table::new();
    version.insert("prefix".into(), Value::String(rule.prefix.clone()));
    version.insert("initial".into(), Value::String(rule.initial.to_string()));
    version.insert("prerelease".into(), Value::String(rule.prerelease.clone()));
    version.insert(
        "features_always_bump_minor".into(),
        Value::Boolean(rule.features_always_bump_minor),
    );
    version.insert(
        "breaking_always_bump_major".into(),
        Value::Boolean(rule.breaking_always_bump_major),
    );
    file.insert("version".into(), Value::Table(version));
    match declarations.components.as_slice() {
        [one] if one.name.as_str() == timber_seams::REPOSITORY_COMPONENT => {
            let outputs: Vec<String> = one.outputs.iter().map(ToString::to_string).collect();
            file.insert("outputs".into(), strings(&outputs));
            file.insert("projections".into(), Value::Table(packed(&one.name)));
        }
        components => {
            let tables = components
                .iter()
                .map(|component| {
                    let outputs: Vec<String> =
                        component.outputs.iter().map(ToString::to_string).collect();
                    let mut table = Table::new();
                    table.insert("name".into(), Value::String(component.name.to_string()));
                    table.insert("outputs".into(), strings(&outputs));
                    table.insert("paths".into(), strings(&component.paths));
                    table.insert("prefix".into(), Value::String(component.prefix.clone()));
                    table.insert("projections".into(), Value::Table(packed(&component.name)));
                    Value::Table(table)
                })
                .collect();
            file.insert("component".into(), Value::Array(tables));
        }
    }
    let mut outputs = Table::new();
    for (output, task) in &declarations.tasks {
        let mut table = Table::new();
        table.insert("task".into(), Value::String(task.to_string()));
        outputs.insert(output.to_string(), Value::Table(table));
    }
    let mut build = Table::new();
    build.insert("outputs".into(), Value::Table(outputs));
    file.insert("build".into(), Value::Table(build));
    toml::to_string(&file).expect("declarations write as TOML")
}

#[test]
fn the_policy_group_over_the_policy_file() {
    let report = run(policy::GROUP, &policy::scenarios(), &|| {
        Box::new(PolicyFileRig::new())
    });
    assert_eq!(report.profile, "policy file");
    assert_eq!(report.not_applicable, [], "{report}");
    report.assert();
}

/// The file is read from the tree of the revision asked, never from the
/// working tree; a revision with no file is read as none; a revision the
/// repository does not hold is absent for every operation; and a read
/// writes nothing (the-policy-is-read-from-a-landed-revision).
#[test]
fn the_file_is_read_with_git_at_the_revision_alone() {
    let scratch = Scratch::new();
    let repo = &scratch.repo;
    let policy = PolicyFile::new(&repo.path);
    let laptop = "[signers.laptop]\nssh = \"ssh-ed25519 AAAA\"\nkinds = [\"provenance\"]\n\n\
                  [acceptance]\nrequire = [{ kind = \"provenance\", signers = [\"laptop\"] }]\n";
    repo.write(POLICY_FILE, laptop);
    let at = Revision::new(repo.commit("chore: the policy"));
    repo.write(
        POLICY_FILE,
        "[signers.stranger]\nssh = \"ssh-ed25519 CCCC\"\nkinds = [\"provenance\"]\n\n\
         [acceptance]\nrequire = [{ kind = \"provenance\", signers = [\"stranger\"] }]\n",
    );
    let named: Vec<String> = policy
        .policy_for(&at, &Audience::Acceptance)
        .unwrap()
        .claims()
        .iter()
        .flat_map(|c| &c.signers)
        .map(|s| s.id.as_str().to_string())
        .collect();
    assert_eq!(named, ["laptop"]);
    let edited = repo.git(&["status", "--porcelain"]);
    assert_eq!(edited, format!(" M {POLICY_FILE}"));

    fs::remove_file(repo.path.join(POLICY_FILE)).unwrap();
    let none = Revision::new(repo.commit("chore: no policy"));
    assert!(
        matches!(
            policy.policy_for(&none, &Audience::Acceptance),
            Err(SeamError::Absent(_))
        ),
        "a revision with no file answers no policy for acceptance"
    );
    assert_eq!(policy.installations(&none), Ok(vec![]));

    let missing = Revision::new("0000000000000000000000000000000000000001");
    let absent = SeamError::absent(
        &Source::new(Seam::Policy, "policy file"),
        format!("revision {missing}"),
    );
    assert_eq!(
        policy.policy_for(&missing, &Audience::Acceptance),
        Err(absent.clone())
    );
    assert_eq!(policy.channels(&missing), Err(absent.clone()));
    assert_eq!(policy.installations(&missing), Err(absent.clone()));
    assert_eq!(policy.cache_kept(&missing), Err(absent));
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

// Requirement: Policy shows the trust domains it pins

/// A domain's digest, `sha256:` and 64 lowercase hex digits.
const LOCAL: &str = "sha256:9be0c1a4e1f0b7d6c5a4938271605f4e3d2c1b0a99887766554433221100ffee";

/// The built binary run with `args` in the scratch repository, whose
/// landing is its own `main`: its home, configuration, state, cache and
/// data in the scratch directory's `host/`, the host's file binding that
/// landing alone, and no drive named.
fn timber(scratch: &Scratch, args: &[&str]) -> (i32, String) {
    let host = scratch.path().join("host");
    let config = host.join("config/timber/config.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "[landing]\nbranch = {}\n").unwrap();
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_timber"));
    command
        .args(args)
        .current_dir(&scratch.repo.path)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("TIMBER_DRIVE");
    for (name, dir) in crate::scratch::HOME_ENV {
        let dir = host.join(dir);
        fs::create_dir_all(&dir).unwrap();
        command.env(name, dir);
    }
    let out = command.output().expect("the binary runs");
    let printed = String::from_utf8(out.stdout).unwrap();
    let code = out.status.code().expect("the binary exits");
    assert!(
        code == 0,
        "timber {args:?} exited {code}: {printed}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    (code, printed)
}

/// `text` committed as the policy file on the scratch repository's
/// `main`, its landing.
fn landed(scratch: &Scratch, text: &str) {
    scratch.repo.write(POLICY_FILE, text);
    scratch.repo.commit("chore: the policy");
}

#[test]
fn policy_through_the_binary_shows_the_domain_its_file_pins() {
    let scratch = Scratch::new();
    landed(&scratch, &format!("[roots.local]\ndomain = \"{LOCAL}\"\n"));

    let (code, printed) = timber(&scratch, &["policy", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: serde_json::Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(
        printed["value"]["domains"],
        serde_json::json!({ "answer": "ok", "value": [{ "root": "local", "domain": LOCAL }] }),
        "{printed}"
    );

    let (code, text) = timber(&scratch, &["policy"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.contains(&format!("trust domains\n  local pins {LOCAL}\n")),
        "{text}"
    );
}

#[test]
fn policy_through_the_binary_answers_no_domain_where_its_file_pins_none() {
    let scratch = Scratch::new();
    landed(&scratch, "[cache]\nkeep_days = 7\n");
    let (code, printed) = timber(&scratch, &["policy", "--json"]);
    assert_eq!(code, 0, "{printed}");
    let printed: serde_json::Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(
        printed["value"]["domains"],
        serde_json::json!({ "answer": "ok", "value": [] }),
        "{printed}"
    );
}
