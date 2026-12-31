# jira-version-target Specification

## Purpose
Says what timber keeps in a Jira project for each version that a release's channel takes: one Jira version tied to the version's issues, released, and unreleased again when the channel moves back.

## Requirements

### Requirement: The table names the site, the project and the credential

The settings of `jira_version` SHALL be `site`, `project` and `credential`,
all three required. `site` SHALL be `https://` and a host alone, since the key
goes there, and `project` a Jira project's key. Any other key, or one of
another form, SHALL be unreadable naming the installation, the key and the
three that the target reads, and never the key's value
(`timber-keeps-no-credential`).

#### Scenario: A release that takes the integration's site

- **WHEN** `[integrations.jira]` names `site = "https://acme.atlassian.net"`, and `releases.cli` names `channel`, `project = "SHOP"` and `credential = "JIRA_VERSIONS"`
- **THEN** `cli/jira` is applied to the project `SHOP` of that site with `JIRA_VERSIONS`

#### Scenario: No project

- **WHEN** `releases.cli` names no `project`
- **THEN** `timber check` is refused naming `cli/jira` and `project`

#### Scenario: A site with a path or no https

- **WHEN** `site` is `http://acme.atlassian.net`, `https://acme.atlassian.net/jira` or `https://me:key@acme.atlassian.net`
- **THEN** the table is unreadable naming `site`, its value is in no words, and nothing is sent

### Requirement: One credential holds the account and its token

The credential SHALL be `<email>:<API token>`, one entry of the installation's
place. timber SHALL send it to the table's site, and where the site answers
401, as it does to a token with scopes, to
`https://api.atlassian.com/ex/jira/<cloud id>`, and nowhere else. One with no
`:`, or with nothing on a side of it, SHALL stop the apply with nothing sent,
naming the credential and the form.

#### Scenario: A token alone

- **WHEN** the place holds a token with no `:` for `JIRA_VERSIONS`
- **THEN** the apply is unreadable naming `JIRA_VERSIONS` and `<email>:<API token>`, and Jira is asked nothing

#### Scenario: A token with scopes

- **WHEN** the site answers the first request 401, and `api.atlassian.com` takes the same credential for that site
- **THEN** the apply goes on there, and the site is sent the credential once

#### Scenario: A token that has expired

- **WHEN** both answer 401
- **THEN** the apply is unreadable naming `JIRA_VERSIONS`, 401 and that an API token expires, with nothing written

#### Scenario: Jira answers with another address

- **WHEN** the site answers a request with a redirect to another host
- **THEN** the apply stops naming the status, and that host is sent nothing

### Requirement: No answer of Jira's shows a credential

No answer, error or line of the run SHALL hold a credential, either side of
it, a token made with it, or the form that a request carries it in. An answer
of Jira's that repeats one of them, as written or in its JSON with the escapes
read, SHALL be told by its status alone. An address SHALL be named by its
scheme, host, port and path alone
(`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`).

#### Scenario: Jira repeats the key

- **WHEN** Jira answers 400 with words that hold the token, plain or in JSON's escapes
- **THEN** the apply's answer names the request and the status, says that the answer's text is not shown, and holds neither the token nor the email

#### Scenario: Jira's own words

- **WHEN** Jira answers 400 with `Field 'fixVersions' cannot be set`, and repeats nothing that it was sent
- **THEN** the apply's answer holds those words

### Requirement: Each version that the channel takes is a released version in Jira

An apply SHALL leave the project with one Jira version, named as the version's
tag, released, with the day of its release, and in the fix versions of each of
the version's issues of that project. A fix version that a person set SHALL
stay.

#### Scenario: A version with two issues

- **WHEN** `stable` of `cli` takes `1.2.0`, whose tag is `cli-v1.2.0` and whose commits name `SHOP-9`, `SHOP-142` and `WEB-3`
- **THEN** the project `SHOP` has the version `cli-v1.2.0`, released that day, among the fix versions of `SHOP-9` and `SHOP-142`, and `WEB-3` is asked nothing

#### Scenario: An issue with another fix version

- **WHEN** `SHOP-9` has the fix version `Spring` already
- **THEN** it has `Spring` and `cli-v1.2.0` after the apply

### Requirement: A version with no issue is not sent

Where the version has no issue of the project, or Jira holds none of them in
it, the apply SHALL make no Jira version and SHALL say so. It SHALL converge,
so the installation's report names the version, and SHALL still mark the newer
versions unreleased. Where the version's commits cannot be read, the apply
SHALL be unreadable with that answer, and Jira SHALL be asked nothing.

#### Scenario: No commit names an issue

- **WHEN** `stable` takes `1.2.1`, whose commits name no key of `SHOP`
- **THEN** the project has no version `cli-v1.2.1`, the apply reports `1.2.1`, and the run says that `cli-v1.2.1` was not sent since its commits name no issue of `SHOP`

