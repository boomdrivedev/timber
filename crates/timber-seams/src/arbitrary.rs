//! What the seams' property tests generate their inputs from: each type
//! that crosses a seam, made whole and kept small, so a rule over every
//! value is checked over values no person wrote
//! (a-rule-over-every-input-is-one-property-test,
//! a-pattern-lives-in-code-that-agents-call).

use proptest::prelude::*;
use serde_json::Value;

use crate::*;

/// A name as the authors write one: a letter, then a few letters, digits
/// or dashes, so never empty and holding no `/`, `:` or `@`.
pub(crate) fn word() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9-]{0,7}"
}

/// A source's own words, or any text a person or a tool wrote: newlines,
/// tabs, quotes and any character among them.
pub(crate) fn words() -> impl Strategy<Value = String> {
    "(?s:.{0,12})"
}

pub(crate) fn digest() -> impl Strategy<Value = Digest> {
    prop::collection::vec(any::<u8>(), 0..8).prop_map(|bytes| Digest::of(&bytes))
}

pub(crate) fn revision() -> impl Strategy<Value = Revision> {
    "[0-9a-f]{7}".prop_map(Revision::new)
}

pub(crate) fn branch() -> impl Strategy<Value = Branch> {
    word().prop_map(Branch::new)
}

pub(crate) fn component() -> impl Strategy<Value = ComponentName> {
    word().prop_map(ComponentName::new)
}

pub(crate) fn channel_name() -> impl Strategy<Value = ChannelName> {
    word().prop_map(ChannelName::new)
}

/// A channel of a declared component or of none.
pub(crate) fn channel() -> impl Strategy<Value = ChannelId> {
    (proptest::option::of(component()), channel_name())
        .prop_map(|(component, name)| ChannelId::new(component, name))
}

pub(crate) fn signer() -> impl Strategy<Value = SignerId> {
    word().prop_map(SignerId::new)
}

pub(crate) fn check() -> impl Strategy<Value = Check> {
    word().prop_map(Check::new)
}

pub(crate) fn build() -> impl Strategy<Value = BuildId> {
    "[0-9a-f]{4}".prop_map(BuildId::new)
}

pub(crate) fn output() -> impl Strategy<Value = OutputName> {
    word().prop_map(OutputName::new)
}

/// A semantic version, a prerelease among them.
pub(crate) fn version() -> impl Strategy<Value = Version> {
    "[0-9]{1,2}\\.[0-9]{1,2}\\.[0-9]{1,2}(-rc\\.[0-9])?".prop_map(Version::new)
}

pub(crate) fn installation() -> impl Strategy<Value = InstallationName> {
    word().prop_map(InstallationName::new)
}

/// An installation's address as the policy writes one: an https URL,
/// some with a port, a path or a query
/// (an-installations-address-is-declared-in-its-policy).
pub(crate) fn address() -> impl Strategy<Value = InstallationAddress> {
    "https://[a-z][a-z0-9-]{0,7}\\.example(:[0-9]{2,4})?(/[a-z0-9]{1,4})?(\\?[a-z]{1,4}=[a-z0-9]{1,4})?"
        .prop_map(InstallationAddress::new)
}

/// A moment in seconds since the Unix epoch, up to 2100.
pub(crate) fn moment() -> impl Strategy<Value = u64> {
    0..4_102_444_800u64
}

pub(crate) fn repository() -> impl Strategy<Value = RepositoryName> {
    (word(), word()).prop_map(|(owner, name)| RepositoryName { owner, name })
}

pub(crate) fn mark() -> impl Strategy<Value = Mark> {
    any::<[u8; 16]>().prop_map(Mark::of)
}

/// A version's cause, by up to three components.
pub(crate) fn version_cause() -> impl Strategy<Value = crate::cause::Cause> {
    (version(), prop::collection::vec(mark(), 1..4))
        .prop_map(|(version, path)| crate::cause::Cause::new(version, path).unwrap())
}

/// What an index says of its causes, no two of one maker and version.
pub(crate) fn caused() -> impl Strategy<Value = Caused> {
    (
        prop::option::of(mark()),
        prop::option::of(digest()),
        prop::collection::vec(version_cause(), 0..4),
        prop::collection::vec(mark(), 0..3),
    )
        .prop_map(|(mark, previous, causes, private)| Caused {
            mark,
            previous,
            causes,
            private,
        })
}

/// What an index says of a breaking change: yes, no or nothing.
pub(crate) fn breaking() -> impl Strategy<Value = Option<bool>> {
    prop::option::of(any::<bool>())
}

/// A version a bump took, each part as a trailer carries it.
pub(crate) fn takes() -> impl Strategy<Value = Takes> {
    (
        ("[a-z]{1,8}\\.com(:[0-9]{4})?", "[a-z]{1,8}(/[a-z]{1,8})?"),
        repository(),
        "[a-z]{1,8}:[a-z]{1,8}-v[0-9]\\.[0-9]\\.[0-9]",
        digest(),
        version(),
    )
        .prop_map(|((host, root), repository, name, index, after)| Takes {
            registry: format!("{host}/{root}"),
            repository,
            name: Name::new(name),
            index,
            after,
        })
}

pub(crate) fn meta() -> impl Strategy<Value = ArtifactMeta> {
    (word(), "[@a-z][a-z0-9@/-]{0,7}", version()).prop_map(|(ecosystem, name, version)| {
        ArtifactMeta::new(Ecosystem::new(ecosystem), EcosystemName::new(name), version)
            .expect("no part is empty")
    })
}

pub(crate) fn source() -> impl Strategy<Value = Source> {
    let seam = prop::sample::select(vec![
        Seam::Store,
        Seam::Build,
        Seam::Landing,
        Seam::Signer,
        Seam::Policy,
        Seam::Projection,
        Seam::Target,
        Seam::DriveStore,
        Seam::Domain,
        Seam::History,
        Seam::Host,
    ]);
    (seam, words()).prop_map(|(seam, profile)| Source::new(seam, profile))
}

pub(crate) fn read() -> impl Strategy<Value = Read> {
    prop_oneof![
        Just(Read::Source),
        (moment(), words()).prop_map(|(at, said)| Read::Kept { at, said }),
        (moment(), words()).prop_map(|(at, said)| Read::Merged { at, said }),
    ]
}

/// Each branch's newest landing, by name and once each, as the landing
/// answers it.
pub(crate) fn newest() -> impl Strategy<Value = Newest> {
    (
        prop::collection::btree_map(word(), revision(), 0..4),
        read(),
    )
        .prop_map(|(landings, read)| Newest {
            landings: landings
                .into_iter()
                .map(|(branch, revision)| NewestLanding {
                    branch: Branch::new(branch),
                    revision,
                })
                .collect(),
            read,
        })
}

