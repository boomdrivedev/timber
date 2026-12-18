## RENAMED Requirements

- FROM: `### Requirement: The Nix cache target is a target profile of its own`
- TO: `### Requirement: The Nix cache target is a definition timber ships`

- FROM: `### Requirement: The target's table names the cache and the closures, and nothing else`
- TO: `### Requirement: The target's table names the cache, the build and the list, and nothing else`

- FROM: `### Requirement: The closure's form is read in one place`
- TO: `### Requirement: The list's form is checked before Nix runs`

- FROM: `### Requirement: Apply reads each closure the version names by digest`
- TO: `### Requirement: Apply reads the version's list from its files`

- FROM: `### Requirement: The token reaches one run of cachix alone`
- TO: `### Requirement: The token reaches cachix alone`

## MODIFIED Requirements

### Requirement: The Nix cache target is a definition timber ships

The Nix cache target SHALL be timber's own definition `nix_cache`, a
file of TOML embedded in timber, read by the one reader of definitions
and bound on every host by that name; a host's or a repository's
`[adapters.nix_cache]` SHALL stand over it. timber SHALL hold no code of
the Nix cache target's own: the target reads nothing that one run does
not say (C.12, `timber-meets-each-system-through-an-adapter`).

#### Scenario: Bound by its profile name

- **WHEN** a repository's installation names `target.nix_cache = { attic = "fleet:swancloud", build = "packages", list = "swancloud-srv" }`, and neither the host nor the repository defines `nix_cache`
- **THEN** apply of that installation runs timber's own `nix_cache` definition, handed the installation with those settings

#### Scenario: A Cachix cache bound by the same profile

- **WHEN** a repository's installation names `target.nix_cache = { cachix = "boomdrive", build = "packages", list = "set-aarch64-darwin", credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" } }`
- **THEN** apply of that installation runs the same definition, handed the installation with those settings

#### Scenario: The shipped definition reads

- **WHEN** timber's own `nix_cache` definition is read
- **THEN** it reads with no refusal, its settings `attic`, `build`, `cachix` and `list`, its credentials handed by value, at the version's revision, with no read

#### Scenario: The host's definition stands over it

- **WHEN** the host's bindings file defines `[adapters.nix_cache]`
- **THEN** an apply of an installation naming `nix_cache` runs the host's definition alone

### Requirement: The target's table names the cache, the build and the list, and nothing else

The installation's `nix_cache` table SHALL name one cache, by `attic`,
`<server>:<cache>`, or by `cachix`; `build`; `list`; and, with `cachix`
alone, `credentials`. Each setting SHALL be a string. Another key, or a
setting that is no string, SHALL answer apply unreadable naming the
installation and the key, with no program run. Both caches, neither, or
a cache of another form SHALL be refused by the script's words before
Nix runs (45, 58, rule core.21).

#### Scenario: A token in the table

- **WHEN** the installation's `nix_cache` table names `attic`, `build`, `list` and `token`
- **THEN** apply answers unreadable naming the installation and `token`, and no program is run

#### Scenario: A cache with no server

- **WHEN** the table names `attic = "swancloud"`
- **THEN** apply answers unreadable carrying words that name `attic` and say it is `<server>:<cache>`, and neither nix nor attic is run

#### Scenario: Both caches named

- **WHEN** the table names `attic = "fleet:swancloud"`, `cachix = "boomdrive"`, `build`, `list` and `credentials`
- **THEN** apply answers unreadable carrying words that name `cachix` and say the table names one cache, and neither nix, attic nor cachix is run

#### Scenario: No cache named

- **WHEN** the table names `build` and `list` alone
- **THEN** apply answers unreadable carrying words that name the installation and say it names no cache, by `attic` or by `cachix`, and nix is not run

#### Scenario: A credential beside attic

- **WHEN** the table names `attic = "fleet:swancloud"`, `build`, `list` and `credentials = { CACHIX_AUTH_TOKEN = "attic-fleet" }`
- **THEN** apply answers unreadable carrying words that say attic reads its token from its own configuration on the host, and neither nix nor attic is run

#### Scenario: A build beside attic

