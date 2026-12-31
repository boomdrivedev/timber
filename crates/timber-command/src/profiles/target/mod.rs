//! The target seam's profiles, each by the profile name an installation's
//! `target` table names it by, and the binding of every one built. The
//! repository's installations pick among them
//! (the-host-binds-its-seams-in-one-file): a profile bound once serves
//! every installation that names it, each handed its own settings as the
//! policy answers them. Every profile reads a version's files through
//! [`file_artifact`], the clan push profile a closure's form through
//! [`nix_closure`], so none calls another
//! (each-seam-is-reached-through-one-interface).
//!
//! Each target is an adapter by the name an installation's `target` table
//! names (timber-meets-each-system-through-an-adapter): the three profiles
//! in code, `clan`, `dash0` and `jira_version`, are adapters of timber's own by their
//! names, and [`adapter`] holds the target over a definition in TOML,
//! timber's own, the host's or the repository's, and the maker of targets
//! from the repository's. timber ships five definitions, `alchemy`,
//! `cloudflare_workers`, `github_release`, `nix_cache` and `onepassword`, by
//! which `timber init` makes a place for keys and nothing deploys; the definition
//! of `github_release` names timber's code for its reads,
//! [`github_release`], and each run of `gh` by its role.

pub mod adapter;
pub mod dash0;
pub mod file_artifact;
pub mod github_release;
pub mod jira_version;
pub mod nix_closure;
pub mod nix_fleet;

use std::collections::BTreeMap;
use std::path::Path;

use timber_core::stored::Reach;
use timber_seams::{
    DriveStore, Installation, RepositoryName, Seam, SeamError, SeamResult, Source, Store, Stores,
    Target, TargetProfile,
};

use adapter::definition::Definition;
use adapter::{Adapter, NothingOf, PlaceOf};
use dash0::Dash0;
use jira_version::JiraVersion;
use nix_fleet::push::{self, ClanPush};

/// What a target reads a version through, each its own, since a store is
/// not shared: the opener of the store each version's record names, which
/// an apply reads the version in, and the drive store and the bound store,
/// through which a target that reads a version by its tag finds it by its
/// record first, and in the bound store where no record names it
/// (a-published-version-stays-where-it-was-published).
pub struct Reaching {
    pub stores: Box<dyn Stores>,
    pub drive_store: Box<dyn DriveStore>,
    pub store: Box<dyn Store>,
}

impl Reaching {
    /// What a version is found by its tag through
    /// ([`timber_core::stored::of_tag_in`]).
    pub fn reach(&self) -> Reach<'_> {
        Reach {
            drive_store: self.drive_store.as_ref(),
            stores: self.stores.as_ref(),
            store: self.store.as_ref(),
        }
    }
}

/// What a test's target reads through: each version in `store`, whatever
/// its record names, and a drive store holding no record.
#[cfg(test)]
pub(crate) fn one_store<S: Store + Clone + 'static>(store: S) -> Reaching {
    Reaching {
        stores: Box::new(timber_fakes::OneStore(store.clone())),
        drive_store: Box::new(timber_fakes::FakeDriveStore::new()),
        store: Box::new(store),
    }
}