/// Every kind that a claim is of.
pub(crate) fn kind() -> impl Strategy<Value = ClaimKind> {
    prop::sample::select(ClaimKind::CLAIMED.to_vec())
}

/// Every kind that a policy may name: one a claim is of, or one that is met
/// by a claim of another kind.
pub(crate) fn named_kind() -> impl Strategy<Value = ClaimKind> {
    let asked = [ClaimKind::Verdict, ClaimKind::Review, ClaimKind::Check];
    prop_oneof![kind(), prop::sample::select(asked.to_vec())]
}

/// A JSON value two levels deep at most, of every JSON type but a
/// fraction, which no record of timber's holds.
pub(crate) fn json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(Value::from),
        words().prop_map(Value::String),
    ];
    leaf.prop_recursive(2, 8, 3, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..3).prop_map(Value::Array),
            prop::collection::btree_map(word(), inner, 0..3)
                .prop_map(|fields| Value::Object(fields.into_iter().collect())),
        ]
    })
}

/// A signature: a key id written or left empty, and the material a
/// workflow identity's carries or none.
pub(crate) fn signature() -> impl Strategy<Value = Signature> {
    let keyid = prop_oneof![Just(String::new()), "SHA256:[a-zA-Z0-9]{4}"];
    let material = proptest::option::of(
        (word(), json()).prop_map(|(key, value)| serde_json::json!({ key: value })),
    );
    (
        signer(),
        keyid,
        prop::collection::vec(any::<u8>(), 0..6),
        material,
    )
        .prop_map(|(signer, keyid, sig, material)| Signature {
            signer,
            keyid,
            sig,
            material,
        })
}

/// An envelope of timber's payload type or another's, holding any bytes
/// and any number of signatures up to three.
pub(crate) fn envelope() -> impl Strategy<Value = Envelope> {
    let payload_type = prop_oneof![Just(IN_TOTO.to_string()), words()];
    (
        payload_type,
        prop::collection::vec(any::<u8>(), 0..12),
        prop::collection::vec(signature(), 0..3),
    )
        .prop_map(|(payload_type, payload, signatures)| {
            Envelope::of(Sealed {
                payload_type,
                payload,
                signatures,
            })
        })
}

/// The root a member is listed under and the domain it pins.
pub(crate) fn root() -> impl Strategy<Value = Root> {
    (word(), digest()).prop_map(|(name, domain)| Root { name, domain })
}

/// A member a signature was made by.
pub(crate) fn member() -> impl Strategy<Value = Member> {
    (digest(), key_line(), any::<bool>()).prop_map(|(principal, key, touch)| Member {
        principal,
        key,
        touch,
    })
}

/// What verify answers of a signature: a member's, a run's or neither's.
pub(crate) fn made() -> impl Strategy<Value = Made> {
    (
        signer(),
        any::<bool>(),
        proptest::option::of((proptest::option::of(branch()), revision())),
        proptest::option::of(member()),
    )
        .prop_map(|(signer, expired, ran, member)| Made {
            signer,
            expired,
            ran: ran.map(|(branch, revision)| Ran { branch, revision }),
            member,
        })
}

/// One machine of a domain and one of its keys.
pub(crate) fn listed_machine() -> impl Strategy<Value = ListedMachine> {
    (word(), digest(), key_line()).prop_map(|(name, id, key)| ListedMachine { name, id, key })
}

/// Every machine of a pinned domain, with or without one machine's key.
pub(crate) fn machines() -> impl Strategy<Value = Machines> {
    (word(), digest(), proptest::option::of(listed_machine())).prop_map(
        |(root, domain, machine)| Machines {
            root,
            domain,
            machine,
        },
    )
}

/// A listing of a key, a workflow identity, a member under a root, or
/// every machine of a pinned domain or one machine's key, with or without
/// the installations its reports count for.
pub(crate) fn named_signer() -> impl Strategy<Value = NamedSigner> {
    (
        signer(),
        words(),
        prop::collection::vec(named_kind(), 0..3),
        prop::collection::vec(check(), 0..2),
        proptest::option::of(root()),
        proptest::option::of(prop::collection::vec(words(), 0..3)),
        proptest::option::of(machines()),
    )
        .prop_map(
            |(id, verified_by, kinds, checks, root, installations, machines)| NamedSigner {
                id,
                verified_by,
                kinds,
                checks,
                root,
                installations,
                machines,
            },
        )
}

/// A soak time in its form: a whole number from 1, kept to six digits so
/// its seconds are held, and one of the five units.
pub(crate) fn soak_time() -> impl Strategy<Value = SoakTime> {
    "[1-9][0-9]{0,5}[smhdw]".prop_map(|text| SoakTime::parse(&text).expect("a soak time's form"))
}

pub(crate) fn suite() -> impl Strategy<Value = Suite> {
    word().prop_map(Suite::new)
}

/// A test's body: any result, with or without its suite and its
/// installation.
pub(crate) fn test_result() -> impl Strategy<Value = TestResult> {
    let result = prop_oneof![
        Just(TestOutcome::Passed),
        Just(TestOutcome::Warned),
        Just(TestOutcome::Failed),
    ];
    (
        result,
        proptest::option::of(suite()),
        proptest::option::of(installation()),
    )
        .prop_map(|(result, suite, installation)| TestResult {
            result,
            suite,
            installation,
        })
}

/// A required claim in a shape the policy profile answers: a suite on a
/// test alone, an installation on a test or a report alone, and a soak
/// time on a report naming an installation alone; or a required check.
pub(crate) fn required_claim() -> impl Strategy<Value = RequiredClaim> {
    prop_oneof![4 => claimed(), 1 => required_check()]
}

/// A required check: it names its check, is asked of the version, and
/// names no suite, installation or soak time.
pub(crate) fn required_check() -> impl Strategy<Value = RequiredClaim> {
    (check(), prop::collection::vec(named_signer(), 0..2)).prop_map(|(check, signers)| {
        RequiredClaim {
            kind: ClaimKind::Check,
            check: Some(check),
            installation: None,
            suite: None,
            soak_time: None,
            signers,
            asked_of: AskedOf::Version,
        }
    })
}

/// A required claim of a kind that a policy may name, a check left out, since
/// [`required_check`] makes its shape.
fn claimed() -> impl Strategy<Value = RequiredClaim> {
    let asked_of = prop_oneof![Just(AskedOf::Every), Just(AskedOf::Built)];
    let kind = prop_oneof![
        5 => kind(),
        1 => Just(ClaimKind::Verdict),
        1 => Just(ClaimKind::Review),
    ];
    (
        kind,
        proptest::option::of(check()),
        proptest::option::of(installation()),
        proptest::option::of(suite()),
        proptest::option::of(soak_time()),
        prop::collection::vec(named_signer(), 0..2),
        asked_of,
    )
        .prop_map(
            |(kind, check, installation, suite, soak_time, signers, asked_of)| {
                let tested = kind == ClaimKind::Test;
                let reported = kind == ClaimKind::Report;
                let installation = installation.filter(|_| tested || reported);
                RequiredClaim {
                    kind,
                    check,
                    suite: suite.filter(|_| tested),
                    soak_time: soak_time.filter(|_| reported && installation.is_some()),
                    installation,
                    signers,
                    asked_of,
                }
            },
        )
}

