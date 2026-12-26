# Design

## Context

An apply knows the version that its channel holds, hands it to one target, and
tells each tool that is on (`deploy-telling`). A release table of an
integration is an installation whose target the integration's adapter names
(`integrations`). So Jira needs a target, `jira_version`, a telling, `jira`,
and one fact that neither is handed today: the version's issues.

What the code gives:

- The drive store records the commits of each version, `Publish.notes`.
  `notes::noted` derives them again where no record does.
- `dash0` is a target in code that keeps a marker of what it applied. `github`
  is a telling in code beside the one that runs a program.
- `ureq` is a dependency of `timber-command`, and `profiles/loopback.rs` is a
  stand-in of an HTTP service for its unit tests.

Claims that bind this: the two that the proposal and the specs name,
`timber-meets-each-system-through-an-adapter@9183dc3fa7eb`,
`timber-gets-each-credential-through-secretspec@0b5dbea34b20`,
`a-repository-names-once-where-its-deploys-keys-are`,
`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b` and
`a-forges-entry-of-a-deploy-decides-nothing`.

## Goals / Non-Goals

**Goals:**

- One reading of a version's issues, which every target and tool is handed.
- One client for Jira, which both adapters use and one stand-in answers, and
  one function for it and the registry's client that holds back a credential.
- An apply that was cut off is finished by the next one.

**Non-Goals:**

- A general HTTP adapter for a repository's definitions. Another tracker is
  told by a program with `TIMBER_ISSUES`.
- A way to point the shipped binary at another address than Jira's. The tests
  reach the stand-in through a door that only a test build has.

## Decisions

### 1. The core reads the issues once, and the version carries them

`timber-core` gets a module `issues`: `named_in(text)` gives the keys of a
text, and `of(...)` those of a version, from `Publish.notes.commits` or from
`notes::noted`, with each message read by `History::message`. `timber-seams`
gets `IssueKey`, which orders by project and then by number, and `Verified`
gets `with_issues` and `issues() -> SeamResult<&[IssueKey]>`. A `Verified` made
without them has none. `apply` sets them where it makes its `Verified`, so
`Deploy.version` carries them too.

An error is carried and not raised: an installation that has nothing to do
with Jira must not fail on a shallow clone. Each reader decides. The target
fails, since a version sent with too few issues would stay so. The telling of
`jira` tells nothing. A program is run without the variable.

*Instead:* each adapter reads the history itself. Two readers would differ in
time, and an adapter is handed no history.

*Instead:* the issues are recorded at publish. That changes an event's form for
a fact that the recorded commits hold already.

### 2. What counts as a key

The form is the one in `version-issues`. The core does not know which projects
exist, so `UTF-8` and `SHA-256` count as keys, and `TIMBER_ISSUES` holds them.
`jira_version` takes only those of its project. The telling sends all, and
Jira answers which it does not know (decision 8). A list of words to leave out
would be wrong for a project that is named so.

### 3. A tell's settings are named by timber's own definition

`integrations.toml` gets:

```toml
[adapters.jira]
release = "jira_version"

[adapters.jira.tells.deployment]
code = "jira_deployment"
settings = ["site"]
```

`ToolTold` gets `settings`, a map that JSON leaves out where it is empty.
`integrations.rs` reads them where the integration is told of deploys, and
judges `site` there, so a wrong one stops at `timber check` and not at a
deploy. The same function of `timber-verify` judges a site for the target's
table. A setting that the tell takes is no longer refused where there is no
release table. A repository's definition of a tell keeps its three keys.

*Instead:* the whole table is handed over. A misspelled key would then be
carried and never named.

### 4. One client, `profiles/jira/`

A client over `ureq` with no redirect followed, statuses read as answers, and
an end for each request: 30 seconds for the target, and what is left of the
minute for the telling. It knows the site and `api.atlassian.com`, and no other
address. In a test build it can be made over a stand-in, which it asks at
`<base>/<host>/<path>`, so one loopback plays both, and a test sees which host
was sent which key.

It follows the registry's client. The body of an answer is private to it: a
reader takes a type from it, and each word made of it goes through one
function. That function is the registry's own today, inside
`profiles/store/registry/client.rs`. Both clients need it, so it moves to
`profiles/sent.rs`, which holds what a request was sent with, finds it in an
answer as written or in its JSON with the escapes read, and gives the words
said in its place. The function that names an address by its scheme, host, port
and path moves with it. The registry's words do not change, and its tests stay
where they are. What only a registry has, its challenge, its token's realm and
its `Location`, stays with it.

