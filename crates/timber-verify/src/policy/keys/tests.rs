//! Each table of the policy file held to its keys: a known key with one
//! letter left out, every name that the writer chooses, the words of each
//! refusal, and, over files drawn from known keys, that the walk takes out
//! an unknown key and nothing else.

use proptest::prelude::*;

use super::*;

/// The file `text` walked: what the walk found, and the file it left.
fn walked(text: &str) -> (Vec<Unknown>, Table) {
    let mut file: Table = toml::from_str(text).unwrap_or_else(|e| panic!("{text}\n{e}"));
    let found = walk(&mut file);
    (found, file)
}

/// The words of each key found in `text`.
fn said(text: &str) -> Vec<String> {
    walked(text).0.iter().map(Unknown::to_string).collect()
}

/// Each table that the file is held to: the lines before a key of it, `%`
/// standing where the key is written, the table as an answer names it, and
/// its keys.
const TABLES: [(&str, Option<&str>, &Keys); 42] = [
    ("%", None, &TOP),
    ("[signers.main]\n%", Some("[signers.main]"), &SIGNER),
    ("[roots.acme]\n%", Some("[roots.acme]"), &ROOT),
    ("[acceptance]\n%", Some("[acceptance]"), &AUDIENCE),
    (
        "[acceptance]\nrequire = [{ % }]",
        Some("[acceptance] require"),
        &ENTRY,
    ),
    ("[layout]\n%", Some("[layout]"), &AUDIENCE),
    (
        "[layout]\nrequire = [{ % }]",
        Some("[layout] require"),
        &ENTRY,
    ),
    ("[upstream]\n%", Some("[upstream]"), &UPSTREAM),
    (
        "[upstream]\nrequire = [{ % }]",
        Some("[upstream] require"),
        &ENTRY,
    ),
    ("[cache]\n%", Some("[cache]"), &CACHE),
    ("[channels.stable]\n%", Some("[channels.stable]"), &CHANNEL),
    (
        "[channels.stable]\nrequire = [{ % }]",
        Some("[channels.stable] require"),
        &ENTRY,
    ),
    (
        "[[component]]\nname = \"web\"\n[channels.web.stable]\n%",
        Some("[channels.web.stable]"),
        &CHANNEL,
    ),
    (
        "[installations.live]\n%",
        Some("[installations.live]"),
        &INSTALLATION,
    ),
    (
        "[installations.live]\nrequire = [{ % }]",
        Some("[installations.live] require"),
        &ENTRY,
    ),
    (
        "[[component]]\nname = \"web\"\n[installations.web.live]\n%",
        Some("[installations.web.live]"),
        &INSTALLATION,
    ),
    (
        "[installations.live]\nchannel = \"beta\"\n[installations.live.runs]\n%",
        Some("[installations.live.runs]"),
        &RUNS,
    ),
    (
        "[installations.live]\nchannel = \"beta\"\n[installations.live.agents]\n%",
        Some("[installations.live.agents]"),
        &AGENTS,
    ),
    (
        "[integrations.github.runs]\n%",
        Some("[integrations.github.runs]"),
        &RUNS,
    ),
    (
        "[integrations.github.deployments]\n%",
        Some("[integrations.github.deployments]"),
        &DEPLOYMENTS,
    ),
    (
        "[integrations.github.releases.cli.runs]\n%",
        Some("[integrations.github.releases.cli.runs]"),
        &RUNS,
    ),
    (
        "[integrations.github.releases.cli.agents]\n%",
        Some("[integrations.github.releases.cli.agents]"),
        &AGENTS,
    ),
    (
        "[integrations.github.releases.cli]\nrequire = [{ % }]",
        Some("[integrations.github.releases.cli] require"),
        &ENTRY,
    ),
    (
        "[adapters.tracker]\nrelease = \"a\"\n[adapters.tracker.runs]\n%",
        Some("[adapters.tracker.runs]"),
        &RUNS,
    ),
    (
        "[adapters.tracker.tells]\n%",
        Some("[adapters.tracker.tells]"),
        &DEFINITION_TELLS,
    ),
    (
        "[adapters.tracker.tells.deployment]\n%",
        Some("[adapters.tracker.tells.deployment]"),
        &DEFINITION_TELL,
    ),
    ("[[component]]\n%", Some("[[component]]"), &COMPONENT),
    (
        "[[component]]\nname = \"web\"\nwithdrawn = [{ % }]",
        Some("[[component]] web withdrawn"),
        &WITHDRAWN,
    ),
    (
        "[[component]]\nname = \"web\"\nprojections = { site = { % } }",
        Some("[[component]] web projections.site"),
        &PROJECTION,
    ),
    (
        "[projections.site]\n%",
        Some("[projections.site]"),
        &PROJECTION,
    ),
    ("[version]\n%", Some("[version]"), &VERSION),
    ("[build]\n%", Some("[build]"), &BUILD),
    (
        "[build.outputs.site]\n%",
        Some("[build.outputs.site]"),
        &OUTPUT,
    ),
    ("[workflow]\n%", Some("[workflow]"), &WORKFLOW),
    ("[publish]\n%", Some("[publish]"), &PUBLISH),
    ("[publish.runs]\n%", Some("[publish.runs]"), &PUBLISH_RUNS),
    ("[ci]\n%", Some("[ci]"), &CI),
    ("[ci.codebuild]\n%", Some("[ci.codebuild]"), &CI_CODEBUILD),
    ("[adapters.fly]\n%", Some("[adapters.fly]"), &DEFINITION),
    (
        "[adapters.fly.settings.app]\n%",
        Some("[adapters.fly.settings.app]"),
        &DEFINITION_SETTING,
    ),
    (
        "[adapters.fly.read]\n%",
        Some("[adapters.fly.read]"),
        &DEFINITION_READ,
    ),
    (
        "[adapters.fly.keys.FLY_API_TOKEN]\n%",
        Some("[adapters.fly.keys.FLY_API_TOKEN]"),
        &DEFINITION_KEY,
    ),
];