- **WHEN** the table names `attic = "fleet:swancloud"`, `build = "packages"` and `list = "swancloud-srv"`
- **THEN** the table is read as the attic cache `fleet:swancloud`, the build `packages` and the list `swancloud-srv`

#### Scenario: Closures in place of a list

- **WHEN** the table names `closures = ["swancloud-srv"]` beside `attic` and `build`
- **THEN** apply answers unreadable naming the installation and `closures`, and no program is run

### Requirement: A closure's artifact names its roots

The version's list SHALL be the file of the component's output that
`list` names, packed by the file projection: one absolute store path per
line, each a root of the closure, as `nix build --print-out-paths`
prints it (C.11, C.12). The store SHALL hold the file and no store path
of the closure; the paths are the cache's (section 10).

#### Scenario: A machine's closure

- **WHEN** the file of `set-aarch64-darwin` at the version applied holds two lines, each a store path
- **THEN** the version's list is those two store paths

### Requirement: The list's form is checked before Nix runs

A list file with no line, or with an empty line, a repeated line or a
line that is no absolute path, SHALL be refused by the script's words
naming the list's output and the line, before Nix runs, and nothing SHALL
be pushed.

#### Scenario: A line that is no store path

- **WHEN** the list's file holds a line `result`
- **THEN** apply answers unreadable carrying words that name the list's output and `result`, nix is not run, and nothing is pushed

#### Scenario: A list with no line

- **WHEN** the list's file is empty
- **THEN** apply answers unreadable carrying words that name the list's output and say it names no path, and nix is not run

### Requirement: Apply reads the version's list from its files

The apply SHALL write each file the verified version's index holds,
read through the store by digest, into the apply's folder of files, and
the script SHALL read the list from that folder by the name `list`
gives (42, rule core.4). A `list` that is empty, `.` or `..`, or holds a
`/`, SHALL be refused by the script's words naming it, and an output the
version holds no file of naming the output and the version, before Nix
runs.

#### Scenario: A closure output the version lacks

- **WHEN** `list` names `swancloud-srv`, and the version's index carries no file artifact of it
- **THEN** apply answers unreadable carrying words that name `swancloud-srv` and the version, and neither nix nor attic is run

#### Scenario: A list outside the folder of files

- **WHEN** the table names `list = "../swancloud-srv"`
- **THEN** apply answers unreadable carrying words that name `../swancloud-srv` and say it is the name of one of the component's outputs, and nix is not run

### Requirement: Apply pushes each root with its closure through attic

Where the table names `attic`, once the paths Nix made are the version's
list, the script SHALL run `attic push <server>:<cache>` with each path
of the list, which pushes each path with its closure; attic's own words
on a failure SHALL be the answer, unreadable, verbatim (59).

#### Scenario: Pushed with its closure

- **WHEN** the table names `attic`, and Nix made the list's one root, which refers to one other store path
- **THEN** after the apply the cache holds both store paths

### Requirement: The push uses the installation's own credential

Where the table names `attic`, the push SHALL be run with the credential
attic reads from its own configuration on the host, at the push, the
installation's own place (45). timber SHALL pass no token on attic's
command line or in its variables, SHALL read nothing of attic's
configuration, and SHALL keep nothing of it (rule core.21).

#### Scenario: The token stays attic's

- **WHEN** apply pushes to an attic cache whose token is held only in attic's own configuration
- **THEN** the push succeeds, and neither attic's command line, its variables as timber set them, nor anything timber wrote holds the token

### Requirement: current and report are unread, since a cache keeps no marker

A Nix binary cache holds store paths by their hash and keeps no name a
marker could be held under, so the definition SHALL name no read, and
`current` and `report` SHALL answer unreadable, saying the adapter reads
nothing of what runs, never a digest and never converged (119, 89, 98).

#### Scenario: Current after an apply

- **WHEN** a version is applied and current is asked
- **THEN** current answers unreadable saying the `nix_cache` adapter reads nothing of what runs, so it holds no marker of what it applied, and no program is run

### Requirement: A Cachix cache is named by its name, with the host's credential

Where the table names `cachix`, it SHALL be the cache's name on Cachix,
one or more lowercase letters, digits and `-`, beginning with no `-`,
and `credentials` SHALL map `CACHIX_AUTH_TOKEN` to the host's credential
holding a token that may push to that cache (118). Either otherwise
SHALL be refused by the script's words naming the key, before Nix runs,
and nothing SHALL be pushed.