/// Every target profile built, by its profile name
/// (the-host-binds-its-seams-in-one-file), each reading a version's index
/// and its files in the store the version's record names, through what
/// `reaching` binds for it, since a store is not shared
/// (a-published-version-stays-where-it-was-published): the Dash0 target, which names its markers for
/// `repository`, the checkout's repository; the Jira target, which names its
/// own so and reads no file of a version; and the clan push
/// profile, which runs the fleet's own tools against `checkout`, the
/// checkout's path, and keeps its markers under `repository`. A profile
/// whose repository is unread answers why at every operation that needs
/// it. No profile is bound with a credential: each operation is handed
/// those the core read (timber-keeps-no-credential).
///
/// Beside them, each definition timber ships, `alchemy`,
/// `cloudflare_workers`, `github_release`, `nix_cache` and `onepassword`, read through
/// the one reader of definitions, and then each of `adapters`, the
/// host's, read from its bindings file, each an [`Adapter`] in `checkout`
/// and `repository` over what `reaching` binds for it: a definition of the host's
/// stands over timber's own of its name, a code profile or a definition,
/// whole (timber-meets-each-system-through-an-adapter,
/// a-github-release-target-runs-gh-with-a-token-read-at-use).
pub fn bound(
    reaching: &dyn Fn() -> SeamResult<Reaching>,
    checkout: &Path,
    repository: SeamResult<RepositoryName>,
    adapters: &[Definition],
) -> SeamResult<BTreeMap<TargetProfile, Box<dyn Target>>> {
    let mut bound = code(reaching, checkout, repository.clone())?;
    let own = SHIPPED
        .iter()
        .map(|(.., place, nothing)| Some((*place, *nothing)));
    let own = shipped()?.into_iter().zip(own);
    let hosts = adapters.iter().map(|definition| (definition.clone(), None));
    for (definition, place) in own.chain(hosts) {
        let name = TargetProfile::new(definition.name.as_str());
        let adapter = Adapter::new(definition, checkout, repository.clone(), reaching()?);
        let adapter = match place {
            Some((place, nothing)) => adapter.shipped(place, nothing),
            None => adapter,
        };
        bound.insert(name, Box::new(adapter));
    }
    Ok(bound)
}

/// The definitions timber ships, each a TOML file embedded in the binary
/// holding `[adapters.<name>]`, by its name, with where it puts an installation
/// and, for a read whose program can say it, how it says that nothing is there.
const SHIPPED: &[(&str, &str, PlaceOf, Option<NothingOf>)] = &[
    (
        adapter::alchemy::NAME,
        adapter::alchemy::DEFINITION,
        adapter::alchemy::place,
        Some(adapter::alchemy::nothing),
    ),
    (
        adapter::cloudflare_workers::NAME,
        adapter::cloudflare_workers::DEFINITION,
        adapter::cloudflare_workers::place,
        Some(adapter::cloudflare_workers::nothing),
    ),
    (
        adapter::github_release::NAME,
        adapter::github_release::DEFINITION,
        adapter::github_release::place,
        None,
    ),
    (
        adapter::nix_cache::NAME,
        adapter::nix_cache::DEFINITION,
        adapter::nix_cache::place,
        None,
    ),
    (
        adapter::onepassword::NAME,
        adapter::onepassword::DEFINITION,
        adapter::onepassword::place,
        None,
    ),
];

/// Each definition timber ships, read through the one reader with the
/// origin `timber's own <name>`.
pub fn shipped() -> SeamResult<Vec<Definition>> {
    SHIPPED
        .iter()
        .map(|(name, text, ..)| read_shipped(name, text))
        .collect()
}

/// The definition of `name` that `text`, a file of timber's own holding
/// `[adapters.<name>]`, writes, read through the one reader with the
/// origin `timber's own <name>`.
pub fn read_shipped(name: &str, text: &str) -> SeamResult<Definition> {
    let source = Source::new(Seam::Target, name);
    let origin = format!("timber's own {name}");
    let unreadable =
        |said: String| SeamError::unreadable(&source, format!("{origin} definition"), Some(said));
    let file: toml::Table = toml::from_str(text).map_err(|e| unreadable(e.to_string()))?;
    let table = file
        .get("adapters")
        .and_then(|a| a.get(name))
        .and_then(toml::Value::as_table)
        .ok_or_else(|| unreadable(format!("it holds no [adapters.{name}]")))?;
    adapter::definition::read_own(table, name, &origin).map_err(unreadable)
}

/// That nothing is live on `installation` yet, answered only where what the
/// target reads through says so: a read that failed is unreadable
/// (absent-refused-and-unreadable-are-three-answers).
fn nothing_live(source: &Source, installation: &Installation) -> SeamError {
    let component = installation.channel.component_name();
    let what = format!(
        "version live on installation {} of {component}",
        installation.name
    );
    SeamError::absent(source, what)
}

/// The three target profiles timber holds in code, by their names.
fn code(
    reaching: &dyn Fn() -> SeamResult<Reaching>,
    checkout: &Path,
    repository: SeamResult<RepositoryName>,
) -> SeamResult<BTreeMap<TargetProfile, Box<dyn Target>>> {
    Ok(BTreeMap::from([
        (
            TargetProfile::new(dash0::PROFILE),
            Box::new(Dash0::new(reaching()?.stores, repository.clone())) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(jira_version::PROFILE),
            Box::new(JiraVersion::new(repository.clone())) as Box<dyn Target>,
        ),
        (
            TargetProfile::new(push::PROFILE),
            Box::new(ClanPush::new(reaching()?.stores, checkout, repository)) as Box<dyn Target>,
        ),
    ]))
}