/// Every known key of every table, each of its letters left out in turn,
/// is found in its table, and the answer names a known key as close: the
/// one it was, or, where two are, one no further.
#[test]
fn unknown_key_of_each_table_names_the_known_key_with_a_letter_more() {
    for (text, table, keys) in TABLES {
        for known in keys.read {
            for left_out in 0..known.len() {
                let mut key = known.to_string();
                key.remove(left_out);
                if key.is_empty() || keys.knows(&key) {
                    continue;
                }
                let text = text.replace('%', &format!("{key} = 1"));
                let (found, _) = walked(&text);
                let [one] = found.as_slice() else {
                    panic!("{text}\nfound {found:?}")
                };
                assert_eq!(one.table.as_deref(), table, "{text}");
                assert_eq!(one.key, key, "{text}");
                let instead = one.instead.unwrap_or_else(|| panic!("{text}\nnames none"));
                assert_eq!(strsim::osa_distance(&key, instead), 1, "{text}");
                if !keys
                    .read
                    .iter()
                    .any(|k| k != known && strsim::osa_distance(&key, k) == 1)
                {
                    assert_eq!(instead, *known, "{text}");
                }
            }
        }
    }
}

/// `asking`'s two keys, as the tables above are held.
#[test]
fn unknown_key_of_an_adapters_asking_names_its_table() {
    assert_eq!(
        said("[adapters.fly.asking]\nterminl = \"\"\n"),
        ["[adapters.fly.asking] names terminl, which timber does not know: write terminal in its place"]
    );
}

/// A name that the writer chooses is never judged, nor what an adapter
/// reads under `target`, nor a value of a form that its reader refuses.
#[test]
fn unknown_key_is_never_a_name_the_writer_chooses() {
    for text in [
        "[channels.stabel]\npolicy = \"manual\"\n",
        "[channels.\"alpah/*\"]\nbranches = \"bolt/*\"\n",
        "[channels.stabel]\n",
        "[installations.chanel]\nchannel = \"beta\"\n",
        "[installations.live]\nchannel = \"beta\"\n[installations.live.target.nix_cache]\nchanel = 1\n",
        "[integrations.adaptr]\nchanel = 1\ndraft = true\n\
         [integrations.adaptr.releases.rns]\naprovers = []\nfiles = []\n",
        "[signers.kind]\nssh = \"a\"\n",
        "[roots.trusted_rot]\ntrusted_root = \"a\"\n",
        "[build.outputs.tsk]\ntask = \"a\"\n",
        "[projections]\necosytem = \"npm\"\n",
        "[[component]]\nname = \"chanels\"\noutputs = [\"tsk\"]\nprojections = { tsk = \"npm\" }\n",
        "[adapters.setings]\napply = [[\"a\"]]\nenv = { SETINGS = \"a\" }\n\
         [adapters.setings.settings]\ntyp = {}\n[adapters.setings.runs]\nred = [[\"a\"]]\n\
         [adapters.setings.keys.PROVDER]\nprovider = \"a\"\n",
        "channels = 3\ncache = \"a\"\nsigners = []\ncomponent = 1\n[acceptance]\nrequire = \"a\"\n",
    ] {
        let (found, left) = walked(text);
        assert_eq!(found, [], "{text}");
        assert_eq!(left, toml::from_str(text).unwrap(), "{text}");
    }
}

