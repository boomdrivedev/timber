## ADDED Requirements

### Requirement: The profile answers the repository's declarations

The profile SHALL answer declarations from the file at the revision
asked: `outputs`, `[version]`, `[projections]` and `[[component]]` as
`landed-policy` reads them, and each output's build task from
`[build.outputs.<output>] task` (C.3, C.10). It alone SHALL read these
keys, and it SHALL refuse what the core refused of them
(`the-policy-seam-answers-the-repositorys-declarations`).

#### Scenario: Two components and a task

- **WHEN** the file at the revision declares the components `lib` and `app`, each with its outputs, paths, prefix and projections, and `[build.outputs.server]` names `task = "app:build"`
- **THEN** declarations at that revision answer both components as written, `server`'s task `app:build` and no task for the other output

#### Scenario: The one component

- **WHEN** the file at the revision holds `outputs = ["site"]`, `[projections] site = "file"`, `[version] prefix = "r"` and `[build.outputs.site] task = "web:build"`, and no `[[component]]`
- **THEN** declarations answer the one component `repository` over every path with the prefix `r`, the output `site` packed as `file`, and `site`'s task `web:build`

#### Scenario: No file at the revision

- **WHEN** the revision holds no policy file
- **THEN** declarations answer the one component `repository` over every path, with the given rule, no output and no task

#### Scenario: A task that is no text

- **WHEN** the file at the revision holds `[build.outputs.site] task = 3`
- **THEN** declarations answer unreadable naming the file and the revision, with the parser's words verbatim

#### Scenario: Two components with one prefix

- **WHEN** the file at the revision declares two components that carry the same tag prefix
- **THEN** declarations are refused naming both components and the prefix