#[cfg(test)]
mod tests {

    use serde_json::json;
    use timber_fakes::FakeStore;
    use timber_seams::{
        Adapters, AppliedBy, ChannelId, ChannelName, ComponentName, CredentialName, Digest, Given,
        IndexMeta, Installation, InstallationName, Manifest, Verified, Version,
    };

    use super::*;
    use crate::profiles::run::stand_in::StandIn;

    fn store() -> SeamResult<Reaching> {
        Ok(one_store(FakeStore::new()))
    }

    fn repository() -> SeamResult<RepositoryName> {
        Ok(RepositoryName {
            owner: "acme".into(),
            name: "web".into(),
        })
    }

    /// The host's `[adapters.<name>]` of `text`, as its bindings file
    /// writes it.
    fn hosts(name: &str, text: &str) -> Definition {
        adapter::definition::read(
            &toml::from_str(text).unwrap(),
            name,
            "/home/a/.config/timber/config.toml",
        )
        .unwrap()
    }

    /// Every target bound on a host whose bindings file defines `host`.
    fn bound_with(host: Definition) -> BTreeMap<TargetProfile, Box<dyn Target>> {
        bound(&store, Path::new("/work/checkout"), repository(), &[host]).unwrap()
    }

    /// The installation `cache` of `web`, its table `settings`.
    fn cache(settings: serde_json::Value) -> Installation {
        Installation {
            name: InstallationName::new("cache"),
            channel: ChannelId::new(Some(ComponentName::new("web")), ChannelName::new("beta")),
            waits: false,
            settings,
        }
    }

    /// The installation `github` of `flume`, its table `settings`.
    fn github(settings: serde_json::Value) -> Installation {
        Installation {
            name: InstallationName::new("github"),
            channel: ChannelId::new(
                Some(ComponentName::new("flume")),
                ChannelName::new("stable"),
            ),
            waits: false,
            settings,
        }
    }

    /// The target bound as `github_release` is the adapter over timber's
    /// own definition: it answers desired, and refuses a table, as the
    /// adapter's reader does, and names the table's credential; a host's
    /// `[adapters.github_release]` stands over it whole
    /// (timber-meets-each-system-through-an-adapter).
    #[test]
    fn timbers_own_github_release_is_its_definition() {
        let head = || Ok(Digest::of(b"head"));
        let table = json!({ "credential": "FLUME_RELEASES", "files": [] });
        let bound_here = |adapters: &[Definition]| {
            bound(&store, Path::new("/work/checkout"), repository(), adapters).unwrap()
        };
        let own = bound_here(&[]);
        let target = &own[&TargetProfile::new(github_release::PROFILE)];
        assert_eq!(
            target.desired(&github(table.clone()), &head),
            Ok(Digest::of(b"head"))
        );
        assert_eq!(
            target.credentials(&github(table.clone())),
            Ok(vec![CredentialName::of("FLUME_RELEASES").unwrap()])
        );
        let mut foreign = table.clone();
        foreign["token"] = json!("a token");
        match target.desired(&github(foreign), &head) {
            Err(SeamError::Unreadable(u)) => assert_eq!(
                u.said.as_deref(),
                Some(
                    "the table names token, which the github_release adapter does not read; the \
                     github_release adapter reads draft, files, proof, credential and pass_env"
                ),
                "{u:?}"
            ),
            other => panic!("the target bound as github_release answered {other:?}"),
        }

        let host = hosts(
            github_release::PROFILE,
            "apply = [[\"gh\", \"release\", \"view\", \"{{tag}}\"]]\n",
        );
        let hosts = bound_here(&[host]);
        let target = &hosts[&TargetProfile::new(github_release::PROFILE)];
        assert_eq!(
            target.desired(&github(json!({})), &head),
            Ok(Digest::of(b"head"))
        );
        match target.desired(&github(table), &head) {
            Err(SeamError::Unreadable(u)) => {
                assert!(
                    u.said.as_deref().is_some_and(
                        |said| said.ends_with("the github_release adapter reads pass_env")
                    ),
                    "{u:?}"
                )
            }
            other => panic!("the host's github_release answered {other:?}"),
        }
    }

