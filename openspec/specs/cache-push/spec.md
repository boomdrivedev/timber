# cache-push Specification

## Purpose
The step after a landing that writes to the store the cache entries of
every build the landing's verdicts passed, from the archives the
landing's build left on the host, so any host whose build identity
matches replays them (52, C.3); it offers nothing and keeps nothing.

## Requirements

### Requirement: The push writes the entries of a landing's passing builds

Given a revision its branch has landed, the push SHALL read the
landing's verdicts, ask the build what the checkout it runs in left
(139), and write the cache entry of each build identity that a passing
verdict names and that the checkout's run left with a pass, once, in
the order the verdicts name them (52, 78, C.3,
`a-host-pushes-only-the-cache-entries-of-its-own-tasks`). A build
identity named only by verdicts that did not pass SHALL NOT be written.

#### Scenario: A landing's archives pushed

- **WHEN** a revision is landed with verdicts that pass on two build identities and fail on a third, the checkout's run left all three, and the push is asked for it
- **THEN** the store's cache names of the two passing build identities name the bytes packed for them, and nothing is packed or written for the third

#### Scenario: One build identity named by two verdicts

- **WHEN** two passing verdicts name one build identity
- **THEN** its entry is written once and answered once

#### Scenario: A build the checkout's run did not leave

- **WHEN** a landing's verdicts pass on two build identities, the checkout's run left only the first, and the push is asked
- **THEN** the first is written, the second is answered absent naming the checkout, nothing is packed for the second, and the push is no refusal

#### Scenario: A checkout that ran nothing

- **WHEN** a landing's verdicts pass on two build identities, the build answers that the checkout left nothing, and the push is asked
- **THEN** both are answered absent naming the checkout, the store is asked to put nothing, and the push is no refusal

### Requirement: The push asks the landing first

The push SHALL ask the landing whether the branch landed the revision
before anything else is read, and SHALL refuse a revision it has not
landed, naming the branch and the revision, with nothing packed or
written (77).

#### Scenario: A revision not landed

- **WHEN** the push is asked for a revision its branch has not landed
- **THEN** it is refused naming the branch and the revision, and the store and every projection are asked nothing

### Requirement: A push after an older sluice's landing says which sluice it needs

Where a landing has no verdict because an older sluice made it, the push
SHALL be refused naming the landing and the sluice that timber needs, and
SHALL write nothing. It SHALL NOT answer with no entry, which reads as a push
that is done (`absent-refused-and-unreadable-are-three-answers`).

#### Scenario: An older sluice's landing with no result

- **WHEN** the landing commit has no `Sluice-Signed-Result` line, no verdict of it can be read, and the push is asked for it
- **THEN** it is refused saying that timber needs a sluice later than 0.150.1, and the store is asked to put nothing

#### Scenario: A landing that records no verdict

- **WHEN** the landing is a plain branch's, and the push is asked for it
- **THEN** the push answers no entry, and is no refusal

### Requirement: Each build identity is answered on its own

The push SHALL answer each build identity it is asked on its own:
written with the entry's digest, held already naming the digest the
store's name is at, absent where the checkout's run did not leave it or
this host holds no archive for it, or the refusal or unreadable answer
its write gave; one build identity's answer SHALL NOT stop the next. An
absent build identity SHALL refuse nothing (54).

#### Scenario: An archive not on this host

- **WHEN** one of a landing's passing build identities, which the checkout's run left, has no archive on the host and the push is asked
- **THEN** that build identity is answered absent naming where it looked, every other is written, and the push is no refusal

#### Scenario: A write that is refused

- **WHEN** the write of one build identity's entry is refused
- **THEN** that build identity's answer is the refusal with the source's words, and the next build identity is still written

### Requirement: A push repeated writes nothing

A push of a landing whose entries the store already names SHALL answer
each as held already at the digest the name is at, whether this host or
another wrote it, and SHALL move no name and retry nothing (52, rule
core.6).

#### Scenario: The same landing pushed twice

- **WHEN** a landing is pushed and then pushed again
- **THEN** the second answers every build identity held already at the digest the first wrote, and the store holds after it what it held before it

### Requirement: The push offers nothing and keeps nothing

