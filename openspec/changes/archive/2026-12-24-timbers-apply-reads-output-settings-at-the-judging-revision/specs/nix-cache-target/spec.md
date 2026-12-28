## MODIFIED Requirements

### Requirement: Apply reads the version's list from its files

The apply SHALL write each file the verified version's index holds,
read through the store by digest, into the apply's folder of files, and
the script SHALL read the list from that folder by the name `list`
gives (42, rule core.4). `list` SHALL be a setting of the type `output`:
a value that is no output's name, and an output the version holds no file
of, SHALL each stop the apply naming it, before the script runs.

#### Scenario: A closure output the version lacks

- **WHEN** `list` names `swancloud-srv`, and the version's index carries no file artifact of it
- **THEN** apply is refused naming `swancloud-srv` and the version, and no program is run

#### Scenario: A list outside the folder of files

- **WHEN** the table names `list = "../swancloud-srv"`
- **THEN** apply answers unreadable naming the installation, `list` and `../swancloud-srv`, and no program is run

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

- **WHEN** the table names `build = "packages; touch owned"`
- **THEN** apply answers unreadable carrying words that name the build `packages; touch owned`, and no file `owned` is made