pub(crate) fn promotion_policy() -> impl Strategy<Value = PromotionPolicy> {
    prop_oneof![Just(PromotionPolicy::Auto), Just(PromotionPolicy::Manual)]
}

pub(crate) fn applied_by() -> impl Strategy<Value = AppliedBy> {
    prop_oneof![
        words().prop_map(AppliedBy::Ci),
        words().prop_map(AppliedBy::Kind),
        words().prop_map(AppliedBy::Schedule),
        words().prop_map(AppliedBy::Preview),
    ]
}

pub(crate) fn started_by() -> impl Strategy<Value = StartedBy> {
    prop_oneof![
        words().prop_map(StartedBy::Ci),
        words().prop_map(StartedBy::Kind),
        words().prop_map(StartedBy::Schedule),
    ]
}

pub(crate) fn release_binding() -> impl Strategy<Value = ReleaseBinding> {
    let build = (words(), words()).prop_map(|(project, region)| CodeBuild { project, region });
    (prop::option::of(started_by()), prop::option::of(build))
        .prop_map(|(publish, codebuild)| ReleaseBinding { publish, codebuild })
}

pub(crate) fn moved() -> impl Strategy<Value = Moved> {
    (version(), digest()).prop_map(|(version, index)| Moved { version, index })
}

pub(crate) fn cause() -> impl Strategy<Value = Cause> {
    prop_oneof![
        (revision(), digest()).prop_map(|(revision, index)| Cause::Publish { revision, index }),
        prop::collection::vec(digest(), 0..3).prop_map(Cause::Reports),
        prop::collection::vec(digest(), 0..3).prop_map(Cause::Requirements),
    ]
}

/// A channel that waits: any version and index, and a required claim with
/// a soak's time run where it ran, or each required check not met with the
/// first of them as the one wanted.
pub(crate) fn waits() -> impl Strategy<Value = Waits> {
    let claim = (claimed(), proptest::option::of(any::<u64>()))
        .prop_map(|(wanting, ran)| (wanting, ran, vec![]));
    let checks = prop::collection::vec((required_check(), unmet()), 1..3).prop_map(|wanted| {
        let checks = wanted
            .iter()
            .map(|(claim, unmet)| CheckWanting {
                check: claim.check.clone().expect("a required check names one"),
                signers: claim.signers.iter().map(|s| s.id.clone()).collect(),
                unmet: unmet.clone(),
            })
            .collect();
        (wanted[0].0.clone(), None, checks)
    });
    (version(), digest(), prop_oneof![claim, checks]).prop_map(
        |(version, index, (wanting, ran, checks))| Waits {
            version,
            index,
            wanting,
            ran,
            checks,
        },
    )
}

fn unmet() -> impl Strategy<Value = Unmet> {
    prop_oneof![
        signer().prop_map(|by| Unmet::Failed { by }),
        proptest::option::of(signer()).prop_map(|expired| Unmet::Missing { expired }),
    ]
}

fn check_wanting() -> impl Strategy<Value = CheckWanting> {
    (check(), signers(), unmet()).prop_map(|(check, signers, unmet)| CheckWanting {
        check,
        signers,
        unmet,
    })
}

pub(crate) fn ran() -> impl Strategy<Value = Ran> {
    (proptest::option::of(branch()), revision())
        .prop_map(|(branch, revision)| Ran { branch, revision })
}

fn unbuilt() -> impl Strategy<Value = Unbuilt> {
    prop_oneof![
        Just(Unbuilt::NoProvenance),
        signer().prop_map(|signer| Unbuilt::NoRun { signer }),
        (signer(), ran()).prop_map(|(signer, ran)| Unbuilt::OtherBranch { signer, ran }),
        (signer(), ran()).prop_map(|(signer, ran)| Unbuilt::OtherRevision { signer, ran }),
        Just(Unbuilt::NoPromotersProvenance),
        signer().prop_map(|signer| Unbuilt::LandingUnread { signer }),
        signer().prop_map(|signer| Unbuilt::NoResult { signer }),
        (signer(), check(), digests(), proptest::option::of(digest())).prop_map(
            |(signer, check, named, result)| Unbuilt::OtherResult {
                signer,
                check,
                named,
                result,
            }
        ),
        (signer(), check(), digest()).prop_map(|(signer, check, file)| Unbuilt::OtherFile {
            signer,
            check,
            file,
        }),
    ]
}

fn digests() -> impl Strategy<Value = Vec<Digest>> {
    prop::collection::vec(digest(), 0..3)
}

fn signers() -> impl Strategy<Value = Vec<SignerId>> {
    prop::collection::vec(signer(), 0..3)
}

/// A landing's answer to an ask for checks.
pub(crate) fn asks_answered() -> impl Strategy<Value = AsksAnswered> {
    use proptest::option::of;
    let state = || {
        prop_oneof![
            Just(AskState::Running),
            of(words()).prop_map(|why| AskState::Waiting { why }),
            Just(AskState::Passed),
            of(words()).prop_map(|why| AskState::Failed { why }),
        ]
    };
    let asked = (check(), state()).prop_map(|(check, state)| AskedCheck { check, state });
    (word(), prop::collection::vec(asked, 1..3)).prop_map(|(profile, checks)| AsksAnswered {
        by: Source::new(Seam::Landing, profile),
        checks,
    })
}

/// An ask for checks that was not taken.
pub(crate) fn not_asked() -> impl Strategy<Value = Why> {
    let because = prop_oneof![
        Just(NoAsk::NoAct),
        Just(NoAsk::Unsigned),
        Just(NoAsk::CiJob),
        Just(NoAsk::Refused),
    ];
    (revision(), prop::collection::vec(check(), 1..3), because).prop_map(
        |(revision, checks, because)| Why::NotAsked {
            revision,
            checks,
            because,
        },
    )
}

