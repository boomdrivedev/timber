# Spec Delta

## ADDED Requirements

### Requirement: The reference page lists each kind of error and each exit code

The site SHALL hold the page `/reference/errors/`, titled `Errors and exit
codes`, which its sidebar lists. It SHALL show an error as `--json` prints
it, say what each member holds, and list each word of `kind` with what it
means and its exit code, then every exit code: 0, 1, 2, 3 and 4
(`every-tool-prints-an-error-in-one-json-form`). It SHALL say that a reader
passes over a member that it does not know.

#### Scenario: The built page

- **WHEN** `site:test` reads the page that `site:build` wrote at `/reference/errors/`
- **THEN** its tables hold a row for each of `absent` with 4, `refused` with 1 and `unreadable` with 3, and a row for each of the codes 0, 1, 2, 3 and 4

#### Scenario: A page that lacks a kind

- **WHEN** `site:test` runs its check on a reference page whose tables hold no `unreadable`
- **THEN** the check finds a fault of the kind `errors`, naming the page and `unreadable`
