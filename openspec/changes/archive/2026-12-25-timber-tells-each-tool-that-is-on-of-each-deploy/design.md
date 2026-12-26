# Design

## Context

- `timber apply` is one process on any machine: a job of GitHub Actions, a
  kind's host or a person's terminal. The core's `apply` makes each step
  through the binding's seams and knows no tool by name, but for the token
  that a GitHub job gives.
- `[integrations]` is read in `timber-verify` into installations, one for
  each release table. A definition of an integration holds `release` and
  `runs`. timber's own is `integrations.toml`.
- A definition's runs go through `profiles/run.rs`, whose `Tool` waits for a
  program with no limit.
- `publish` pushes each version's tag to the repository, so a deployment on
  GitHub can name it.

## Goals / Non-Goals

**Goals:**

- One path tells every tool, whether a program or timber's own code.
- A tool that is down, slow or refusing cannot change what is deployed, the
  answer, the exit or the report.

**Non-Goals:**

- A queue, or a second telling from another run.
- A read of what a tool holds to decide anything.

## The file

```toml
# .config/timber.toml
[integrations.github]
deployments = true                        # each installation
credential  = "GITHUB_DEPLOYS"            # read where no GitHub job runs the deploy

[integrations.tracker]
deployments = { only = ["site/production"] }
credential  = "TRACKER"

[adapters.tracker.tells.deployment]
program     = ["tracker", "deploys", "add"]
credentials = "value"
credential  = "TRACKER_TOKEN"             # the variable that holds the key
```

A deploy of `site/production` then runs `tracker deploys add` twice, first
with `TIMBER_STATE=started` and then with `succeeded` or `failed`.

```mermaid
sequenceDiagram
  participant A as timber apply
  participant T as each tool that is told
  participant I as the installation
  A->>A: judge the version, read the apply's keys
  A->>T: started
  A->>I: deploy
  A->>A: read what runs, sign and record the report
  A->>T: succeeded, with the address
  Note over A,T: a refusal or a failure on the way: failed, with why
```

## Decisions

### 1. The policy works out who is told

The policy seam answers, for a revision, each integration that is on and
names deploys: its name, its adapter, its `credential`, the repository's own
definition of the tell where there is one, and the installations it is told
of. The reader leaves releases out of `true` and refuses one in `only`. The
core compares names and reads no `[integrations]`
(`the-core-names-no-channel-and-only-the-policy-profile-reads-the-policy`).
`WorkflowPolicy` and the core's `Stated` carry the same list, so
`timber check`, `timber init` and `timber init actions` see it too.

- Not taken: a list of tools on each `DeclaredInstallation`. Each tool's
  credential and definition would be repeated for each installation.

### 2. One interface of the binding tells

`Seams` gains `tools: Box<dyn Tools>`, beside `adapters`:

- `Tools::open(tool, deploy, key)` answers one `Telling` for one tool and
  one apply. `key` is a function that reads the tool's key, and the binding
  calls it once it knows that it tells this tool of this deploy. So an
  installation that GitHub does not show is named for its address, and no
  place is read for a key that nothing uses.
- `Telling::tell(state)` tells it one state: started, succeeded, or failed
  with why. It returns once the tool took it, or with the last answer when
  the minute is over.
- `Tools::untold(..)` is handed what a tool never took, which the command
  prints and the fakes record.

`Deploy` holds the installation, its channel, its address and the verified
version. The binding adds the drive and the run's address, which it knows
and the core does not. A `Telling` lives for the apply, so GitHub's code
keeps the number of the deployment it made.

- Not taken: a member of `Applied` for what was not told. A refused apply
  answers no `Applied`, so the words would need a second way out. One line on
  standard error serves both, and standard output keeps one JSON document.

### 3. Where an apply tells

Nothing is told until the head's move and its version are judged: before
that, the name of the version is only a claim. From there on:

| What the apply does | What each tool is told |
|---|---|
| hands the version to the target | `started`, just before |
| signs and records its report, whether or not the store then takes the attach | `succeeded` |
| refuses or fails, or records no report of what it deployed | `failed`, with a line of timber's own: the step and how it ended |
| finds the version running, its report recorded, attached now or before | nothing: no deploy was made |
| finds the version running and records the report that was missing | `succeeded`, which corrects an earlier `failed` |
| finds the version running, and no report of it can be recorded | nothing: no deploy was made |

Why a deploy failed is a type, `Failure`, and no text: the installation and
either the step with its end or no recorded report. Nothing makes one from
words, so a new kind of target cannot bring any in.

| The step | How it ended |
|---|---|
| the read of the version's store, the read of the target's settings, the check of the channel's version, the read of the deploy's keys, the check of the version's files, the target's apply | ended with exit code N; was ended at its limit of N seconds; was refused; found something missing; did not finish |
| after the target's apply, where no report is recorded | the deploy ended with no recorded report |