/// A table that the reader of channels or of installations refuses in its
/// own words is left to it.
#[test]
fn unknown_key_leaves_a_table_that_its_reader_refuses() {
    let web = "[[component]]\nname = \"web\"\n";
    for text in [
        "[channels.web.stable]\naprovers = []\n".to_string(),
        format!("{web}[channels.lib.stable]\naprovers = []\n"),
        format!("{web}[channels.edge]\ncomponent = \"web\"\naprovers = []\n"),
        format!("{web}[installations.lib.live]\nchanel = \"beta\"\n"),
    ] {
        assert_eq!(walked(&text).0, [], "{text}");
    }
    assert_eq!(
        said("[channels.stable]\naprovers = []\n[channels.stable.edge]\n"),
        [
            "[channels.stable] names aprovers, which timber does not know: write approvers in its place",
            "[channels.stable] names edge, which timber does not know: [channels.stable] holds \
             require, policy, promotes_from, prereleases, approvers, followers_see, check_schedule, \
             timezone and branches",
        ]
    );
}

/// The words say what to write, as the spec writes them.
#[test]
fn unknown_key_is_refused_in_words_that_say_what_to_write() {
    let channel = "require, policy, promotes_from, prereleases, approvers, followers_see, \
                   check_schedule, timezone and branches";
    for (text, words) in [
        (
            "[channels.stable]\naprovers = [\"@release\"]\n",
            "[channels.stable] names aprovers, which timber does not know: write approvers in its place".to_string(),
        ),
        (
            "[cache]\ncolour = 1\n",
            "[cache] names colour, which timber does not know: [cache] holds expire_after".into(),
        ),
        (
            "[chanels.stable]\n",
            "the file names [chanels], which timber does not know: write [channels] in its place".into(),
        ),
        (
            "[[componnt]]\nname = \"web\"\n",
            "the file names [[componnt]], which timber does not know: write [[component]] in its place".into(),
        ),
        (
            "outptus = []\n",
            "the file names outptus, which timber does not know: write outputs in its place".into(),
        ),
        (
            "[channels.stable]\nheldd = true\n",
            format!("[channels.stable] names heldd, which timber does not know: [channels.stable] holds {channel}"),
        ),
        (
            "[channels.stable]\napprovals = 2\n",
            "[channels.stable] names approvals, a setting that this timber does not know yet: \
             remove it until the timber that runs reads it".into(),
        ),
        (
            "[adapters.linear.tells.deployment]\nrun = [\"linear\"]\n",
            "[adapters.linear.tells.deployment] names run, which timber does not know: \
             [adapters.linear.tells.deployment] holds program, credentials and credential".into(),
        ),
        (
            "[secrets]\ntoken = \"SECRET\"\n",
            "[secrets] names token, which timber does not know: [secrets] holds store and sign_in"
                .into(),
        ),
        (
            "[installations.live]\nchannel = \"beta\"\nbucket = \"a\"\n",
            "[installations.live] names bucket, which timber does not know: [installations.live] \
             holds channel, policy, after, target, runs, setup, address, agents, approvers, \
             require and soak_time, and a target's own settings sit in the target's table".into(),
        ),
    ] {
        assert_eq!(said(text), [words], "{text}");
    }
}

/// `approvals` is not read yet in an installation's table, in a release's
/// or in the rules of either for agents.
#[test]
fn unknown_key_approvals_names_no_key_to_write() {
    let (found, _) = walked(
        "[installations.live]\nchannel = \"beta\"\napprovals = 2\nagents = { approvals = 2 }\n\
         [integrations.github.releases.cli]\napprovals = 2\nagents = { approvals = 2 }\n",
    );
    assert_eq!(found.len(), 4, "{found:?}");
    assert!(found.iter().all(|f| f.not_yet && f.instead.is_none()));
}

