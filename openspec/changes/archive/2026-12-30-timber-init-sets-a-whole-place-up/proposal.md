# Proposal

## Why

`timber init` checks each installation's place, asks for its keys and puts
its sign-in where the deploy runs. It makes neither the place, nor a
provider's key, nor the sign-in. So a new site needs commands and a page
outside timber before its first deploy. The person, 2026-12-30: "We should be
using a command from Timber to initialize the secret spec, right? We never did
that. That should be a feature of Timber that we should be using. This doesn't
exist yet".

One `timber init` shall go from nothing to a place that holds all its keys:
one sign-in in the browser, no second run, and nothing pasted where the
provider can make the key.

## What Changes

- timber ships a new kind of adapter, one that makes a place for keys and a
  sign-in that reads that place alone. 1Password is the first. The address in
  `[secrets]` picks it.
- timber's definition of a target's adapter can say, for a key, what the key
  must be allowed, the provider's page with that filled in, and the programs
  that sign in, make the key and sign out. `cloudflare_workers` is the first.
- `timber init` first lists all that it is about to make, each with its
  account, and makes it once a person agrees. A key can still be pasted. A
  key is proven at its provider before timber keeps it.
- For what it cannot make, `timber init` asks, and says which key or sign-in,
  for which installation, what it must be allowed and where it comes from.
- timber marks each place that it makes with the repository's name, and makes
  a sign-in only for a place with that mark.
- Only a definition that timber ships makes a thing. One of a host or a
  repository may say what a key must be allowed and the page that makes it, and
  is unreadable where it names what makes or runs a thing.
- `timber init` takes a place's sign-in from standard input, for a place whose
  provider has no definition and a run with no terminal.
- `timber init --key` says that it registers no key of the computer's on a
  host that is attached to an account, and why. It said nothing there.
- **Fix**: on a computer with no sign-in to GitHub, a policy with no
  installation that GitHub Actions runs ends whole. Today `timber init` reads
  GitHub's places for one to remove, cannot, and exits as unreadable.

### Out of scope

- A definition of a second store of keys, or of a second provider's key. Each
  is a definition of its own, and until one stands `timber init` asks as today.
- Renewing or removing a key or a sign-in that stands. No planned change
  holds it yet.
- A deploy that opens its place by a signed identity, with no sign-in kept
  (`a-signed-identity-replaces-a-stored-token-where-the-store-trusts-it`).

## Capabilities

### New Capabilities

- `installation-making`: how `timber init` makes what an installation lacks,
  its place, its keys and its place's sign-in, by a definition that timber
  ships and once a person agrees.
- `onepassword-adapter`: timber's own definition that makes a vault and a
  service account that reads that vault alone.

### Modified Capabilities

- `installation-setup`: a missing place, key or sign-in is made where a
  definition can make it, and asked for with what it must be allowed where
  none can; GitHub unread stops no setup that needs nothing of it.
- `adapter-definitions`: the keys by which a definition of timber's own makes
  a place, a key and a sign-in, and the three that any definition may name.
- `cloudflare-workers-adapter`: how its key is made, and what it is allowed.
- `command-line`: the sign-in from standard input, and what `timber init`
  prints before and after it makes a thing.
- `trust-domain`: the line on an attached host.

## Impact

- `timber-verify`: the policy's key lists and its reader's refusal.
- `timber-command`: the definition's reader, two shipped definitions,
  `commands/init/setup.rs`, `profiles/setup/`, `profiles/run.rs` and
  `commands/init/domain.rs`.
- The site's guide to self-hosting and timber's setup skill.
- No signed or stored form changes, so the published schemas stay as they are.
- On a computer that makes a key at Cloudflare: `npm`, which runs Cloudflare's
  `cf`. On one that makes a vault: 1Password's `op`, with its desktop app.