What Jira was sent is the credential, each side of it, its base64 form and the
token made with it. An answer other than the one expected is told by the
request's own name, such as `the version cli-v1.2.0`, the status, and Jira's
words from `errorMessages`, `errors` or `message` on one line, or by the status
alone where it repeats one of them.

The stand-in, `profiles/jira/stand_in.rs`, answers with the examples of Jira's
documentation, kept as files that each name their page. The description of the
deployments interface gives examples of its members and none of a whole
answer, so that file is put together from them. An issue's example shows no fix
version, so the stand-in takes the example of a version for it. It holds what it
was sent, refuses a field that the documentation does not name, answers a read
of a deployment 401, and can fail the nth request or lose an answer.

#### Why no library

| Crate | Last release | Versions | Deployments | What it lacks |
|---|---|---|---|---|
| `jira` | 0.6.0, 2026-12-22 | yes | yes | the sign-in by client credentials, and the address that goes with it: it asks `/rest/deployments/0.1`, which takes no such token |
| `gouqi` | 0.20.0, 2025-10-21 | yes | no | deployments |
| `jira_v3_openapi` | 1.6.1, 2026-02-09 | yes | no | deployments |

`jira` covers both interfaces and is maintained, but its first release of this
code is of 2026-09-30, and five more versions since each could break the last.
Its deployments cannot be asked with the credential that a self-hosted tool
has. Its errors hold the answer's body and the address, so each would need the
function above around it. Nine requests with the client that timber has cost
less than that. It is worth another look once it has that sign-in.

### 5. `jira_version` is a target in code

It lives in `profiles/target/jira_version/`, bound beside `clan` and `dash0`
with the checkout's repository. A definition with runs would need a program
for Jira on every machine, and an apply here decides each write from what it
read.

| What | Request to the site, with `email:token` as basic credentials |
|---|---|
| the project's id | `GET /rest/api/3/project/{key}` |
| its versions, page by page | `GET /rest/api/3/project/{key}/version` |
| an issue | `GET /rest/api/3/issue/{key}?fields=fixVersions` |
| make a version, change one | `POST /rest/api/3/version`, `PUT /rest/api/3/version/{id}` |
| add a fix version | `PUT /rest/api/3/issue/{key}?notifyUsers=false` with `update.fixVersions[].add` |
| the marker | `GET` and `PUT /rest/api/3/project/{key}/properties/{property}` |

The order of an apply:

1. Read the table, the credential and the version's issues; keep the project's.
2. Read the project, its versions, the marker and each issue. Refuse here a
   version of this name that is another installation's or archived.
3. Write the marker with `applying`.
4. Where Jira holds one issue at least: make the version if it lacks, or take
   it over; add it to each issue that lacks it; then mark it released, with the
   day in UTC.
5. Mark unreleased each newer version that is this installation's, the oldest
   first. Newer is by SemVer, from the version in timber's line.
6. Write the marker with no `applying`.

So a release that Jira shows is tied to its issues already, and an apply that
was cut off leaves `applying`, which makes current unread and the next apply
run. The writes of steps 4 and 5 are only those that differ.

### 6. Two marks in Jira

The line in a version's description says whose the version is:

```text
timber: acme/shop cli/jira 1.2.0 sha256:4f2a…
```

The marker says what the installation runs. It is a property of the project,
which Jira's pages do not show, by the key `timber-` and 32 hexadecimal
characters of the SHA-256 of `<owner>/<name>/<component>/<installation>`, as
Dash0's marker is named. Its value is `timber/jira/v1`: the repository, the
component, the installation, `applied` and `applying`. `applied` holds `index`,
`version`, `tag`, `at`, `sent`, `unknown` (the first 20 keys that Jira does not
hold) and `more` (how many there are beside those), since a property holds
32,768 characters at most. `applying` holds an `index` and a `version`.

The versions alone cannot say what runs, since a version with no issue is not
sent. With no marker its installation would never converge, and each run would
apply it again. The marker is timber's own record and no version, so the
version is still not sent.

*Instead:* a version with no issue answers an error. The cloud would start its
apply again and again, for a thing that no one has to mend.

### 7. What was not sent is a note of the report

`Running` gets `note: Option<String>`, left out of JSON where there is none.
`report` makes it from the marker, so a second run says it too. It names 20
unknown keys at most, and how many more. The core answers it with `running`,
the command prints it, and `Reported` does not take it, so no claim's form
changes.

*Instead:* the target prints by itself. Then `--json` would lack it, and no
test of the core would see it.

### 8. The telling of `jira`

