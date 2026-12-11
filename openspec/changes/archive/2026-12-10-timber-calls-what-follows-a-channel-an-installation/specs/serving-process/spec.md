## MODIFIED Requirements

### Requirement: The root answers every repository it knows together

The process SHALL answer `GET /status.json` with every repository the
host's file names, ordered by owner and name, each as the core's row of
its status answer in its checkout, computed anew on the request, and
`GET /` with a page rendering those rows: each repository linked to its
own page, every channel's head, and the installations' four counts or
the answer given in their place (132). The root SHALL write nothing but
the host's copy each status writes, and ask no signer or target (60).

#### Scenario: Two repositories together

- **WHEN** two checkouts of two repositories have each named theirs, and `/status.json` and `/` are asked
- **THEN** the JSON holds two rows, each equal to the core's row of that repository's status but for the moment asked, and the page names both repositories, every channel's head and each row's four counts

#### Scenario: One checkout gone

- **WHEN** one of two named repositories' checkouts has been removed
- **THEN** its row is unreadable naming the path, and the other row is shown

#### Scenario: Nothing named yet

- **WHEN** the host's file is absent and `/status.json` is asked
- **THEN** the answer is an empty list of repositories, status 200

## REMOVED Requirements

### Requirement: A repository's page and its JSON are its status answer

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "A repository's page and its JSON are its whole status answer".

### Requirement: A repository's page shows its environments

**Reason**: What follows a channel is an installation (`installation`).

**Migration**: the requirement "A repository's page shows its installations".

## ADDED Requirements

### Requirement: A repository's page and its JSON are its whole status answer

The process SHALL answer `GET /<owner>/<name>/status.json` with the
status answer the core gives in the named checkout, as `timber
status --json` prints it there, and `GET /<owner>/<name>/status` with a
page rendering that answer whole, as "A repository's page shows its
channels and its record" and "A repository's page shows its
installations" say (57, 132). A path the process does not answer SHALL
be 404, and a method other than `GET` 405.

#### Scenario: The page and the JSON agree

- **WHEN** the page and the JSON of one named repository are asked
- **THEN** the JSON is the status answer in that checkout, and the page names every channel, version and promotion the JSON names, and every installation with its state

#### Scenario: A promotion after the page was read

- **WHEN** a channel is promoted after the page was asked, and the page is asked again
- **THEN** the second page shows the new version, with no restart and no timer between

#### Scenario: The changelog beside the channel

- **WHEN** a channel was promoted to two versions and the repository's page is asked
- **THEN** beneath each promotion the page shows who asked and the notes of the version it moved to, escaped, the same text the JSON carries; and a version whose notes are unreadable shows the unreadable answer with the source's words in their place

#### Scenario: The notes of what this host published

- **WHEN** this host published a version and the repository's page is asked
- **THEN** the page shows that version's notes beneath its row in the record, the same text the JSON carries

#### Scenario: The notes between beside an installation that is behind

- **WHEN** an installation runs 0.2.0 and its channel is at 0.4.0, and the repository's page is asked
- **THEN** beneath the installation the page shows 0.3.0 and 0.4.0 with their notes, escaped, the same text the JSON carries, and the page holds no script

### Requirement: A repository's page shows its installations

A repository's page SHALL show the installations' four counts and every
installation with its state, what it should run, what it runs and when
it converged, what it waits on, and beside one that is behind the notes
of every version between beneath it (98, 132, 134).

#### Scenario: Every installation on the page

- **WHEN** a repository's status answers one installation running what it should and one waiting on a person, and its page is asked
- **THEN** the page shows the four counts, and each installation with its state, what it should run, what it runs and when it converged, and what the waiting one waits on