/// Every refusal the seams answer, each with its fields generated.
pub(crate) fn why() -> impl Strategy<Value = Why> {
    use proptest::option::of;
    let of_names = prop_oneof![
        of(digest()).prop_map(|at| Why::NameAt { at }),
        of(moment()).prop_map(|at| Why::PushedAgain { at }),
        (of(digest()), digest()).prop_map(|(head, promotion)| Why::NotHead { head, promotion }),
        prop::collection::vec(output(), 0..3).prop_map(|outputs| Why::Unmade { outputs }),
        signers().prop_map(|checked| Why::NoNamedSigner { checked }),
        (of(digest()), digests()).prop_map(|(predecessor, claims)| Why::Fork {
            predecessor,
            claims
        }),
        (branch(), revision()).prop_map(|(branch, revision)| Why::NotLanded { branch, revision }),
        (branch(), revision(), moment()).prop_map(|(branch, revision, fetched)| {
            Why::NotLandedAsFetched {
                branch,
                revision,
                fetched,
            }
        }),
        (component(), component(), words()).prop_map(|(first, second, what)| {
            Why::DeclaredTwice {
                first,
                second,
                what,
            }
        }),
        (component(), words(), words()).prop_map(|(component, what, space)| Why::Reserved {
            component,
            what,
            space,
        }),
        (words(), revision(), revision()).prop_map(|(name, revision, other)| Why::NameHeld {
            name,
            revision,
            other,
        }),
        (words(), revision()).prop_map(|(name, revision)| Why::Unpublished { name, revision }),
    ]
    .boxed();
    let of_outputs = prop_oneof![
        (output(), build(), any::<bool>()).prop_map(|(output, build, pass)| Why::NotPassed {
            output,
            build,
            outcome: if pass { Outcome::Pass } else { Outcome::Fail },
        }),
        (
            output(),
            of(word().prop_map(BuildTask::new)),
            prop::collection::vec(check(), 0..3)
        )
            .prop_map(|(output, task, checks)| Why::Unchecked {
                output,
                task,
                checks
            }),
        (component(), output())
            .prop_map(|(component, output)| Why::NoProjection { component, output }),
        (digest(), digest())
            .prop_map(|(expected, answered)| Why::OtherBytes { expected, answered }),
        (meta(), of(digest()), digest()).prop_map(|(artifact, first, now)| Why::Differed {
            artifact,
            first,
            now,
        }),
        words().prop_map(|path| Why::KeptOther { path }),
        prop::collection::vec(component(), 0..3)
            .prop_map(|declared| Why::WhichComponent { declared }),
        not_asked(),
        (output(), build()).prop_map(|(output, build)| Why::NotInStore { output, build }),
        (check(), digest(), of(digest()), words()).prop_map(|(check, result, file, again)| {
            Why::ResultNotStored {
                check,
                result,
                file,
                again,
            }
        }),
        (revision(), revision()).prop_map(|(landing, earlier)| Why::NoResults { landing, earlier }),
        revision().prop_map(|landing| Why::OlderSluice { landing }),
        (revision(), of(revision()))
            .prop_map(|(landing, later)| Why::LaterEntry { landing, later }),
        (repository(), repository()).prop_map(|(from, to)| Why::RootMoved { from, to }),
        proptest::option::of(domain_head()).prop_map(|head| Why::NotLedgersHead { head }),
        (signer(), digest(), word(), word()).prop_map(|(signer, act, store, drive)| {
            Why::ActWaits {
                signer,
                act,
                store,
                drive,
            }
        }),
        (signer(), word(), 1..1_000u64).prop_map(|(signer, key, entry)| Why::KeyRevoked {
            signer,
            key,
            entry,
        }),
        (signer(), word()).prop_map(|(signer, key)| Why::KeyNeverHeld { signer, key }),
        Just(Why::Said),
    ]
    .boxed();
    let of_moves = prop_oneof![
        (named_kind(), of(check()), of(installation()), signers()).prop_map(
            |(kind, check, installation, signers)| Why::Wanting {
                kind,
                check,
                installation,
                signers,
                suite: None,
                soak_time: None,
                ran: None,
            }
        ),
        (of(suite()), of(installation()), signers()).prop_map(|(suite, installation, signers)| {
            Why::Wanting {
                kind: ClaimKind::Test,
                check: None,
                installation,
                signers,
                suite,
                soak_time: None,
                ran: None,
            }
        }),
        (installation(), soak_time(), signers(), of(any::<u64>())).prop_map(
            |(installation, soak_time, signers, ran)| Why::Wanting {
                kind: ClaimKind::Report,
                check: None,
                installation: Some(installation),
                signers,
                suite: None,
                soak_time: Some(soak_time),
                ran,
            }
        ),
        (
            channel(),
            version(),
            revision(),
            prop::collection::vec(check_wanting(), 1..3)
        )
            .prop_map(|(channel, version, revision, checks)| Why::ChecksWanting {
                channel,
                version,
                revision,
                checks,
            }),
        (channel(), of(moved())).prop_map(|(channel, at)| Why::ChannelAt { channel, at }),
        (channel(), channel()).prop_map(|(channel, promotes_from)| Why::NeverHeld {
            channel,
            promotes_from
        }),
        (channel(), version(), revision(), word()).prop_map(
            |(channel, version, revision, reason)| Why::Withdrawn {
                channel,
                version,
                revision,
                reason,
            }
        ),
        (channel(), signer(), signers(), of(revision())).prop_map(
            |(channel, asker, approvers, waits)| Why::NotApprover {
                channel,
                asker,
                approvers,
                waits,
            }
        ),
        (channel(), signer(), signers()).prop_map(|(channel, signer, promoters)| {
            Why::NotPromoter {
                channel,
                signer,
                promoters,
            }
        }),
        (channel(), prop::collection::vec(installation(), 0..3))
            .prop_map(|(channel, after)| Why::MovesOnReports { channel, after }),
        (channel(), of(digest()), of(digest())).prop_map(|(channel, should, names)| {
            Why::MovesFrom {
                channel,
                should,
                names,
            }
        }),
        (
            channel(),
            of(cause()),
            promotion_policy(),
            prop::collection::vec(installation(), 0..3)
        )
            .prop_map(|(channel, cause, policy, after)| Why::CauseUnfit {
                channel,
                cause,
                policy,
                after,
            }),
        (channel(), digest(), digest()).prop_map(|(channel, head, desired)| Why::Desired {
            channel,
            head,
            desired,
        }),
    ]
    .boxed();
    let of_signers = prop_oneof![
        (meta(), digest(), required_claim(), signers()).prop_map(
            |(version, index, wanting, checked)| Why::VersionWanting {
                version,
                index,
                wanting,
                checked,
            }
        ),
        (signer(), branch()).prop_map(|(signer, branch)| Why::LandingUnread { signer, branch }),
        (signer(), branch(), of(ran())).prop_map(|(signer, branch, ran)| Why::MoveRun {
            signer,
            branch,
            ran,
        }),
        (digest(), branch(), revision(), unbuilt()).prop_map(
            |(artifact, branch, revision, why)| Why::BuildRecord {
                artifact,
                branch,
                revision,
                why,
            }
        ),
        (signer(), ran()).prop_map(|(signer, ran)| Why::PersonInRun { signer, ran }),
        (channel(), signer()).prop_map(|(channel, signer)| Why::NotAMember { channel, signer }),
        prop_oneof![Just(Asker::Ci), Just(Asker::Person)]
            .prop_map(|asker| Why::NotAPersonsMove { asker }),
        cause().prop_map(|cause| Why::PersonsMoveFilled { cause }),
        channel().prop_map(|channel| Why::NoMember { channel }),
        (channel(), prop::collection::vec(team(), 1..3))
            .prop_map(|(channel, teams)| Why::NoTeamMember { channel, teams }),
        kind().prop_map(|kind| Why::NotAPolicyChange { kind }),
        (revision(), policy_digests(), policy_digests()).prop_map(|(revision, names, is)| {
            Why::SignedOther {
                revision,
                names,
                is,
            }
        }),
        (
            signer(),
            prop::collection::vec(
                (channel(), proptest::option::of(installation()), signers()).prop_map(
                    |(channel, installation, may_sign)| Waiting {
                        channel,
                        installation,
                        may_sign,
                    }
                ),
                0..3
            )
        )
            .prop_map(|(signer, waiting)| Why::CountsForNoChannel { signer, waiting }),
    ]
    .boxed();
    let of_stores = prop_oneof![
        words().prop_map(|drive| Why::NoRegistry { drive }),
        (words(), digest()).prop_map(|(store, index)| Why::Unserved { store, index }),
    ]
    .boxed();
    let of_records = prop_oneof![
        words().prop_map(|what| Why::NoSignedHead { what }),
        (digest(), branch(), of(ran())).prop_map(|(record, branch, ran)| Why::RecordRun {
            record,
            branch,
            ran,
        }),
        (digest(), words()).prop_map(|(record, workflow)| Why::RecordSigner { record, workflow }),
        (digest(), words()).prop_map(|(record, root)| Why::RecordRoots { record, root }),
        (digest(), digest()).prop_map(|(of, missing)| Why::NoPredecessor { of, missing }),
        (digest(), channel(), channel()).prop_map(|(claim, names, asked)| Why::OtherChannel {
            claim,
            names,
            asked,
        }),
        (revision(), revision())
            .prop_map(|(named, revision)| Why::MoveRevision { named, revision }),
        (revision(), revision()).prop_map(|(named, landing)| Why::MovePolicy { named, landing }),
        (revision(), branch(), proptest::option::of("[a-z]{1,8}")).prop_map(
            |(named, branch, remote)| Why::CloneBehind {
                named,
                branch,
                remote,
            }
        ),
    ]
    .boxed();
    prop_oneof![
        10 => of_names,
        10 => of_outputs,
        10 => of_moves,
        8 => of_signers,
        2 => of_stores,
        7 => of_records
    ]
}