A report counts once the drive store holds it
(`timber-records-a-report-before-it-attaches-it@138b591e69d1`), and the
version runs, so a refused attach is no failed deploy. It stays in the
apply's own answer, with the store's words, and the next apply attaches the
report.

A failed run's exit code comes beside its words in `Unreadable`, in a field
that no written form holds, so the apply's answer keeps its form. No target's
run has a time limit today, and the list has its line for the first that
does.

The reason is that the answer carries what a program said. It can say its key
plain, in base64 or in a form that no reader knows, and GitHub shows the
line to everyone who can read the repository. timber's own words cannot hold
it, nor a control character
(`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`). The program's
words stay in the output of the run, where `TIMBER_RUN` and GitHub's log
address lead.

The steps after the judging, the read of the version's store the first, are a
function of their own, so one place sees each way that they end. The drive
store is let go before each telling, as before the target's apply
(`a-tool-holds-no-store-or-connection-while-it-waits-on-a-person`).

### 4. The key is a second reading

The core reads the tool's key through the same `place::checked` and
`Credentials::read` as the apply's, into a `Given` of its own. The report
takes its fingerprints from the apply's `Given` alone, so the tool's key
cannot reach it. Each thing that can lack is the tool's own untold line: no
`credential` in the table, no `[secrets]`, an address that is not the one
kept, a key that the place does not hold.

Where `github-actions` runs the deploy and the adapter is timber's own
`github`, the key is `TIMBER_GITHUB_TOKEN`, the job's own token, whatever
`credential` the table names. So one table serves a job and a host.

### 5. A minute for each state, and the child ends with it

Each `tell` has one minute in all: a try, then further tries after waits of
1, 2, 4, 8 and 16 seconds. `Tool` gains a run with a deadline. It starts the
child in a process group of its own, writes its output to files, and ends
the whole group at the deadline, so neither a hung program nor a child it
left holds the apply. The limit and the waits are handed in, so a test
spends no real minute.

The tools are told one after another. A program's tool can take two minutes
for a state, one for the version's files (decision 6) and one of its own, and
GitHub one, since it is told with no files. So the bound is for each tool: two
tools with a program hold an apply for four minutes at most for one state.
The key is read once, before the first state, as the apply's own keys are,
and has the limits of its place.

A state that was not taken does not stop the next: `succeeded` is still
tried after a `started` that failed. No state comes after `succeeded` or
`failed`, so where a tool took `started` and not the end, its line adds that
it still shows the deploy as started. GitHub's code leaves that out where it
had set the end already and only an earlier entry was not marked.

A tool's last words can say its key. The whole of the key is taken out of
them, and each of its lines of eight characters or more, since a private key
has several and a program can print one. A line of seven characters or fewer
can hold the end of a key, as the last line of a private key in base64 does,
and it stays. A text so short is found in common words, and those would go
with it, so the line would no longer say what went wrong. What it shows of the
key is too little to use. Another form of the key, such as base64, is not looked for: timber
has no list of the forms, and the page says that a program must not print it.

- Not taken: telling in the background while the deploy runs. The states
  could reach a tool out of order, and a job could end before the last one.
- Not taken: the tools told side by side. Each would need a thread and its own
  hold of the binding, and the lines of the run would mix. An apply has few
  tools, and one that is up takes a moment.
- Not taken: ending at once on an answer such as 403. Each tool words a
  refusal its own way, and the rule is one minute.

### 6. A program is a list of strings with no placeholders

The program's news comes in variables, so its arguments are given as
written, `{{` among them. It runs with no shell, in the checkout, with no
terminal. The variables are built where an apply's are, so `TIMBER_*` of the
host never reaches it, and `TIMBER_ADDRESS`, `TIMBER_RUN` and `TIMBER_WHY`
are unset where there is none.

The version's files are read by a step of its own before the tool's minute,
with a minute and the waits of its own, so a slow store costs the tool none of
its time. They are the same for each state, so files that were read are kept
for the `Telling`, and a state reads them again only where none before it had
them.

The end is given to the store. The opener of a version's store takes the time
that is left, and each request to a registry, each run of a Docker credential
helper and each file of a layout is held to it:

| What reads | How it is ended |
|---|---|
| a request to the registry, its token's among them | the client's own timeout over the whole request, its answer read whole |
| a credential helper | its process group is ended; its output is read from pipes, since it is a secret |
| a file of a layout | read in parts, and given up between two |

The client looks the credential up itself where it has an end, and asks
`docker_credential` where it has none. Both read one file, `config.json` under
`DOCKER_CONFIG`, or under `.docker` of `HOME` where that is not set or is
empty, as Docker does. Both read it alike: one that the crate cannot read, as
an entry that gives a member twice, is unreadable under an end too, and no
helper is run for it. The file is read once, and either lookup is handed its
text.
A helper that fails is named with nothing that it printed, under either
lookup, since what it printed can be the registry's secret, which no reader
of the words could take out.