The push SHALL put no manifest, attach no claim, sign nothing, ask no
policy and move no name but each entry's own (53, 100), and SHALL write
nothing to the host's record: which entries a landing became is answered
by its verdicts and the store (61).

#### Scenario: Nothing offered

- **WHEN** a landing is pushed
- **THEN** the store was asked to put bytes and make each entry's name and nothing else, and the signer and the policy were asked nothing

#### Scenario: Nothing kept

- **WHEN** a landing is pushed
- **THEN** every file of the host's record holds after the push what it held before it, and no file is added

### Requirement: A landing on one host replays on another

A landing whose checks moon ran on one host SHALL replay on a second host
that shares the store and syncs the landed revision: moon there SHALL
answer every task whose entry was pushed from the cache (52, C.3). On a
sluice host the push is the one that `[cache]` of `.config/sluice.toml`
names. It gets the files that checks made
(`a-run-ends-with-the-push-of-its-cache-entries`), so a task that declares
no output runs again.

#### Scenario: Every task that made a file replays

- **WHEN** sluice lands a revision on one host whose checks run moon tasks with and without declared outputs, the push runs there, and a clone on a second host sharing the store runs `timber sync` for that revision and then moon over the same tasks
- **THEN** moon's run report on the second host names each task with declared outputs as cached and no other, and each declared output holds the bytes the first host's build wrote

### Requirement: A push before the landing writes what the checkout's run left

Asked to push what a checkout left, the push SHALL ask the build what
that checkout's run left and write the cache entry of each build
identity whose outcome is a pass, once, in the order the build names
them, packed as an output named for its first task (52, 139). It SHALL
ask nothing of the landing, so it runs before the landing is decided,
and a build identity that did not pass SHALL NOT be written.

#### Scenario: A check job's run pushed

- **WHEN** a checkout's run left two passing build identities and one failed one, and the push is asked for what the checkout left
- **THEN** the store's cache names of the two passing build identities name the bytes packed for them, nothing is packed for the third, and the landing was asked nothing

#### Scenario: A checkout that ran nothing

- **WHEN** the push is asked for what a checkout left and the build answers an empty list
- **THEN** the answer names no build identity, nothing is written, and the push is no refusal

### Requirement: A push before the landing answers as the push after one does

A push of what a checkout left SHALL answer each build identity on its
own, as written, held already at the digest the store's name is at,
absent where the archive is not there, or the refusal or unreadable
answer its write gave; one build identity's answer SHALL NOT stop the
next, and a push repeated SHALL write nothing (54, core.6). It SHALL
put no manifest, attach no claim, sign nothing, ask no policy and keep
nothing (53, 61, 100).

#### Scenario: Two jobs leave the same build identity

- **WHEN** two check jobs' checkouts each left the same passing build identity, and each pushes what it left
- **THEN** the first answers it written and the second answers it held already at the digest the first wrote, with nothing moved or retried

#### Scenario: Nothing offered and nothing kept

- **WHEN** a checkout's run is pushed
- **THEN** the store was asked to put bytes and make each entry's name and nothing else, the signer, the policy and the landing were asked nothing, and the host's record holds after it what it held before it

### Requirement: A check job's push replays on a fresh host after the landing

A run whose checks moon ran in one checkout, pushed from there before
the landing with nothing kept on that host, SHALL let a publish on a
second host that holds none of the outputs offer them from the store
(52, 135).

#### Scenario: Pushed from a job, published from another runner

- **WHEN** moon runs a candidate's check tasks in one clone, as a pool's run job does, the push of what that clone left runs there, the clone is deleted, the candidate lands with signed verdicts naming the same task hashes (76) in a commit that says nothing of signed results, as none before it does, and a fresh clone on a second host sharing the store publishes the landed revision
- **THEN** the publish offers the version, every output's bytes are those the first clone's build wrote, and moon on the second host ran no task's command

#### Scenario: A job whose moon keeps outputs by digest alone

- **WHEN** the same run is pushed, landed and published in a repository whose workspace sets `experiments.casOutputsCache: true`, so moon wrote no archive in the first clone
- **THEN** the publish offers the version, and every output's bytes are those the first clone's build wrote

### Requirement: A push of a folder writes each file a run hands over