It lives in `profiles/tools/jira/`, picked where the adapter is `jira` and the
repository defines none. `open` looks at the address and then at the issues
before it asks for the key, and its refusal is the one line that the run says.
The minute of a state, its tries, the words for a state never taken and those
for a tool that still shows `started` are `Tried`'s, as for every tool. It
needs none of the version's files, so it reads none.

| What | Request |
|---|---|
| the site's cloud id, with no key | `GET https://<site>/_edge/tenant_info` |
| a token, once for an apply, again after a 401 | `POST https://api.atlassian.com/oauth/token` |
| a state | `POST https://api.atlassian.com/jira/deployments/0.1/cloud/{cloudId}/bulk` with one deployment |

**It reads nothing back.** Jira's documentation says of this credential that
the tool "doesn't have any read access to Jira Cloud", and that it is for
sending alone. The interface has a read of one deployment, for an app that is
installed in the site, which timber is not. A second send changes nothing by
how a deployment is named
(`a-repository-turns-on-named-integrations-each-an-adapter-that-tells-a-tool-of-its-versions-and-deploys@2e9ed38abb8b`,
`timber-meets-each-system-through-an-adapter@9183dc3fa7eb`):

- `pipelineId`: `timber-` and the hash of the drive, the component and the
  channel. Its name is `<component> <channel>`.
- `environmentId`: the same of the drive, the component and the installation. <!-- boom: allow environment -->
  Its name is `<component>/<installation>`, and its type the installation's
  name where Jira has that type, or else `unmapped`.
- `deploymentSequenceNumber`: the move's number in the channel's chain, which
  the core puts in `Deploy.number`. It grows with each move, so Jira orders a
  move back after the version that it left, and a second apply of one move
  replaces the first's deployment.

Jira replaces a deployment of the same three only by a greater
`updateSequenceNumber`. That is the time in milliseconds, or one above the last
state's of this apply where that is greater. It is set once for a state and
kept for each try.

A `failed` that no `started` came before is not sent. Without a read timber
cannot tell a move that never ran from one that runs, and the second would be
shown as failed. The run says it once. An apply does not hold the answer at that
point: it reads the installation's recorded reports only after the target ran.

`Failed` holds the closed `Failure`. The deployment's `description` is its line,
and its `url` the address of the run, or the installation's where there is none.

An answer that rejects the deployment, and names all of its issues as unknown,
is final. The telling says so once through the binding's `says` and takes the
later states without a request. That is no failed try, so the minute of
`deploy-telling` does not apply. Any other rejection is a failed try with
Jira's words.

*Instead:* read, and go on where Jira refuses. By the documentation every apply
would make a request that is always refused, and a test would show a path that
no site takes.

*Instead:* the run's number or the time as the sequence number. A host has no
run, and a second apply of one move would make a second deployment.

### 9. The version before is told as inactive

After `succeeded`, `apply` finds the version that the deploy replaced and tells
`inactive` of it. It takes it from the installation's reports in the drive
store, read as an apply counts them (`acted_reports`, `newest_of`): the newest
counted one of the same channel, with this apply's own left out and none made
later. A report names what ran, so a version that the channel skipped, or whose
deploy failed, is no version before. The read comes after the deploy has
succeeded, so it holds up nothing, and it is made only where a program is told.

`DeployState::Inactive` holds a `Before`: the version, its index, its tag and
its issues. The telling that is open already is told it, with the same key and
the same minute. The issues are read by the function of decision 1. `TIMBER_FILES`
is not set: a tool needs no file of a version that runs no more, and its store
may hold it no longer.

A tool that does not take `inactive` is named by `Tools::untold`, as for any
state. Where the reports cannot be read, `Tools::before_unread` names each such
tool, so `Untold` keeps its form.

Only a tool with a program of the repository's own is told it. GitHub's telling
marks the older deployments inactive by itself (`github-deployments`), and Jira
has no such state. Each takes the state with no request and no line.

*Instead:* the move before in the channel's chain. That version may never have
run on the installation.

*Instead:* what the target answers as current before the apply. Many targets
hold no marker, and one changed by hand names what no tool was told of.

*Instead:* a second telling, opened for the version before. It would read the
key and the address again, and say again each line on what is left out.

### 10. Two interfaces, two sign-ins

| | Versions of a project | Deployments |
|---|---|---|
| Interface | the platform's REST API, version 3 | the Deployments API, version 0.1 |
| `credential` | `<email>:<API token>` | `<client id>:<client secret>` |
| Sign-in | basic, with each request | client credentials of OAuth 2.0, for a token of 15 minutes |
| Who makes it | the account that timber writes as, in its Atlassian account's settings | an administrator of the site: Settings, Marketplace apps, OAuth credentials, Create credentials, with an app name, a base URL and a logo |
| May do at least | browse and administer the project, and edit its issues; a token with scopes: `read:jira-work`, `write:jira-work`, `manage:jira-project` | the permission for deployments, and none for builds or development information |
| Ends | after a year at most, by a day that its maker sets | the documentation names no end |