/// A root file a policy names, by any name and path.
pub(crate) fn root_file() -> impl Strategy<Value = RootFile> {
    ("[a-z]{1,8}", "[a-z./]{1,24}", digest()).prop_map(|(name, path, digest)| RootFile {
        name,
        path,
        digest,
    })
}

/// The digests a signature over a policy is about.
pub(crate) fn policy_digests() -> impl Strategy<Value = PolicyDigests> {
    (digest(), prop::collection::vec(root_file(), 0..3))
        .prop_map(|(policy, roots)| PolicyDigests { policy, roots })
}

/// What a signature over a policy is about, with any members.
pub(crate) fn signed_over() -> impl Strategy<Value = SignedOver> {
    (
        policy_digests(),
        prop::collection::vec(named_signer(), 0..3),
    )
        .prop_map(|(digests, members)| SignedOver {
            policy: digests.policy,
            roots: digests.roots,
            members,
        })
}

/// Each of the three answers that are not one, from any source, with
/// the source's words or none.
pub(crate) fn not() -> impl Strategy<Value = SeamError> {
    use proptest::option::of;
    prop_oneof![
        (source(), words()).prop_map(|(source, what)| SeamError::absent(&source, what)),
        (source(), why(), of(words()), of(words())).prop_map(|(source, why, said, unrecorded)| {
            SeamError::Refused(Refusal {
                source,
                why,
                said,
                unrecorded,
            })
        }),
        (source(), words(), of(words()))
            .prop_map(|(source, what, said)| SeamError::unreadable(&source, what, said)),
    ]
}

pub(crate) fn executor() -> impl Strategy<Value = Executor> {
    (signer(), any::<bool>()).prop_map(|(name, confined)| Executor { name, confined })
}

/// A promotion of every kind of move: a person's, or the policy's on a
/// publish or on reports.
pub(crate) fn promotion() -> impl Strategy<Value = Promotion> {
    use proptest::option::of;
    let asker = prop_oneof![Just(Asker::Ci), Just(Asker::Person)];
    let satisfied =
        (revision(), digests()).prop_map(|(revision, claims)| Satisfied { revision, claims });
    (
        channel_name(),
        component(),
        moved(),
        of(moved()),
        of(digest()),
        asker,
        (of(cause()), of(executor())),
        satisfied,
        moment(),
    )
        .prop_map(
            |(channel, component, to, from, predecessor, asker, (cause, executor), policy, at)| {
                Promotion {
                    channel,
                    component,
                    to,
                    from,
                    predecessor,
                    asker,
                    cause,
                    executor,
                    policy,
                    at,
                }
            },
        )
}

fn publish() -> impl Strategy<Value = Publish> {
    use proptest::option::of;
    let notes = of((
        of(words()),
        prop::collection::vec(revision(), 0..3),
        words(),
        any::<bool>(),
        digest(),
    )
        .prop_map(|(last, commits, text, cut, digest)| VersionNotes {
            from: NotesFrom { last, commits },
            text,
            cut,
            digest,
        }));
    let output = (meta(), digest()).prop_map(|(meta, digest)| VersionOutput {
        name: meta.name().clone(),
        digest,
        projection: meta.ecosystem().clone(),
    });
    (
        component(),
        version(),
        words(),
        revision(),
        branch(),
        digest(),
        source(),
        prop::collection::vec(output, 0..3),
        notes,
        of(envelope()),
    )
        .prop_map(
            |(component, version, tag, revision, branch, index, store, outputs, notes, link)| {
                Publish {
                    component,
                    version,
                    tag,
                    revision,
                    branch,
                    index,
                    store,
                    outputs,
                    notes,
                    link,
                }
            },
        )
}

fn refusal() -> impl Strategy<Value = ActRefused> {
    use proptest::option::of;
    let act = prop::sample::select(vec![Act::Publish, Act::Promote, Act::Apply, Act::Policy]);
    (
        act,
        of(branch()),
        of(revision()),
        of(component()),
        of(version()),
        of(channel_name()),
        of(installation()),
        of(digest()),
        source(),
        words(),
        moment(),
    )
        .prop_map(
            |(
                act,
                branch,
                revision,
                component,
                version,
                channel,
                installation,
                index,
                source,
                words,
                at,
            )| {
                ActRefused {
                    act,
                    branch,
                    revision,
                    component,
                    version,
                    channel,
                    installation,
                    index,
                    source,
                    words,
                    at,
                }
            },
        )
}

