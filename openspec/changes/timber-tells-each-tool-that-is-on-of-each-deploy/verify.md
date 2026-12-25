# Verification

The work holds at `7abf3f380`, and nothing is open. The code of the whole
change was read against each requirement of its thirteen specs, with the
closest reading for what changed since `10e3f6a07`.

## The checks

- `sluice exec bolt/timber-tells-other-tools-of-its-versions-and-deploys`, run
  once with no command: exit 0, 28 tasks passed, 23 of them replayed from an
  earlier pass on the same inputs. Among those replayed are each crate's tests
  and lint.
- The binary tier and the live test on GitHub were not run for this report.
  They are no part of those checks. `tasks.md` ticks the binary tier's runs,
  and holds the live test to compiling alone.

## OpenSpec

- `openspec instructions apply --json`: 67 of 67 tasks, `all_done`.
- `openspec validate --strict`: the change is valid.

## What changed since the last report

- **A cache listing is read whatever its page holds of the password.**
  `cache_entries` lists each entry of a page that it read. Only an entry whose
  own tag holds the credential is told without the tag, and it stays absent or
  unreadable as it was. The tests take the passwords `another`, `site` and
  `held-secret` over one page.
- **A realm with no usable token is told in one way**, by its status and that
  the answer holds no token, with no word of the parser. The test takes seven
  bodies.
- **An address is named by its scheme, host, port and path.** `Address` keeps
  its text private to the registry's client, which names it, with no path where
  that holds a credential that was sent. The headers are read in the client
  alone. Of the errors of the HTTP library, the ones that quote an address are
  written again. The tests take a `Link`, the `Location` of an upload and of a
  declined mount, and a realm, each asked as it was given.

## The requirements

| Spec | Where it is met |
|---|---|
| `deploy-telling` | `timber-core`'s `telling.rs` and `apply.rs`, `timber-seams`' `tool.rs` and `timber-command`'s `profiles/tools/`, with the tests `apply::tells_`, `tries_`, `files_`, `program_` and `untold_` |
| `github-deployments` | `profiles/tools/github/`, with the tests `deployment_`, `address_` and `gh::tests::` |
| `integrations`, `adapter-definitions`, `policy-file` | `timber-verify`'s `policy/integrations.rs`, `tell.rs` and `keys.rs`, with a wrong file and its snapshot for the refusals, and the reader of a target's definition, which refuses `tells` |
| `registry-store` | `profiles/store/registry/`, with one table of tests over each read |
| `actions-workflow`, `installation-setup` | `timber-core`'s `actions.rs` and `setup.rs`, with the tests `actions::tells_` and `setup::tells_` |
| `command-line`, `installation-apply` | `commands/apply.rs`, with the tests `untold_`, which hold the answer and the exit to those of an apply with no tool |
| `seam-contracts`, `seam-fakes`, `conformance-suite` | `Policy::tools_told`, `Tools` and `Telling`, the fakes of each, and the groups for the policy and for apply |

The site and the plugin say the same as the specs.