#### Scenario: Boomdrive's cache

- **WHEN** the table names `cachix = "boomdrive"`, `build = "packages"`, `list = "set-x86_64-linux"` and `credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" }`
- **THEN** the table is read as the Cachix cache `boomdrive`, the credential `cachix-boomdrive`, the build `packages` and the list `set-x86_64-linux`

#### Scenario: A cache's address in place of its name

- **WHEN** the table names `cachix = "https://boomdrive.cachix.org"`
- **THEN** apply answers unreadable carrying words that name `cachix` and say it is the cache's name on Cachix, and neither nix nor cachix is run

#### Scenario: Cachix with no credential

- **WHEN** the table names `cachix = "boomdrive"`, `build` and `list`, and no `credentials`
- **THEN** apply answers unreadable carrying words that name `CACHIX_AUTH_TOKEN` and say Cachix needs the host's credential, and neither nix nor cachix is run

### Requirement: Apply pushes each root with its closure through cachix

Where the table names `cachix`, once the paths Nix made are the
version's list, the script SHALL run `cachix --config
<scratch>/cachix.dhall push <name>` with each path of the list, which
pushes each path with its closure, skipping what the cache holds;
cachix's own words on a failure SHALL be the answer, unreadable,
verbatim (59).

#### Scenario: Pushed to Cachix

- **WHEN** the table names `cachix = "boomdrive"`, and Nix made the version's list
- **THEN** cachix is run once, after nix build, with `--config`, `push`, `boomdrive` and every path of the list, and apply answers converged

#### Scenario: Cachix refuses the push

- **WHEN** cachix fails with the words `Binary cache boomdrive doesn't exist or you're not authorized to access it.`
- **THEN** apply answers unreadable carrying those words verbatim

### Requirement: The Cachix token is the host's, read at the moment of use

The token SHALL be handed by value, as an adapter hands a credential:
the file the host's `[credentials]` names read once the apply begins,
trimmed of trailing whitespace. A name the host's file lacks, a file
that cannot be read, or one of whitespace alone SHALL be unreadable
naming the credential, and no program SHALL be run. current and report
SHALL read no credential (45, 64).

#### Scenario: A credential the host does not name

- **WHEN** the table names `credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" }`, and the host's bindings file names no such credential
- **THEN** apply answers unreadable naming `cachix-boomdrive` and the bindings file, and no program is run

#### Scenario: A token file that cannot be read

- **WHEN** the host's `[credentials]` names `cachix-boomdrive` at a path where no file is
- **THEN** apply answers unreadable naming `cachix-boomdrive` and the path, with the operating system's words, and no program is run

#### Scenario: A token file of whitespace alone

- **WHEN** the file the credential names holds only a newline
- **THEN** apply answers unreadable naming `cachix-boomdrive`, and no program is run

#### Scenario: current reads no credential

- **WHEN** the host's bindings file names no `cachix-boomdrive`, and current is asked of the installation
- **THEN** current answers unreadable saying the `nix_cache` adapter reads nothing of what runs

### Requirement: The token reaches cachix alone

The run SHALL see none of the host's `CACHIX_*` variables, and
`CACHIX_AUTH_TOKEN` set to the token. The script SHALL unset it before
any run of Nix and hand it to cachix's run alone, in no argument and no
answer. cachix's `--config` SHALL name a file absent from the
operation's own folder, made empty and removed after, so no token,
signing key or configuration of the host's is read (rule core.21).

#### Scenario: The host's own cachix settings

- **WHEN** timber runs with `CACHIX_AUTH_TOKEN` and `CACHIX_SIGNING_KEY` of the host's set, and apply pushes to `boomdrive`
- **THEN** cachix sees `CACHIX_AUTH_TOKEN` set to the token the credential's file holds and no `CACHIX_SIGNING_KEY`, no run of nix sees `CACHIX_AUTH_TOKEN`, cachix's `--config` names a file that does not exist in the operation's folder, and no argument holds the token

#### Scenario: The folder is removed

- **WHEN** apply pushes to `boomdrive`, and cachix succeeds or fails
- **THEN** the folder its `--config` named no longer exists once apply answers