#### Scenario: A shallow clone

- **WHEN** the history lacks a commit of the version
- **THEN** the apply fails naming that commit, and Jira is asked nothing

### Requirement: An issue that Jira does not hold in the project is passed over

An issue that Jira answers it does not know, or that it answers under another
project's key, SHALL be passed over, and the run SHALL name it. The version
SHALL be tied to the others.

#### Scenario: A key mistyped in a commit

- **WHEN** the commits name `SHOP-142` and `SHOP-99999`, and Jira knows no `SHOP-99999`
- **THEN** the version is tied to `SHOP-142`, and the run names `SHOP-99999` as an issue that Jira does not hold in `SHOP`

#### Scenario: An issue that moved

- **WHEN** Jira answers `SHOP-9` with the issue `WEB-31`
- **THEN** `WEB-31` is not changed, and the run names `SHOP-9`

### Requirement: A channel that moves back marks the newer versions unreleased

An apply SHALL mark unreleased each Jira version of the same installation
whose version is newer than the applied one, but an archived one. It SHALL
leave each version that another installation or a person made. A version so
marked that the channel takes again SHALL be released again, with the day of
that release.

#### Scenario: Back by two versions

- **WHEN** `1.1.0`, `1.2.0` and `1.3.0` are released in Jira, and `stable` moves back to `1.1.0`
- **THEN** `1.2.0` and `1.3.0` are unreleased, `1.1.0` stays released, and each issue keeps its fix versions

#### Scenario: A person's version

- **WHEN** a person released the version `cli-v9.0.0` by hand, and `stable` moves back to `1.1.0`
- **THEN** `cli-v9.0.0` stays released

#### Scenario: Forward again

- **WHEN** `stable` then takes `1.3.0`
- **THEN** `1.3.0` is released with that day, and `1.2.0` stays unreleased

### Requirement: timber marks each Jira version that is its own

The description of each Jira version that timber makes SHALL hold a line that
names the repository, the installation, the version and its index. A version of
the same name that holds no such line SHALL be taken over, its description
kept above the line. One whose line names another repository or installation,
or that is archived, SHALL stop the apply, naming it, with nothing changed.

#### Scenario: A version made ahead by hand

- **WHEN** a person made the unreleased version `cli-v1.2.0` with the description `Card payments`, and `stable` takes `1.2.0`
- **THEN** that version is released, its description holds `Card payments` and timber's line, and no second one is made

#### Scenario: Two repositories with one tag

- **WHEN** the project holds `v1.2.0` with the line of `acme/shop`, and an apply of `acme/web` takes its own `v1.2.0`
- **THEN** the apply is refused naming `v1.2.0` and `acme/shop`, and nothing is changed

### Requirement: Jira is read before it is written, and a second run changes nothing

An apply SHALL read the project, its versions and the issues before its first
write, and SHALL send only what differs. An apply of what Jira holds already
SHALL send no write.

#### Scenario: Applied again

- **WHEN** `timber apply cli/jira` runs a second time with no move between
- **THEN** Jira is sent no write, and the run says again what was not sent

#### Scenario: An apply that was cut off

- **WHEN** an apply made the version and tied one of two issues, and stopped
- **THEN** the next apply ties the other issue, releases the version, and makes no second one

### Requirement: What the installation runs is recorded in the project

timber SHALL keep, in a property of the Jira project named for the repository
and the installation, the version applied, its index and when, what was not
sent, and the version of an apply that is not finished. Current and report
SHALL answer from it. One that names an apply not finished SHALL be unread,
naming the version, so the next apply runs (89, 91).

#### Scenario: A version that was not sent

- **WHEN** `1.2.1` was applied and not sent, since it has no issue
- **THEN** current answers the index of `1.2.1`

#### Scenario: Back after an apply that was cut off

- **WHEN** an apply of `1.3.0` stopped after it released the version, and `stable` moves back to `1.2.0`, which the property names as applied before
- **THEN** current is unread naming `1.3.0`, and the apply marks `1.3.0` unreleased

#### Scenario: Never applied

- **WHEN** the project has no such property, and Jira answers the project
- **THEN** current is absent

#### Scenario: A project that the account may not see

- **WHEN** Jira answers 404 for the property and for the project
- **THEN** current is unread naming the project, and is not absent

### Requirement: The profile passes the target group

The target SHALL pass the conformance suite's target group over a stand-in
for Jira's service, holding a marker
(`every-profile-passes-the-one-conformance-suite@3ea344680f6e`). No test of it
SHALL reach a Jira site.

#### Scenario: The group over the stand-in

- **WHEN** the target group runs over the target and the stand-in
- **THEN** each scenario passes but the one for a target that holds no marker, which does not apply