/// A key read only to refuse it is left for its own words, and is never
/// named as one to write.
#[test]
fn unknown_key_is_no_key_read_only_to_refuse_it() {
    let (found, _) = walked(
        "[acceptance]\nrequire = []\npromotes_from = \"beta\"\n\
         [channels.stable]\nheld = true\non = true\n\
         [installations.live]\nchannel = \"beta\"\nagents = { require = [] }\n",
    );
    assert_eq!(found, []);
    let (found, _) = walked("[acceptance]\nbound_o = \"beta\"\n");
    assert_eq!(found[0].instead, None);
}

/// Of two known keys as close, the first in the table's list.
#[test]
fn unknown_key_as_close_to_two_names_the_first() {
    let keys = Keys::of(&["bat", "cat"]);
    assert_eq!(keys.closest("rat"), Some("bat"));
    let keys = Keys::of(&["cat", "bat"]);
    assert_eq!(keys.closest("rat"), Some("cat"));
}

/// Each table once, whatever its place in the file, and a key of two
/// entries of one `require` once.
#[test]
fn unknown_key_is_found_once_for_a_table_in_the_tables_order() {
    let (found, _) = walked(
        "[version]\nprefx = \"v\"\n[cache]\nexpire_aftr = \"1d\"\n\
         [acceptance]\nrequire = [{ knd = \"a\" }, { knd = \"b\" }]\n[chanels]\n",
    );
    let named: Vec<_> = found
        .iter()
        .map(|f| (f.table.as_deref(), f.key.as_str(), f.instead))
        .collect();
    assert_eq!(
        named,
        [
            (None, "chanels", Some("channels")),
            (Some("[acceptance] require"), "knd", Some("kind")),
            (Some("[cache]"), "expire_aftr", Some("expire_after")),
            (Some("[version]"), "prefx", Some("prefix")),
        ]
    );
}

/// A signer that no known key verifies keeps the one unknown key that
/// holds text; beside a known verifier, or another such key, it goes.
#[test]
fn unknown_key_in_a_verifiers_place_is_found_and_kept() {
    let kept = |text: &str| {
        let (found, left) = walked(text);
        let main = left["signers"]["main"].as_table().unwrap();
        let mut keys: Vec<String> = main.keys().cloned().collect();
        keys.sort();
        (found.len(), keys)
    };
    let of = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    assert_eq!(
        kept("[signers.main]\nwrokflow = \"a\"\nkinds = []\n"),
        (1, of(&["kinds", "wrokflow"]))
    );
    assert_eq!(
        kept("[signers.main]\nwrokflow = \"a\"\nknds = []\n"),
        (2, of(&["wrokflow"]))
    );
    assert_eq!(
        kept("[signers.main]\nssh = \"a\"\nwrokflow = \"a\"\n"),
        (1, of(&["ssh"]))
    );
    assert_eq!(
        kept("[signers.main]\nsh = \"a\"\nwrokflow = \"a\"\n"),
        (2, of(&[]))
    );
}

/// A file of tables that hold known keys alone, each key with a value that
/// no walk goes into.
fn known() -> impl Strategy<Value = Table> {
    let of = |keys: &'static Keys| {
        prop::sample::subsequence(keys.read, 0..=keys.read.len()).prop_map(|keys| {
            keys.into_iter()
                .map(|key| (key.to_string(), Value::Integer(1)))
                .collect::<Table>()
        })
    };
    let sections = (
        of(&CHANNEL),
        of(&INSTALLATION),
        of(&SIGNER),
        of(&VERSION),
        of(&CACHE),
        of(&DEFINITION),
        prop::collection::vec(of(&ENTRY), 0..3),
    );
    sections.prop_map(
        |(channel, mut installation, signer, version, cache, definition, entries)| {
            installation.insert(
                "require".into(),
                Value::Array(entries.into_iter().map(Value::Table).collect()),
            );
            let named = |name: &str, table: Table| {
                Value::Table(Table::from_iter([(name.to_string(), Value::Table(table))]))
            };
            Table::from_iter([
                ("channels".to_string(), named("edge", channel)),
                ("installations".to_string(), named("live", installation)),
                ("signers".to_string(), named("main", signer)),
                ("version".to_string(), Value::Table(version)),
                ("cache".to_string(), Value::Table(cache)),
                ("adapters".to_string(), named("fly", definition)),
            ])
        },
    )
}

