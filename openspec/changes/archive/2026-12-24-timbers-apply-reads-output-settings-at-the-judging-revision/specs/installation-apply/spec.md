## ADDED Requirements

### Requirement: Apply reads each setting that names an output at the judging revision

Where the judging revision of the version applied declares the
installation with the target the landed head gives it, the core SHALL
hand the target each setting that names an output as that revision gives
it, and each other setting as the head gives it. The judging revision is
the one the version's landing names, or the version's own where it names
none (`the-policy-is-read-from-a-landed-revision@8dc9c8ac3849`).

#### Scenario: A landing that adds a file to a GitHub release

- **WHEN** a landing adds the output `app-arm64.tar.gz` and names it among the files that `github` of `app` attaches, beside `app-x64.tar.gz`, the landing's judging revision names `app-x64.tar.gz` alone, and the landing's version is applied to `github`
- **THEN** the target is handed `app-x64.tar.gz` alone, and the release is made

#### Scenario: One output's name

- **WHEN** `live` of `site` names `archive = "site.tar.gz"` at the judging revision and `archive = "pages.tar.gz"` at the head, both with `cloudflare_workers`
- **THEN** the target is handed the archive `site.tar.gz`

#### Scenario: A setting the judging revision leaves to its default

- **WHEN** `live` of `site` names no `archive` at the judging revision and `archive = "pages.tar.gz"` at the head
- **THEN** the target is handed no `archive`, and reads its default, `site.tar.gz`

#### Scenario: Each other setting at the head

- **WHEN** `deneb` of `dashboards` names the dataset `old` and the dashboards `overview` at the judging revision, and the dataset `new` and the dashboards `overview` and `queue` at the head
- **THEN** the target is handed the dataset `new` and the dashboards `overview`

#### Scenario: A landing that names no judging revision

- **WHEN** the version's landing names no judging revision, and the head changes the list of `cache` of `flake` after that version's revision
- **THEN** the target is handed the list as the version's own revision gives it

#### Scenario: A target whose settings name no output

- **WHEN** the installation's target answers that no setting of it names an output
- **THEN** the policy's installations are asked at the landed head alone

### Requirement: Apply reads the output settings at the head where the judging revision has none

Where the judging revision declares no such installation of the
component, or declares it with another target, the core SHALL hand the
target the settings that name outputs as the landed head gives them. A
setting that the target requires, and that the judging revision's table
does not give, SHALL be read at the head too.

#### Scenario: An installation that a landing adds

- **WHEN** a landing adds the installation `docs` of `site`, whose judging revision does not declare it, and `docs` is applied
- **THEN** the target is handed the archive as the head gives it

#### Scenario: Another target at the judging revision

- **WHEN** the judging revision declares `live` of `site` with `alchemy`, and the head declares it with `cloudflare_workers`
- **THEN** every setting is handed as the head gives it

#### Scenario: No policy file at the judging revision

- **WHEN** the judging revision holds no policy file
- **THEN** every setting is handed as the head gives it

#### Scenario: A required setting that is renamed

- **WHEN** the head's target requires `files`, the head names `files = ["app.tar.gz"]`, and the judging revision's table names `assets = ["app.tar.gz"]` and no `files`
- **THEN** the target is handed `files = ["app.tar.gz"]` and no `assets`

### Requirement: Output settings that cannot be read stop the apply

Where the policy at the judging revision cannot be read, or gives an
output setting that the head's target cannot read, apply SHALL answer
unreadable, naming that revision, with the policy's or the target's words
(58, 59). It SHALL not read the setting at the head in its place, and the
target SHALL be asked for no desired, current, report or apply.

#### Scenario: A judging revision whose policy cannot be read

- **WHEN** the policy answers the installations at the judging revision unreadable
- **THEN** apply answers unreadable with those words, and the target is asked to apply nothing

#### Scenario: A value of another form

- **WHEN** the judging revision's table gives an output setting a value that the head's target cannot read
- **THEN** apply answers unreadable naming the installation, the setting and the judging revision, and the target is asked to apply nothing

### Requirement: Apply answers absent where the version lacks an output its settings name

Before the target is handed the version, the core SHALL find in the
version's index the file of each output that the settings name. Where the
index holds none, apply SHALL answer absent, naming the output, the
version, the installation, the setting and the revision the setting was
read at, and the target SHALL be asked to apply nothing (42,
`a-github-release-target-runs-gh-with-a-token-read-at-use@c4eaa2fadd46`).

#### Scenario: An added installation ahead of its output

- **WHEN** a landing adds the output `docs.tar.gz` and the installation `docs` that names it, and `docs` is applied while its channel's head is a version without that output
- **THEN** apply answers absent naming `docs.tar.gz`, the version, `docs` and the landed head, and the target is asked to apply nothing

#### Scenario: A release that attaches no file

- **WHEN** a GitHub release's list of files is empty
- **THEN** apply answers no absence for it, and the target is asked to apply

#### Scenario: An installation that runs the version already

- **WHEN** the target's current answers the version's index, and the settings, read at the head, name an output the version lacks
- **THEN** apply answers that the installation runs that version, as before, and not absent
