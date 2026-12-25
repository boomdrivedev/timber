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
`timber-meets-each-system-through-an-adapter@bf91dc200fd8`,
`timber-gets-each-credential-through-secretspec@0b5dbea34b20`,
`a-repository-names-once-where-its-deploys-keys-are`,
`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b` and
`a-forges-entry-of-a-deploy-decides-nothing`.

## Goals / Non-Goals

**Goals:**

- One reading of a version's issues, which every target and tool is handed.
- One client for Jira, which both adapters use and one stand-in answers.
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
minute for the telling. It knows the two hosts and no other address. In a test
build it can be made over a stand-in, which it asks at
`<base>/<host>/<path>`, so one loopback plays the site and
`api.atlassian.com`, and a test sees which host was sent which key.

An answer other than the one expected is told by the request's own name, such
as `the version cli-v1.2.0`, the status, and the words of `errorMessages`,
`errors` or `message` on one line. The credential, each side of it, its
base64 form and the token are taken out. An answer that holds one of them in
another way is told by its status alone.

The stand-in, `profiles/jira/stand_in.rs`, holds projects, versions, issues,
properties and deployments in memory. It answers as Atlassian's published
descriptions of the two interfaces say, refuses a request with a field they do
not name, and can fail the nth request, lose an answer, or answer a deployment
late.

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
component, the installation, `index`, `version`, `at`, `sent`, `unknown` (the
keys that Jira does not hold), and `applying`.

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

| What | Request |
|---|---|
| the site's cloud id, with no key | `GET https://<site>/_edge/tenant_info` |
| a token, once for an apply, again after a 401 | `POST https://api.atlassian.com/oauth/token` |
| the deployment held | `GET` by its three numbers below, under `/jira/deployments/0.1/cloud/{cloudId}` |
| a state | `POST …/bulk` with one deployment |

A deployment is known by three values:

- `pipelineId`: `timber-` and the hash of the drive, the component and the
  channel. Its name is `<component> <channel>`.
- `environmentId`: the same of the drive, the component and the installation. <!-- boom: allow environment -->
  Its name is `<component>/<installation>`, and its type the installation's
  name where Jira has that type, or else `unmapped`.
- `deploymentSequenceNumber`: the move's number in the channel's chain, which
  the core puts in `Deploy.number`. It grows with each move, so Jira orders a
  move back after the version that it left, and a second apply of one move
  finds the first's deployment.

`updateSequenceNumber` is the time in milliseconds, or one above what Jira
holds or this apply sent, where that is greater. Jira takes a deployment first
and shows it later, so a read may miss the state that this apply sent. The
telling therefore keeps what Jira accepted, and compares with both.

`failed` with no `started` leaves a deployment that Jira holds as successful:
the version runs still.

An answer that rejects the deployment, and names all of its issues as unknown,
is final. The telling says so once through the binding's `says` and takes the
later states without a request. That is no failed try, so the minute of
`deploy-telling` does not apply. Any other rejection is a failed try with
Jira's words.

*Instead:* the run's number or the time as the sequence number. A host has no
run, and a second apply of one move would make a second deployment.

### 9. The credentials

One entry of the place for each, `<id>:<secret>`, as the claim says. The two
are not one: the interface for versions takes a person's or a service
account's API token, and the one for deploys an OAuth credential of the site,
made under its settings for apps. Both are split at the first `:`.

### 10. How it is tested

Each requirement has a unit test over the stand-in or the core's fakes. One
test of the library's call for `timber apply` binds both adapters to one
stand-in and runs a release, a deploy, a second run and a move back. The binary
tier gets none, since the binary reaches Jira's own addresses alone.

## Risks / Trade-offs

- [The stand-in is made from Atlassian's published descriptions, and no test
  asks Jira itself] → The words of a refusal name the request and its status,
  so a difference shows at the first real run, which changes no deploy. The
  guide names this. A live check is out of scope in the proposal.
- [The published description lets an OAuth credential read deployments, by the
  scope `read:deployment-info:jira`. An administrator may make one without it]
  → The read answers 403, the run names it, and the guide says which
  permissions to give.
- [`jira_version` needs an account that may administer the project, since Jira
  asks that of whoever makes a version] → The guide says to use a service
  account that administers that project alone.
- [A project whose issues have no field for fix versions refuses the edit] →
  The apply fails with Jira's words, before the version is released.
- [A channel that skips a version never ties the issues of the skipped one,
  since a version's commits begin at the last release] → That is what the
  brief and the claim say. The deploys of a later version name its own issues.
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