    // Requirement: A target says the place where it puts an installation

    /// Where the target `profile` of `bound` puts `preview` of `web` for the
    /// channel `alpha/x`, with the table `settings`.
    fn place(
        bound: &BTreeMap<TargetProfile, Box<dyn Target>>,
        profile: &str,
        settings: serde_json::Value,
    ) -> Option<timber_seams::TargetPlace> {
        let web = Some(ComponentName::new("web"));
        let preview = Installation {
            name: InstallationName::new("preview"),
            channel: ChannelId::new(web, ChannelName::new("alpha/x")),
            waits: false,
            settings,
        };
        bound[&TargetProfile::new(profile)].place(&preview).unwrap()
    }

    /// Every target that timber ships and that deploys, each asked: the place as
    /// its settings fill, with the setting that says it.
    #[test]
    fn each_target_says_where_its_settings_put_an_installation() {
        let bound = bound(&store, Path::new("/work/checkout"), repository(), &[]).unwrap();
        let worker = |folder: &str| {
            let place = format!("the Worker that the Wrangler configuration in {folder} names");
            Some((place, None))
        };
        let at = |place: &str, setting: Option<&'static str>| Some((place.to_string(), setting));
        let clan = json!({ "machine": "srv", "closure": "srv" });
        let dash0 = json!({
            "api": "https://api.us-east-1.aws.dash0.com/",
            "dataset": "web",
            "credential": "DASH0",
            "dashboards": ["dashboards"],
        });
        let jira = json!({
            "site": "https://acme.atlassian.net",
            "project": "SHOP",
            "credential": "JIRA",
        });
        let cases = [
            (
                "alchemy",
                json!({ "stage": "preview" }),
                at("the stage preview of the stack web", Some("stage")),
            ),
            (
                "alchemy",
                json!({ "stage": "p-{{channel_slug}}", "folder": "infra" }),
                at("the stage p-alpha-x of the stack web", Some("stage")),
            ),
            ("cloudflare_workers", json!({}), worker("the checkout")),
            (
                "cloudflare_workers",
                json!({ "folder": "./site/" }),
                worker("site"),
            ),
            // The configuration there is a file, whose name for the Worker holds
            // no channel, so the folder gives no channel a Worker of its own.
            (
                "cloudflare_workers",
                json!({ "folder": "sites/{{channel_slug}}" }),
                worker("sites/{{channel_slug}}"),
            ),
            (
                "github_release",
                json!({ "credential": "RELEASES" }),
                at("the release that GitHub marks latest", None),
            ),
            (
                "github_release",
                json!({ "credential": "RELEASES", "draft": true }),
                at("the repository's tag v<major>", None),
            ),
            (
                "nix_cache",
                json!({ "attic": "ci:web", "build": "packages", "list": "set" }),
                None,
            ),
            ("clan", clan, at("the machine srv", Some("machine"))),
            (
                "dash0",
                dash0,
                at(
                    "the dataset web of https://api.us-east-1.aws.dash0.com",
                    Some("dataset"),
                ),
            ),
            (
                "jira_version",
                jira,
                at(
                    "the project SHOP of https://acme.atlassian.net",
                    Some("project"),
                ),
            ),
        ];
        for (profile, settings, expected) in &cases {
            let said = place(&bound, profile, settings.clone());
            let holds = said.as_ref().is_some_and(|it| it.holds_the_channel);
            assert_eq!(holds, *profile == "alchemy", "{profile}");
            let not_taken = said.as_ref().and_then(|it| it.not_taken.clone());
            assert_eq!(not_taken, None, "{profile}");
            let told = said.map(|it| (it.place, it.setting));
            let expected = expected.clone();
            let expected = expected.map(|(place, setting)| (place, setting.map(str::to_string)));
            assert_eq!(told, expected, "{profile} with {settings}");
        }
        for name in bound.keys().filter(|name| name.as_str() != "onepassword") {
            let asked = cases.iter().any(|(profile, ..)| *profile == name.as_str());
            assert!(asked, "{name} is not asked where it puts an installation");
        }
    }