/// A team of the account as a file names it: `@` and a name.
pub(crate) fn team() -> impl Strategy<Value = Team> {
    "@[a-z][a-z0-9-]{0,8}".prop_map(Team::new)
}

/// A claim a declared policy's channel requires, as the drive store records
/// it.
fn policy_claim() -> impl Strategy<Value = PolicyClaim> {
    (
        named_kind(),
        proptest::option::of(check()),
        proptest::option::of(installation()),
        proptest::option::of(suite()),
        proptest::option::of(soak_time()),
        prop::collection::vec(signer(), 0..2),
    )
        .prop_map(
            |(kind, check, installation, suite, soak_time, signers)| PolicyClaim {
                kind,
                check,
                installation,
                suite,
                soak_time,
                signers,
            },
        )
}

/// An installation's rules for agents' acts, an access named only where an
/// act waits.
fn agent_rules() -> impl Strategy<Value = AgentRules> {
    (
        promotion_policy(),
        prop::collection::vec(team(), 0..2),
        proptest::option::of(1..=60u32),
    )
        .prop_map(|(policy, approvers, minutes)| AgentRules {
            policy,
            approvers,
            access: minutes
                .filter(|_| policy == PromotionPolicy::Manual)
                .map(|minutes| AccessTime::new(format!("{minutes}m"))),
        })
}

fn declared_policy() -> impl Strategy<Value = DeclaredPolicy> {
    use proptest::option::of;
    let installation = (
        component(),
        installation(),
        channel_name(),
        of(applied_by()),
        of(words()),
        of(address()),
        agent_rules(),
    )
        .prop_map(
            |(component, installation, channel, applied_by, machine, address, agents)| {
                PolicyInstallation {
                    component,
                    installation,
                    channel,
                    machine: machine.filter(|_| matches!(applied_by, Some(AppliedBy::Ci(_)))),
                    applied_by,
                    address,
                    agents,
                }
            },
        );
    let channel = (
        component(),
        channel_name(),
        of(channel_name()),
        prop::collection::vec(self::installation(), 0..2),
        prop::collection::vec(self::installation(), 0..2),
        of(promotion_policy()),
        prop::collection::vec(policy_claim(), 0..3),
        prop::collection::vec(team(), 0..2),
    )
        .prop_map(
            |(
                component,
                channel,
                promotes_from,
                after,
                followers_see,
                policy,
                require,
                approvers,
            )| {
                PolicyChannel {
                    component,
                    channel,
                    promotes_from,
                    after,
                    followers_see,
                    policy,
                    require,
                    approvers,
                }
            },
        );
    (
        branch(),
        revision(),
        prop::collection::vec(installation, 0..3),
        prop::collection::vec(channel, 0..3),
        of(started_by()),
        prop::collection::vec(waiting_change(), 0..3),
    )
        .prop_map(
            |(branch, revision, installations, channels, publish, waits)| DeclaredPolicy {
                branch,
                revision,
                installations,
                channels,
                publish,
                waits,
            },
        )
}

/// A change of a policy that waits, of a channel or an installation, with a
/// line of each kind among its lines.
fn waiting_change() -> impl Strategy<Value = WaitingChange> {
    let value = || json().prop_filter("a policy file holds no null", |value| !value.is_null());
    let line = (
        prop::collection::vec(words(), 1..4),
        prop_oneof![
            (value(), value()).prop_map(|(from, to)| LineValues::Changed { from, to }),
            value().prop_map(|from| LineValues::Gone { from }),
            value().prop_map(|to| LineValues::New { to }),
        ],
    )
        .prop_map(|(key, values)| WaitingLine { key, values });
    (
        component(),
        prop_oneof![
            channel_name().prop_map(ChangeOf::Channel),
            installation().prop_map(ChangeOf::Installation),
        ],
        revision(),
        prop::collection::vec(line, 1..3),
        prop::collection::vec(team(), 0..2),
    )
        .prop_map(
            |(component, of, counted, changes, may_sign)| WaitingChange {
                component,
                of,
                counted,
                changes,
                may_sign,
            },
        )
}

/// A member's signed policy as the drive store holds it.
pub(crate) fn signed_policy() -> impl Strategy<Value = SignedPolicy> {
    (
        branch(),
        revision(),
        digest(),
        envelope(),
        prop::collection::vec(channel(), 1..3),
        prop::collection::vec((channel(), installation()), 0..3),
    )
        .prop_map(
            |(branch, revision, policy, envelope, channels, installations)| SignedPolicy {
                branch,
                revision,
                policy,
                envelope,
                channels,
                installations: installations
                    .iter()
                    .map(|(channel, name)| InstallationId::of(channel, name))
                    .collect(),
            },
        )
}

/// The signed policies the drive store answers, and how they were read.
pub(crate) fn held_signed_policies() -> impl Strategy<Value = HeldSignedPolicies> {
    (prop::collection::vec(signed_policy(), 0..3), read())
        .prop_map(|(signed, read)| HeldSignedPolicies { signed, read })
}

/// Each record the drive store is handed: a publish, a report, a refusal, a
/// policy or a signed policy.
pub(crate) fn record() -> impl Strategy<Value = Record> {
    let report = (
        installation(),
        component(),
        channel_name(),
        digest(),
        envelope(),
    )
        .prop_map(
            |(installation, component, channel, index, envelope)| InstallationReport {
                installation,
                component,
                channel,
                index,
                envelope,
            },
        );
    prop_oneof![
        publish().prop_map(Record::Publish),
        report.prop_map(Record::Report),
        refusal().prop_map(Record::Refusal),
        declared_policy().prop_map(Record::Policy),
        signed_policy().prop_map(Record::SignedPolicy),
    ]
}

pub(crate) fn chain() -> impl Strategy<Value = Chain> {
    (prop::collection::vec(envelope(), 0..3), read())
        .prop_map(|(claims, read)| Chain { claims, read })
}

pub(crate) fn held_reports() -> impl Strategy<Value = HeldReports> {
    let report =
        (digest(), envelope()).prop_map(|(index, envelope)| HeldReport { index, envelope });
    (prop::collection::vec(report, 0..3), read())
        .prop_map(|(reports, read)| HeldReports { reports, read })
}

pub(crate) fn sync() -> impl Strategy<Value = StoreSync> {
    use proptest::option::of;
    let failure = (words(), moment()).prop_map(|(words, at)| SyncFailure { words, at });
    let push = (words(), words(), moment()).prop_map(|(event, reason, since)| PushRefusal {
        event,
        reason,
        since,
    });
    let cloud = (
        any::<bool>(),
        any::<u64>(),
        of(failure),
        of(words()),
        of(push),
    )
        .prop_map(
            |(connected, waiting, last_error, token_refusal, push_refusal)| CloudSync {
                connected,
                waiting,
                last_error,
                token_refusal,
                push_refusal,
            },
        );
    prop_oneof![Just(StoreSync::NoBackend), cloud.prop_map(StoreSync::Cloud)]
}