Asked to push a folder, the push SHALL write each file in it but the
signed result as the cache entry of the build whose identity the file's
name bears, under a name that holds the identity and the first 32
characters of the bytes' digest
(`a-run-ends-with-the-push-of-its-cache-entries@62a8b66bb680`). It SHALL choose none
of them, and SHALL ask no landing, build, policy, signer or projection. A
folder with no file SHALL write nothing and be no refusal.

#### Scenario: The same folder twice

- **WHEN** a folder with the archives of two builds is pushed, and then pushed again
- **THEN** each archive stands under its build identity and digest, and the second push answers both held already, adds no bytes, and gives each name the second push's moment

#### Scenario: Other bytes of one build

- **WHEN** a second folder holds other bytes for a build identity that the store has an entry of
- **THEN** both entries stand, each under its own digest

#### Scenario: A registry

- **WHEN** a folder is pushed to a registry
- **THEN** each file's entry is a tag of the build profile's cache repository, the signed result's is a tag of `cache/runs`, and no other repository is asked

### Requirement: A push to a registry asks tokens for its cache repositories alone

A push of a folder to a registry SHALL ask a token for the build profile's cache
repository and for `cache/runs`, and for no other repository of the store
(`a-host-pushes-only-the-cache-entries-of-its-own-tasks@156e16ca7bbd`).

#### Scenario: A run's folder

- **WHEN** a folder with an archive and `signed-result.json` is pushed to a registry whose realm gives a token for each scope
- **THEN** each scope asked names `cache/moon` or `cache/runs` under the repository's own, as `a_pools_push_trades_one_login_for_each_repository_it_writes` holds

#### Scenario: The requests themselves

- **WHEN** the same folder is pushed twice
- **THEN** each request to the registry is for one of those two repositories, as `a_push_of_a_folder_asks_a_registry_for_its_cache_repository_alone` holds

### Requirement: A folder that holds anything else is refused whole

A push of a folder SHALL follow no link. It SHALL refuse a folder that
holds a link, a folder, or a file that is not `signed-result.json` and
whose name is no build identity, alone or followed by `.` and an ending,
naming it, before anything is written.

#### Scenario: A link, a folder and a name of no build

- **WHEN** a folder holds an archive and beside it a link, a folder or `notes.txt`
- **THEN** the push is refused naming what it held, and the store is asked nothing

### Requirement: A push of a folder answers a file once its name gives its bytes

A push of a folder SHALL answer a file as written, or held already, only
once the store gives that file's bytes by the entry's name. It SHALL stop
at the first file whose answer is another, and write nothing after it.

#### Scenario: A store that fails one entry

- **WHEN** the store takes the first of three files, fails the second, and the push is asked again once the store is well
- **THEN** the first push answers the first written and the second not, and asks the store nothing of the third, and the second push answers the first held already and the other two written

### Requirement: A push writes the signed result last

The file `signed-result.json` of a folder SHALL be the run's signed
result. A push SHALL write it only once each other file of the folder is
held, under a name that holds the whole SHA-256 of its bytes, and SHALL
answer it once that name gives its bytes. So a result never stands
without its files.

#### Scenario: Two files and their result

- **WHEN** a folder with two archives and `signed-result.json` is pushed
- **THEN** the store records both archives and the read of each before the result's name, and the result reads back by the SHA-256 of its bytes

#### Scenario: A file that fails before the result

- **WHEN** the store fails the second of two archives beside a signed result
- **THEN** no name of the result is made

#### Scenario: A file that gives other bytes back

- **WHEN** the store names an archive and gives other bytes by that name
- **THEN** the push answers that file refused, and no name of the result is made

### Requirement: A signed result alone is refused

A push of a folder SHALL refuse one that holds `signed-result.json` and no
other file, before anything is written: a result that names no file is not
stored, and one that names files stands only after them.

#### Scenario: No file beside the result

- **WHEN** a folder holds `signed-result.json` alone
- **THEN** the push is refused naming the file, and the store is asked nothing

### Requirement: A push of bytes that are there renews their moment

Where a file's name, or the signed result's, is at the same bytes already,
a push of a folder SHALL name it there again, so its push moment is the
new push's and its keeping time starts again.

#### Scenario: A result pushed again after ten days

- **WHEN** a folder with an archive and its signed result is pushed, and pushed again ten days later
- **THEN** the push moment of both names is the second push's, and each is answered held already