Each can be asked with `site`, `project` and `credential`, the settings that
the accepted rule names. The cloud id that both addresses at
`api.atlassian.com` need is read from the site, with no key.

A token with no scopes works at the site. One with scopes, which Atlassian
recommends and which is the only kind of a service account, works at
`https://api.atlassian.com/ex/jira/{cloudId}` alone, and the site answers it
401. So the target asks the site first, and there after a 401. One more setting
would say what timber can find out. The scopes above are by the kind of act and
hold for each project that the account can reach, so an account that
administers one project alone is the narrower bound.

An OAuth credential of a service account, or of an app of the developer's
console, is not the one for deployments: Jira refuses it.

Read on 2026-12-25:
[versions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-project-versions/),
[deployments](https://developer.atlassian.com/cloud/jira/software/rest/api-group-deployments/),
[the sign-in of self-hosted tools](https://developer.atlassian.com/cloud/jira/software/integrate-jsw-cloud-with-onpremises-tools/),
[OAuth credentials](https://support.atlassian.com/jira-cloud-administration/docs/integrate-with-self-hosted-tools-using-oauth/),
[API tokens](https://support.atlassian.com/atlassian-account/docs/manage-api-tokens-for-your-atlassian-account/) and
[those of service accounts](https://support.atlassian.com/user-management/docs/manage-api-tokens-for-service-accounts/).
Both interfaces were read in the OpenAPI descriptions that Atlassian publishes.

### 11. How it is tested

Each requirement has a unit test over the stand-in or the core's fakes. One
test of the library's call for `timber apply` binds both adapters to one
stand-in and runs a release, a deploy, a second run and a move back. The binary
tier gets none, since the binary reaches Jira's own addresses alone. No test
asks a real site.

In the commands, only `commands/apply.rs` changes, by the line of the note.
`render.rs` stays as it is.

## What only a person can try

It needs a Jira Cloud site, a project `SHOP` with the issue `SHOP-1`, a version
of the component `cli` whose commit names `SHOP-1`, an installation `site/production` with an
`address`, the settings that the proposal shows, and the two credentials in the
places of `cli/jira` and `site/production`, which `timber init` asks for.

| Command | What Jira then shows |
|---|---|
| `timber apply jira --component cli` | the version `cli-v…` released, and it as a fix version of `SHOP-1` |
| the same again | nothing new, and the run applies nothing |
| `timber apply production --component site` | one deployment on `SHOP-1`, first in progress and then successful |
| `timber promote` of `cli` to the version before, and the first command again | the newer version unreleased |

It shows what no stand-in can: that Jira takes both credentials with no more
rights than decision 10 names, and shows a deployment whose address is on
another host than the credential's base URL.

## Risks / Trade-offs

- [No test asks Jira itself] → A refusal is told by the request's name and its
  status, so a difference shows at the first real run, which changes no deploy.
  The heading above says what to try.
- [A machine whose clock is behind the one that deployed the same move before
  sends a lower number, and Jira keeps the older state] → It ends with the next
  move, whose deployment is another. Nothing that runs depends on it.
- [An API token expires within a year] → The apply names the credential, 401 and
  that a token expires. The guide says it too.
- [`jira_version` needs an account that may administer the project, since Jira
  asks that of whoever makes a version] → The guide says to use an account of its
  own that administers that project alone.
- [A project whose issues have no field for fix versions refuses the edit] →
  The apply fails with Jira's words, before the version is released.
- [A channel that skips a version never ties the issues of the skipped one,
  since a version's commits begin at the last release] → The accepted rule ties a
  version to its own commits.
- [Two repositories with one tag, `v1.2.0`, collide in one project] → The apply
  is refused naming the other. A component's `prefix` makes the names differ.
- [A person who deletes timber's line from a version] → The next apply of that
  version takes it over again. A move back leaves it released.
- [A version with many issues sends two requests for each] → Each has its own
  end of 30 seconds, and an apply that Jira cuts off with 429 is gone on with
  by the next.

## Migration Plan

Nothing changes for a repository that does not name `jira`. One that does adds
its two credentials to the place of each installation, writes the table, and
runs `timber init actions --force` where a job runs its applies. To go back it
sets `on = false`: what Jira holds stays as it is.