fn required_claims() -> impl Strategy<Value = Vec<RequiredClaim>> {
    prop::collection::vec(required_claim(), 0..2)
}

fn named_signers() -> impl Strategy<Value = Vec<NamedSigner>> {
    prop::collection::vec(named_signer(), 0..2)
}

/// What each audience requires: acceptance, a channel with its binding,
/// promoters and approvers, or a layout given or written.
pub(crate) fn required() -> impl Strategy<Value = Required> {
    let approvers = prop_oneof![
        prop::collection::vec(team(), 1..3).prop_map(Approvers::Named),
        named_signers().prop_map(Approvers::NoneNamed),
    ];
    prop_oneof![
        required_claims().prop_map(|claims| Required::Acceptance { claims }),
        (
            required_claims(),
            proptest::option::of(channel_name()),
            named_signers(),
            approvers
        )
            .prop_map(|(claims, promotes_from, promoted_by, approvers)| {
                Required::Channel {
                    claims,
                    promotes_from,
                    promoted_by,
                    approvers,
                }
            }),
        (required_claims(), any::<bool>(), named_signers()).prop_map(|(claims, given, signers)| {
            Required::Layout {
                claims,
                given,
                signers,
            }
        }),
        (required_claims(), any::<bool>(), named_signers()).prop_map(|(claims, given, signers)| {
            Required::Upstream {
                claims,
                given,
                signers,
            }
        }),
    ]
}

/// A declared channel in a shape the policy profile answers:
/// `prereleases` only on an auto channel bound to none, `after` only on
/// an auto channel bound to another, and a soak time only on a channel an
/// `after` makes.
pub(crate) fn declared_channel() -> impl Strategy<Value = DeclaredChannel> {
    let shape = prop_oneof![
        any::<bool>().prop_map(|prereleases| (
            PromotionPolicy::Auto,
            None,
            vec![],
            None,
            prereleases
        )),
        Just((PromotionPolicy::Manual, None, vec![], None, false)),
        (promotion_policy(), channel_name()).prop_map(|(policy, to)| (
            policy,
            Some(to),
            vec![],
            None,
            false
        )),
        (
            channel_name(),
            prop::collection::vec(installation(), 1..3),
            proptest::option::of(soak_time())
        )
            .prop_map(|(to, after, soak_time)| (
                PromotionPolicy::Auto,
                Some(to),
                after,
                soak_time,
                false
            )),
    ];
    // Zero to two installations its followers see, each once: of two,
    // a repeat is the one neighbour `dedup` drops.
    let followers_see = prop::collection::vec(installation(), 0..3).prop_map(|mut seen| {
        seen.dedup();
        seen
    });
    (channel(), shape, followers_see).prop_map(
        |(channel, (policy, promotes_from, after, soak_time, prereleases), followers_see)| {
            DeclaredChannel {
                channel,
                policy,
                promotes_from,
                after,
                soak_time,
                prereleases,
                followers_see,
            }
        },
    )
}

/// A channel pattern as the policy writes one: `<name>/*`, moved by the
/// merges into `<prefix>/*`.
fn channel_pattern() -> impl Strategy<Value = ChannelPattern> {
    (prop::option::of(component()), "[a-z]{1,8}", "[a-z]{1,8}").prop_map(
        |(component, name, prefix)| ChannelPattern {
            component,
            name: format!("{name}/*"),
            branches: BranchPattern::new(format!("{prefix}/*")),
        },
    )
}

/// A target's table: its settings any JSON value, and the repository's
/// definition of its adapter, a table, or none.
fn target_table() -> impl Strategy<Value = TargetTable> {
    let definition = prop::option::of((word(), json()));
    (word(), json(), definition).prop_map(|(profile, settings, definition)| TargetTable {
        profile: TargetProfile::new(profile),
        settings,
        definition: definition.map(|(key, value)| serde_json::json!({ key: value })),
    })
}

/// An installation as the policy answers one, its rules for agents' acts
/// waiting on its own approvers.
fn declared_installation() -> impl Strategy<Value = DeclaredInstallation> {
    let teams = prop::collection::vec(word().prop_map(|t| Team::new(format!("@{t}"))), 0..2);
    let agents = (promotion_policy(), prop::option::of(1u32..=60));
    (
        installation(),
        channel(),
        any::<bool>(),
        teams,
        prop::option::of(target_table()),
        prop::option::of(applied_by()),
        prop::collection::vec(word().prop_map(SetupName::new), 0..3),
        prop::option::of(address()),
        agents,
    )
        .prop_map(
            |(name, channel, waits, approvers, target, applied_by, setup, address, agents)| {
                DeclaredInstallation {
                    name,
                    channel,
                    waits,
                    approvers: approvers.clone(),
                    target,
                    applied_by,
                    setup,
                    address,
                    agents: AgentRules {
                        policy: agents.0,
                        approvers,
                        access: agents
                            .1
                            .map(|minutes| AccessTime::new(format!("{minutes}m"))),
                    },
                }
            },
        )
}

/// An issue's key, its number of any length.
pub(crate) fn issue_key() -> impl Strategy<Value = IssueKey> {
    "[A-Z][A-Z0-9_]{1,5}-[1-9][0-9]{0,24}".prop_map(|key| key.parse().expect("a key"))
}

/// A tool told of deploys: with a key's name or none, and told by its
/// repository's definition or by timber's own.
pub(crate) fn tool_told() -> impl Strategy<Value = ToolTold> {
    let of = (prop::option::of(component()), installation());
    let credential = "[A-Z]{1,8}".prop_map(|name| CredentialName::of(name).expect("a name"));
    let definition = prop::collection::vec(words(), 1..3)
        .prop_map(|program| serde_json::json!({ "program": program }));
    (
        word(),
        word(),
        prop::option::of(credential),
        prop::option::of(definition),
        prop::collection::btree_map(word(), words(), 0..3),
        prop::collection::vec("[A-Z]{1,8}", 0..3),
        prop::collection::vec(of, 0..3),
    )
        .prop_map(
            |(integration, adapter, credential, definition, settings, pass_env, of)| ToolTold {
                integration: IntegrationName::new(integration),
                adapter: TargetProfile::new(adapter),
                credential,
                definition,
                settings,
                pass_env,
                installations: of
                    .into_iter()
                    .map(|(component, name)| InstallationId { component, name })
                    .collect(),
            },
        )
}

