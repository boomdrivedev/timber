# timber for herdr

timber beside your agents in [herdr](https://herdr.dev): a pane of every
repository this host knows, each channel's version and the installations,
and one repository whole.

```sh
herdr plugin install boomdrivedev/timber/plugins/herdr
```

Needs herdr 0.9.3 or later, on Linux or macOS, with a `timber` that has
`serve` on `PATH`, and `curl` and `jq`. It reads everything from the
host's one serving process at `http://127.0.0.1:7420`, the address no
setting moves. It never publishes, promotes or names a repository.

## What the pane shows

The `status` action opens the pane as a split beside the pane you are in,
where it stays while your agents run.

- **Every repository the host knows**, one row each, in the order the
  process gives them, from `/status.json`: every channel's component, name
  and the version it is at or that it is empty, and how many of the
  repository's installations run what they should, are behind, wait on a
  person or cannot be read. Where the installations cannot be read, they
  say so in timber's words, never as zeros. A repository appears once a
  timber command run in a checkout of it names it, as
  `timber status --page` does.
- **One repository whole**, on opening its row, from
  `/<owner>/<name>/status.json`, which is what `timber status --json`
  prints in its checkout: the branch and the landed revision its policy
  was read at, each channel with its version or that it is empty and the
  chain of promotions that put it there, newest first, with the version
  each moved from, who asked, when, and the claim; then the drive the
  answer was read from, its store, and the store's sync: no backend, or
  whether it is connected, how many events wait to go, and the cloud's
  refusal of a push or of the token, in the cloud's words; then the
  installations' counts and every installation with its state, what it runs and since
  when or why that cannot be read, what it should run, what it waits on,
  and beside one that is behind the notes of every version between; then
  what this host published.

An error leads with its own word wherever it stands, `absent`, `refused` or
`unreadable`, then shows its message as the command line prints it, with the
source's own words unchanged. Beneath it, each command that helps stands on
a line after `next: `; the pane runs none of them. An error of a kind that
the pane does not know says so and shows its message. Digests and revisions are shown short outside a
message; the JSON holds them whole. The pane renders what the process answers and works out nothing
of its own: it counts nothing and reads no store, drive store, policy or git.

It asks again every five seconds while it is open. The keys:

| key | does |
|---|---|
| ↑ ↓ or `k` `j` | move the cursor over the rows |
| Enter, or a row's number `1` to `9` | open that repository |
| `b` or Backspace | go back to every repository |
| `r` | ask again now |
| Page Up, Page Down | scroll a frame taller than the pane; ↑ ↓ scroll one repository |
| `q` or Escape | close the pane |

## Starting the process

Where nothing answers at the address, the pane starts `timber serve`
once, as any timber command that needs it does: detached from the
pane's terminal, its working directory the plugin's state directory and
never a checkout. It waits up to five seconds for it to answer. If it
never does, the pane says so and starts no second one. Where something
other than timber answers there, the pane shows what answered and
starts nothing. Two panes that start one at once find the same process:
timber's own lock keeps a host to one.

## A key for it

The plugin changes none of herdr's config. Add a key to herdr's
`config.toml`:

```toml
[[keys.command]]
key = "prefix+t"
type = "plugin_action"
command = "agentplot.timber.status"
description = "timber: every repository on this host"
```

## Its checks

The moon project `plugin-herdr`: `manifest` reads `herdr-plugin.toml` as
herdr does; `test-sh` and `test-dash` run the scripts under sh and dash
against stand-in `curl`, `timber`, `herdr` and `git`, rendering the
documents the `cli` crate's `herdr_documents` test makes from the binary
and comparing each frame with the one committed in `tests/docs/frames`.
`TIMBER_HERDR_FRAMES=write sh tests/run.sh` writes those frames again.