    /// Alchemy takes no `/` in a stage, which the true name of the channel holds.
    #[test]
    fn a_stage_that_fills_to_a_slash_is_no_place_that_alchemy_takes() {
        let bound = bound(&store, Path::new("/work/checkout"), repository(), &[]).unwrap();
        let said = place(&bound, "alchemy", json!({ "stage": "p-{{channel}}" })).unwrap();
        let words = said.not_taken.unwrap();
        assert!(words.contains("p-alpha/x"), "{words}");
        assert!(words.contains("no / in a stage"), "{words}");
    }

    /// timber cannot judge the runs of a host's or a repository's definition,
    /// one of the name of timber's own among them.
    #[test]
    fn a_definition_of_another_says_no_place() {
        const FIXED: &str = "apply = [[\"wrangler\", \"deploy\", \"--name\", \"site\"]]\n";
        let name = adapter::cloudflare_workers::NAME;
        let hosts = bound_with(hosts(name, FIXED));
        assert_eq!(place(&hosts, name, json!({})), None);
        let made = adapter::Made::new(Box::new(store), Path::new("/work/checkout"), repository());
        let defined = json!({ "apply": [["wrangler", "deploy", "--name", "site"]] });
        let profile = TargetProfile::new(name);
        let made = BTreeMap::from([(profile.clone(), made.defined(&profile, &defined).unwrap())]);
        assert_eq!(place(&made, name, json!({})), None);
    }

    // Requirement: The target says that a GitHub job gives its token

    /// GitHub Actions gives the credentials of `github_release`, timber's
    /// own and a repository's of that name, and a kind gives none; each
    /// other target's are always keys.
    #[test]
    fn who_gives_the_credentials_of_each_adapter() {
        let job = AppliedBy::Ci("github-actions".into());
        let kind = AppliedBy::Kind("timber/apply".into());
        let bound = bound(&store, Path::new("/work/checkout"), repository(), &[]).unwrap();
        let name = TargetProfile::new(github_release::PROFILE);
        let own = &bound[&name];
        assert_eq!(own.run_gives_credentials(&job), Ok(true));
        assert_eq!(own.run_gives_credentials(&kind), Ok(false));

        let made = adapter::Made::new(Box::new(store), Path::new("/work/checkout"), repository());
        let defined = json!({ "apply": [["gh", "release", "view", "{{tag}}"]] });
        let repositorys = made.defined(&name, &defined).unwrap();
        assert_eq!(repositorys.run_gives_credentials(&job), Ok(true));
        assert_eq!(repositorys.run_gives_credentials(&kind), Ok(false));

        for (other, target) in bound.iter().filter(|(other, _)| **other != name) {
            assert_eq!(target.run_gives_credentials(&job), Ok(false), "{other}");
        }
    }

    // Requirement: A target gives the settings that it is handed

    /// timber's own `github_release` and a host's are handed the job's token
    /// for a credential that a job's table leaves out; a repository's own
    /// and every other target are handed the table as written, and so is
    /// each that nothing, a kind or another service runs.
    #[test]
    fn who_fills_in_the_credential_of_a_release() {
        let job = AppliedBy::Ci("github-actions".into());
        let name = TargetProfile::new(github_release::PROFILE);
        let bare = json!({ "files": ["a"] });
        let filled = json!({ "files": ["a"], "credential": "TIMBER_GITHUB_TOKEN" });
        let own = bound(&store, Path::new("/work/checkout"), repository(), &[]).unwrap();
        let hosts = bound_with(hosts(
            github_release::PROFILE,
            "apply = [[\"gh\", \"release\", \"view\", \"{{tag}}\"]]\n",
        ));
        let made = adapter::Made::new(Box::new(store), Path::new("/work/checkout"), repository());
        let defined = json!({ "apply": [["gh", "release", "view", "{{tag}}"]] });
        let repositorys = made.defined(&name, &defined).unwrap();

        for target in [&own[&name], &hosts[&name]] {
            assert_eq!(
                target.settings_handed(&bare, Some(&job)),
                Ok(filled.clone())
            );
            for named in [
                json!({ "credential": "RELEASES" }),
                json!({ "credential": null }),
                json!({ "credentials": {} }),
                json!("no table"),
            ] {
                let handed = target.settings_handed(&named, Some(&job));
                assert_eq!(handed, Ok(named));
            }
            for runs in [
                None,
                Some(AppliedBy::Kind("github-actions".into())),
                Some(AppliedBy::Ci("builds".into())),
            ] {
                let handed = target.settings_handed(&bare, runs.as_ref());
                assert_eq!(handed, Ok(bare.clone()), "{runs:?}");
            }
        }
        let others = own.iter().filter(|(other, _)| **other != name);
        let others = others.map(|(_, target)| target.as_ref());
        for target in others.chain([repositorys.as_ref()]) {
            let handed = target.settings_handed(&bare, Some(&job));
            assert_eq!(handed, Ok(bare.clone()));
        }
    }