/// What a checkout declares for timber's workflow, its action's commit
/// among it or none, and where its keys are or nothing.
pub(crate) fn workflow_policy() -> impl Strategy<Value = WorkflowPolicy> {
    (
        prop::option::of(started_by()),
        prop::collection::vec(channel_pattern(), 0..3),
        prop::collection::vec(declared_installation(), 0..3),
        prop::collection::vec(tool_told(), 0..3),
        prop::option::of("[0-9a-f]{40}".prop_map(ActionCommit::new)),
        prop::option::of(prop::option::of("[a-z]{1,8}").prop_map(|name| {
            Secrets::new("awssm://eu-west-1", name.into_iter().collect()).expect("a store")
        })),
    )
        .prop_map(
            |(publish, patterns, installations, tools, action, secrets)| WorkflowPolicy {
                publish,
                patterns,
                installations,
                tools,
                action,
                secrets,
            },
        )
}

pub(crate) fn policy_channels() -> impl Strategy<Value = PolicyChannels> {
    let held =
        (declared_channel(), words()).prop_map(|(channel, switch)| HeldChannel { channel, switch });
    (
        prop::collection::vec(declared_channel(), 0..3),
        prop::collection::vec(held, 0..2),
        prop::collection::vec(channel_pattern(), 0..2),
    )
        .prop_map(|(in_force, held, patterns)| PolicyChannels {
            in_force,
            held,
            patterns,
        })
}

pub(crate) fn pinned_domain() -> impl Strategy<Value = PinnedDomain> {
    (word(), digest()).prop_map(|(root, domain)| PinnedDomain { root, domain })
}

pub(crate) fn domain_head() -> impl Strategy<Value = domain::Head> {
    (1..1_000u64, digest()).prop_map(|(number, leaf)| domain::Head { number, leaf })
}

pub(crate) fn principal() -> impl Strategy<Value = domain::Principal> {
    prop_oneof![
        digest().prop_map(domain::Principal::Owner),
        word().prop_map(domain::Principal::Machine),
    ]
}

pub(crate) fn place() -> impl Strategy<Value = keys::Place> {
    (word(), word(), word(), 1..1_000u64).prop_map(|(store, drive, host, number)| keys::Place {
        store,
        drive,
        host,
        number,
    })
}

pub(crate) fn placed() -> impl Strategy<Value = crate::Placed> {
    prop_oneof![
        place().prop_map(crate::Placed::At),
        (word(), word()).prop_map(|(store, drive)| crate::Placed::NoneYet { store, drive }),
    ]
}

fn principal_kind() -> impl Strategy<Value = keys::PrincipalKind> {
    prop_oneof![
        Just(keys::PrincipalKind::Owner),
        Just(keys::PrincipalKind::Member),
        Just(keys::PrincipalKind::Machine),
        Just(keys::PrincipalKind::Host),
    ]
}

pub(crate) fn holder() -> impl Strategy<Value = keys::Holder> {
    prop_oneof![
        (
            digest(),
            principal_kind(),
            1..1_000u64,
            proptest::option::of(1..1_000u64)
        )
            .prop_map(
                |(principal, kind, registered, revoked)| keys::Holder::Held {
                    principal,
                    kind,
                    registered,
                    revoked,
                }
            ),
        Just(keys::Holder::Never),
    ]
}

pub(crate) fn standing() -> impl Strategy<Value = keys::Standing> {
    prop_oneof![
        (1..1_000u64).prop_map(|entry| keys::Standing::ForGood { entry }),
        Just(keys::Standing::Waits),
        (1..1_000u64).prop_map(|entry| keys::Standing::Revoked { entry }),
        Just(keys::Standing::NeverHeld),
    ]
}

/// A key line, a signature and a moment as the ledger holds them, of any
/// text.
fn key_line() -> impl Strategy<Value = domain::KeyLine> {
    words().prop_map(domain::KeyLine::new)
}

fn sshsig() -> impl Strategy<Value = domain::Sshsig> {
    words().prop_map(domain::Sshsig::new)
}

pub(crate) fn key_event() -> impl Strategy<Value = domain::KeyEvent> {
    prop_oneof![
        (key_line(), sshsig(), words()).prop_map(|(key, signature, at)| domain::KeyEvent::First {
            key,
            signature,
            at
        }),
        (
            principal(),
            key_line(),
            digest(),
            domain_head(),
            sshsig(),
            sshsig(),
            words()
        )
            .prop_map(
                |(principal, key, previous, head, signature, possession, at)| {
                    domain::KeyEvent::Later {
                        principal,
                        key,
                        previous,
                        head,
                        signature,
                        possession,
                        at,
                    }
                }
            ),
        (
            principal(),
            key_line(),
            digest(),
            domain_head(),
            sshsig(),
            words()
        )
            .prop_map(|(principal, key, previous, head, signature, at)| {
                domain::KeyEvent::Revoked {
                    principal,
                    key,
                    previous,
                    head,
                    signature,
                    at,
                }
            }),
        (
            (word(), key_line(), proptest::option::of(words())),
            proptest::option::of(digest()),
            domain_head(),
            digest(),
            sshsig(),
            words()
        )
            .prop_map(|((machine, key, kms), previous, head, by, signature, at)| {
                domain::KeyEvent::MachineRegistered {
                    machine,
                    key,
                    kms,
                    previous,
                    head,
                    by,
                    signature,
                    at,
                }
            }),
        (
            (word(), key_line()),
            digest(),
            domain_head(),
            digest(),
            sshsig(),
            words()
        )
            .prop_map(|((machine, key), previous, head, by, signature, at)| {
                domain::KeyEvent::MachineRevoked {
                    machine,
                    key,
                    previous,
                    head,
                    by,
                    signature,
                    at,
                }
            }),
        store_head().prop_map(domain::KeyEvent::Head),
        word().prop_map(|name| domain::KeyEvent::Unmapped { name }),
    ]
}

pub(crate) fn store_head() -> impl Strategy<Value = domain::StoreHead> {
    (
        (word(), word(), word()),
        1..1_000_000u64,
        words(),
        words(),
        words(),
    )
        .prop_map(
            |((store, drive, host), size, root, checkpoint, at)| domain::StoreHead {
                store,
                drive,
                host,
                size,
                root: domain::Root::new(root),
                checkpoint,
                at,
            },
        )
}

pub(crate) fn tree() -> impl Strategy<Value = domain::Tree> {
    (word(), word(), 1..1_000_000u64, words()).prop_map(|(store, drive, size, root)| domain::Tree {
        store,
        drive,
        size,
        root: domain::Root::new(root),
    })
}

pub(crate) fn domain_entry() -> impl Strategy<Value = domain::Entry> {
    (1..1_000u64, digest(), key_event()).prop_map(|(number, leaf, event)| domain::Entry {
        number,
        leaf,
        event,
    })
}

pub(crate) fn keeping() -> impl Strategy<Value = Keeping> {
    (any::<u64>(), any::<bool>()).prop_map(|(seconds, given)| Keeping { seconds, given })
}