### Requirement: A closure is pushed to Cachix and realised from it alone, by hand

A test behind the `tools` feature, run by hand under `check-cachix`,
SHALL apply through timber's own definition a flake's revision whose
package is a root new to a throwaway public cache the operator names in
`TIMBER_TOOLS_CACHIX`, its token in a file the host's credentials name;
then a fresh Nix store, trusting only the cache's key, SHALL realise the
root and its leaf from that cache alone. It SHALL refuse to run without
the setting, naming it (C.12; rule core.38).

#### Scenario: Realised from Cachix alone

- **WHEN** the version is applied to the Cachix installation with `build = "packages"`, the checkout at its revision, with wrong `CACHIX_AUTH_TOKEN` and `CACHIX_SIGNING_KEY` values in the test's own process
- **THEN** a fresh Nix store with the cache as its only source realises the root, and holds the leaf it refers to

#### Scenario: No cache named

- **WHEN** `moon run cli:cachix` runs with `TIMBER_TOOLS_CACHIX` unset
- **THEN** it fails naming `TIMBER_TOOLS_CACHIX`, and nothing is built or pushed

## ADDED Requirements

### Requirement: The table's build is one attribute of the flake

`build` SHALL be the name of one attribute of the flake's outputs whose
packages are keyed by system, such as `packages`: one or more letters,
digits, `_`, `-` and `'`, beginning with a letter or `_`. A `build` of
another form SHALL be refused by the script's words naming `build`
before Nix runs, since the system is the applying machine's own
(`the-familys-nix-cache-is-installations-of-the-flake-that-timber-applies`).

#### Scenario: Boomdrive's cache for one system

- **WHEN** the table names `cachix = "boomdrive"`, `credentials = { CACHIX_AUTH_TOKEN = "cachix-boomdrive" }`, `list = "set-aarch64-darwin"` and `build = "packages"`
- **THEN** the table is read as the Cachix cache `boomdrive`, the credential `cachix-boomdrive`, the list `set-aarch64-darwin` and the build `packages`

#### Scenario: A build naming a system

- **WHEN** the table names `build = "packages.aarch64-darwin"`
- **THEN** apply answers unreadable carrying words that name `build` and say the system is the applying machine's own, and neither nix nor cachix is run

#### Scenario: A build that is no name

- **WHEN** the table names `build = "1packages"`
- **THEN** apply answers unreadable carrying words that name `build` and say it is the name of one attribute of the flake, and neither nix nor cachix is run

### Requirement: Apply is one run of a script that takes its settings as arguments

The apply SHALL run `sh -c <script>` once, the script timber's own
definition holds, with the installation's component and name, `attic`,
`cachix`, `build`, `list`, the folder of the version's files and the
operation's own folder, each as one argument of its own. No setting and
no placeholder SHALL stand in the script's text, so a setting's words
are never read as the script's.

#### Scenario: The script's arguments

- **WHEN** the version is applied to an installation naming `cachix = "boomdrive"`, `build = "packages"` and `list = "set-aarch64-darwin"`
- **THEN** `sh` is run once with `-c`, the script, `nix_cache`, the component, the installation, an empty `attic`, `boomdrive`, `packages`, `set-aarch64-darwin`, the folder of files and the operation's folder

#### Scenario: A setting holding a shell's words

- **WHEN** the table names `list = "set; touch owned"`
- **THEN** apply answers unreadable carrying words that name the output `set; touch owned` and the version, and no file `owned` is made

### Requirement: Apply makes the flake in the checkout at the version's revision

The definition SHALL name `at_revision = true`, so the apply runs in
the checkout `timber apply` runs in, at the revision the verified index
names with no change to a tracked file, and makes no worktree of its
own; otherwise the apply SHALL be refused naming both revisions, the
checkout, or the index that names no revision, with no program run
(`an-installation-applied-in-ci-names-its-setup`).

#### Scenario: An index naming no revision

- **WHEN** the version's index names no revision
- **THEN** apply is refused naming the index and the version, and neither sh nor nix is run

#### Scenario: The checkout at another commit

- **WHEN** the checkout's head is another commit than the index's revision
- **THEN** apply is refused naming both revisions, no worktree is made, and neither sh nor nix is run