    // Requirement: The repository's definition stands over the host's, and the host's over timber's own

    /// The host's `[adapters.dash0]` is bound by that name in place of
    /// timber's Dash0 target in code: its current answers in the adapter's
    /// words, and no program runs.
    #[test]
    fn the_hosts_definition_stands_over_timbers_code() {
        let bound = bound_with(hosts(
            "dash0",
            "apply = [[\"dash0\", \"apply\", \"{{dataset}}\"]]\n[settings]\ndataset = {}\n",
        ));
        let names: Vec<&str> = bound.keys().map(TargetProfile::as_str).collect();
        assert_eq!(
            names,
            [
                "alchemy",
                "clan",
                "cloudflare_workers",
                "dash0",
                "github_release",
                "jira_version",
                "nix_cache",
                "onepassword"
            ]
        );
        match bound[&TargetProfile::new("dash0")]
            .current(&cache(json!({ "dataset": "web" })), &Given::none())
        {
            Err(SeamError::Unreadable(u)) => assert_eq!(
                u.said.as_deref(),
                Some(
                    "the dash0 adapter reads nothing of what runs, so it holds no marker of what \
                     it applied"
                ),
                "{u:?}"
            ),
            other => panic!("the target bound as dash0 answered {other:?}"),
        }
    }

    /// The host's `[adapters.nix_cache]` is bound by that name in place of
    /// timber's shipped definition, whole: its apply runs the host's
    /// program alone, never the shipped `sh`, and its table is the host's,
    /// so a table the shipped definition reads names keys it does not.
    #[test]
    fn the_hosts_definition_stands_over_timbers_shipped_nix_cache() {
        let attic = StandIn::quiet("attic");
        let sh = StandIn::quiet("sh");
        let fake = FakeStore::new();
        let opened = fake.clone();
        let opening = move || Ok(one_store(opened.clone()));
        let bound = bound(
            &opening,
            Path::new("/work/checkout"),
            repository(),
            &[hosts(
                "nix_cache",
                "apply = [[\"attic\", \"push\", \"{{cache}}\"]]\n[settings]\ncache = {}\n",
            )],
        )
        .unwrap();
        let target = &bound[&TargetProfile::new("nix_cache")];
        let version = Version::new("1.2.0");
        let index = IndexMeta::new(ComponentName::new("web"), version.clone(), vec![]).unwrap();
        let digest = fake.put_artifact(&Manifest::Index(index)).unwrap().digest;
        let verified = adapter::proof::proven(Verified::new(
            digest,
            version,
            "web-v1.2.0",
            Source::new(Seam::Store, timber_fakes::PROFILE),
        ));
        target
            .apply(
                &cache(json!({ "cache": "fleet" })),
                &verified,
                &Given::none(),
            )
            .unwrap();
        let pushed: Vec<Vec<String>> = attic.calls().iter().map(|c| c.args_text()).collect();
        assert_eq!(pushed, [vec!["push", "fleet"]]);
        assert!(sh.calls().is_empty(), "the shipped definition's sh ran");

        let shipped = json!({ "attic": "fleet:site", "build": "packages", "list": "site" });
        match target.desired(&cache(shipped), &|| Ok(verified.index().clone())) {
            Err(SeamError::Unreadable(u)) => assert!(
                u.said.as_deref().is_some_and(|said| said.starts_with(
                    "the table names attic, which the \
                                                          nix_cache adapter does not read"
                )),
                "{u:?}"
            ),
            other => panic!("the host's nix_cache read the shipped table: {other:?}"),
        }
    }
}