/// The way to each table that [`known`] draws.
const DRAWN: [&[&str]; 7] = [
    &[],
    &["channels", "edge"],
    &["installations", "live"],
    &["signers", "main"],
    &["version"],
    &["cache"],
    &["adapters", "fly"],
];

proptest! {
    /// A file of known keys alone has none unknown and is left as it was;
    /// and with a key that no table knows added in one of its tables, that
    /// key alone is found, and the file is left as it was without it.
    #[test]
    fn unknown_key_property_added_is_all_that_the_walk_takes_out(
        file in known(),
        at in prop::sample::select(&DRAWN[..]),
        key in "zz[a-z]{1,8}",
    ) {
        let mut left = file.clone();
        prop_assert_eq!(walk(&mut left), vec![]);
        prop_assert_eq!(&left, &file);

        let mut added = file.clone();
        let mut table = &mut added;
        for name in at {
            table = table
                .get_mut(*name)
                .and_then(Value::as_table_mut)
                .expect("a table drawn");
        }
        table.insert(key.clone(), Value::Integer(1));
        let found = walk(&mut added);
        prop_assert_eq!(found.len(), 1);
        prop_assert_eq!(&found[0].key, &key);
        prop_assert_eq!(&added, &file);
    }
}

// Requirement: The refusal of a key's former name says the line to write

/// A key by the name it had is refused with the line to write in its
/// place, taken from the value that stands there; where that says nothing
/// to write, with what the new key takes; and beside the new key, with the
/// word to remove it.
#[test]
fn a_former_name_is_refused_with_the_line_to_write() {
    for (text, words) in [
        (
            "[channels.stable]\nbound_to = \"beta\"\n",
            "[channels.stable] names bound_to, which is promotes_from now: \
             write promotes_from = \"beta\" in its place",
        ),
        (
            "[[component]]\nname = \"web\"\n[channels.web.stable]\nbound_to = \"beta\"\n",
            "[channels.web.stable] names bound_to, which is promotes_from now: \
             write promotes_from = \"beta\" in its place",
        ),
        (
            "[channels.stable]\nbound_to = 3\n",
            "[channels.stable] names bound_to, which is promotes_from now: \
             write promotes_from in its place, the name of a channel",
        ),
        (
            "[channels.stable]\nbound_to = \"beta\"\npromotes_from = \"beta\"\n",
            "[channels.stable] names bound_to, which is promotes_from now: \
             remove it, since the table names promotes_from too",
        ),
        (
            "[cache]\nkeep_days = 14\n",
            "[cache] names keep_days, which is expire_after now: \
             write expire_after = \"14d\" in its place",
        ),
        (
            "[cache]\nkeep_days = -1\n",
            "[cache] names keep_days, which is expire_after now: \
             write expire_after in its place, a whole number and one unit such as \"30d\"",
        ),
        (
            "[adapters.fly]\ndrop = [\"FLY_*\"]\n",
            "[adapters.fly] names drop, which is pass_env now: write pass_env in its place, \
             a list of the variables of the host's that its runs need beside the few that each \
             run sees, such as [\"NIX_CONFIG\"]",
        ),
    ] {
        assert_eq!(said(text), [words], "{text}");
    }
}

/// The line that the refusal says to write is one that the walk leaves
/// alone, and an old name's value is never read under the new one: the
/// file is left without the key.
#[test]
fn a_former_name_is_left_out_and_never_translated() {
    let (found, left) = walked("[channels.stable]\nbound_to = \"beta\"\n");
    assert_eq!(found[0].instead, Some("promotes_from"));
    assert_eq!(left, toml::from_str("[channels.stable]\n").unwrap());
    for text in [
        "[channels.stable]\npromotes_from = \"beta\"\n",
        "[cache]\nexpire_after = \"14d\"\n",
    ] {
        assert_eq!(walked(text).0, [], "{text}");
    }
}

/// A former name in a table that never held it is a key like any other
/// that timber does not know.
#[test]
fn a_former_name_of_another_table_names_no_line() {
    assert_eq!(
        said("[acceptance]\nbound_to = \"beta\"\n"),
        ["[acceptance] names bound_to, which timber does not know: [acceptance] holds require"]
    );
}