What a registry, a realm or GitHub's API answered becomes words in one
function, for a refusal and for a 200 alike. Where the answer holds the
credential that the request was sent with, none of its text is shown: the words
are its status, and that it repeats the credential. It holds it where its body
does as written, or a string or a member's name of its JSON does once the
escapes are read, in each form that was sent. The body is private to the
client, so a reader takes a type from the answer, and the compiler finds each
one. A realm that answers 200 with no token that timber can use is told in one
way, by its status and that it holds no token, whatever its body is: what it
answered can be a token, and the parser's words quote what they read.

An address that is asked, timber's own or one that a header gives, is a type of
its own in the registry's client, with no text that any other code can read.
The client names it by its scheme, host, port and path, and leaves the path out
where that holds a credential that it has sent, as it is or percent-encoded. A
seam's answer takes any text for the thing that it names, so the compiler
cannot hold a caller to the client's name there. It can hold the address back:
no other code can put one into an answer. The headers are read in the client
alone too, and the words of its HTTP library that quote an address are written
again. The address is asked as it was given.

The credential's check holds back words and refuses no read. A page of tags always holds the
repository's name, so a short password can be in it by chance, and `timber
prune` needs the listing. Each entry of a page that was read is listed, by its
tag, which is a value and no words. An entry that is absent or unreadable is
told in its own words, and without its tag only where the tag itself holds the
credential, its kind kept.

- Not taken: the credential replaced inside the answer's text. Each spelling of
  it needs a case of its own, and a short password leaves a text that no one
  can read.

So the read runs in timber's own thread and is over when its minute is, and
the command leaves no thread and no process behind. Every other command opens
its stores with no end, as before. A disk that hangs inside one read of the
system is ended by nothing, whichever way were taken.

- Not taken: the read left on a thread that no one waits for. It bounds any
  store, but a credential helper that hangs would outlive the command, and the
  next state's read would run beside the first.

`timber-verify` holds the table to its form, so a wrong one makes the policy
unreadable in every reader.

### 7. GitHub's tell is code over runs of `gh`

timber's definition `github_deployment.toml` names each run by its role, as
`github_release.toml` does, with the same `drop` and `GH_CONFIG_DIR`:

| Role | What it asks |
|---|---|
| `records` | GraphQL: the newest 100 deployments of one GitHub environment, with number, state, tag and payload <!-- boom: allow environment --> |
| `create` | `POST repos/{{repository}}/deployments`, its body from a file |
| `status` | `POST repos/{{repository}}/deployments/{{number}}/statuses`, its body from a file |

- `started` creates the deployment and sets `in_progress`.
- `succeeded` and `failed` set the status of the deployment this apply made.
  With none, `failed` makes one, so an active entry of the same version is
  never marked failed by a run that deployed nothing. `succeeded` takes the
  newest entry of the same version, or makes one.
- After `succeeded`, each other entry whose payload names the same drive,
  component, installation and channel, and that is neither inactive nor
  failed, is marked `inactive`.
- `auto_inactive` is false on each status, since GitHub's own marking looks
  at the GitHub environment alone and skips production. <!-- boom: allow environment -->
- A later try of `started` first looks for an entry of this version with no
  status, so an answer lost on the way leaves no second entry.
- A status's description holds 140 characters, GitHub's limit.

- Not taken: the REST list. It gives no state, so each entry would need a
  second call.

### 8. An address that anyone can open is judged by its host

GitHub's code skips an installation with no address, and one whose host is
an IP address outside the public ranges, has a single label, or ends in
`localhost`, `local`, `internal`, `test` or `home.arpa`. It does so before it
asks for its key. It asks no server:
an address may not answer until the first deploy is done. The run's output
says that the installation was skipped and why. A program is told of each
installation, with `TIMBER_ADDRESS` unset where it has none.

### 9. The run's address

In GitHub Actions it is
`$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID`.
Elsewhere there is none.

## Risks / Trade-offs

- [A tool that is down adds up to two minutes to a deploy, one for each state,
  for each such tool] → The line on standard error names the tool, and `on = false` turns
  it off.
- [A store that answers nothing adds one minute at each state, for each tool
  that a program tells] → The line on standard error says that the version's
  files were not read, and the tool's own minute is not begun.
- [A run that is killed leaves `in_progress` on GitHub] → The next deploy of
  that installation and channel marks it inactive.
- [An address behind a sign-in passes the check of its host] → The policy's
  writer leaves that installation out with `only`. The page says so.
- [A token without the Deployments permission fails each time] → GitHub's
  own words are printed. The page names the permission.
- [A program may be run again after a try that did reach the tool] → The page
  says that a program must stand being run twice with the same variables.

## Migration Plan

Nothing changes until a repository writes `deployments`. A repository that
turns GitHub on runs `timber init actions --force` in the same change, which
adds `TIMBER_GITHUB_TOKEN` to the job. Without it the deploy goes on, and the
run says that GitHub was not told. An older timber refuses `deployments` by
name, so the key lands once the timber that runs reads it.