#### Scenario: The checkout at the revision

- **WHEN** the checkout's head is the index's revision, and no tracked file holds a change
- **THEN** nix is given the checkout's own flake, `.`, and the script runs in the checkout

### Requirement: Apply makes every package of the attribute for the machine's system

Once the settings and the list are checked, the script SHALL read the
system of the machine's Nix, list the packages of `<build>.<system>`,
and make them all with one `nix build`, with the flake's own
`nixConfig` accepted and the revision's lock file as it is, so a path
the cache holds is fetched and not built. An attribute with no package
SHALL be refused naming it; Nix's words on a failure SHALL be the
answer, verbatim (59).

#### Scenario: Every package made for the machine's system

- **WHEN** the machine's Nix answers the system `aarch64-darwin`, and the revision's flake gives `flume` and `launcher` under `packages.aarch64-darwin`
- **THEN** nix build is run once, with `nix-command` and `flakes` enabled, `--no-link`, `--print-out-paths`, `--accept-flake-config`, `--no-update-lock-file`, and `.#packages.aarch64-darwin."flume"` and `.#packages.aarch64-darwin."launcher"`

#### Scenario: No package for the machine's system

- **WHEN** the revision's flake gives `packages.aarch64-darwin` with no package in it
- **THEN** apply answers unreadable carrying words that name `packages.aarch64-darwin`, nix build is not run, and cachix is not run

#### Scenario: Nix fails to make a package

- **WHEN** nix build fails with the words `error: builder for '/nix/store/…-launcher.drv' failed with exit code 1`
- **THEN** apply answers unreadable carrying those words verbatim, and cachix is not run

### Requirement: Apply pushes only the version's list, made

The paths Nix made SHALL be the paths of the version's list, as sets;
otherwise the script SHALL refuse, naming the first path that differs,
a path of the list Nix did not make before a path made that the list
does not name, with the version and the system, and nothing SHALL be
pushed. Where they are the same, it SHALL push the list's paths
(`each-file-is-built-once-and-taken-everywhere-by-its-digest`).

#### Scenario: The made paths are the list

- **WHEN** the table names `cachix = "boomdrive"`, and Nix made the two roots the version's list names
- **THEN** cachix is run once with `push`, `boomdrive` and both roots, and apply answers converged

#### Scenario: A root the flake did not make

- **WHEN** the version's list names a root that Nix did not make
- **THEN** apply answers unreadable carrying words that name that root, the version and the system, and say the list names it and Nix did not make it; cachix is not run

#### Scenario: A path made that the list does not name

- **WHEN** Nix made every root of the version's list, and one path more
- **THEN** apply answers unreadable carrying words that name that path, and say Nix made it and the list does not name it; cachix is not run

### Requirement: The list's paths are made at the revision and realised from the cache alone

A tools-layer test SHALL commit, in a scratch repository, a flake with
no input whose `packages` for the host's system give a root that refers
to a leaf; publish a version of that revision whose list names the root;
apply it through timber's own definition with `build = "packages"`, the
checkout at the revision, to an attic server started for the test; then
a fresh Nix store, trusting only the cache's key, SHALL realise the root
and its leaf from that cache alone (C.12).

#### Scenario: Made and realised from the cache alone

- **WHEN** the version is applied with `build = "packages"` to the cache installation
- **THEN** a fresh Nix store with the cache as its only source realises the root, and holds the leaf it refers to

## REMOVED Requirements

### Requirement: Apply pushes only from the host that holds the closure

**Reason**: Every apply makes the version's list at its revision before
it pushes, so the cache takes paths from a machine that holds none
before the apply; a path the host already holds is not built again.

**Migration**: The installation names `build`, the flake attribute whose
packages for the machine's system are the list's paths, and `list` in
place of `closures`.

### Requirement: The profile passes the target group

**Reason**: The target is a definition with no read, and the adapter's
own tests run the target group over such a definition.

**Migration**: None.

### Requirement: A closure built on one host is realised on another from the cache alone

**Reason**: The apply makes the list's paths at the version's revision;
its proof is the requirement "The list's paths are made at the revision
and realised from the cache alone".

**Migration**: None.
