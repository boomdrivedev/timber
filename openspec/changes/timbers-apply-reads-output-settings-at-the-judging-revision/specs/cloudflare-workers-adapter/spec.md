## ADDED Requirements

### Requirement: The cloudflare_workers adapter's archive names one output

`archive` SHALL be a setting of the type `output`, the name of the one
output of the component whose file holds the site, by default
`<component>.tar.gz`. An apply SHALL read it as it reads each setting
that names an output (`installation-apply`).

#### Scenario: The archive is typed

- **WHEN** timber's own `cloudflare_workers` definition is read
- **THEN** its setting `archive` is of the type `output`, with a default, and `folder` is a string

#### Scenario: A path in place of a name

- **WHEN** an installation names `archive = "../site.tar.gz"`
- **THEN** apply answers unreadable naming the installation, `archive` and `../site.tar.gz`, and no program is run

#### Scenario: A version without the archive

- **WHEN** a version with no file of `site.tar.gz` is handed to the adapter for an installation of `site` that names no `archive`
- **THEN** its apply is refused naming `site.tar.gz` and the version, and `bun` is not run
