# Proposal

## Why

A registry can name a largest part of a few bytes or a few kilobytes, and timber
then sends one file in thousands of requests. The accepted rule is that timber
refuses a part under 1 MiB
(`timber-sends-a-file-over-64-mib-to-a-registry-in-parts@6059436e780c`). The
rest of that rule is in the tree already: one request for a file, and parts only
where the registry's answer names a largest part that the file exceeds.

## What Changes

- Where the answer to an opened upload, a declined mount's among them, names a
  largest part under 1 MiB and the file exceeds it, timber refuses the file and
  sends none of its bytes. The refusal names the registry, its largest part and
  the file, by its digest and its size.
- A file that such a largest part holds goes in one request, as today.
- A largest part of 1 MiB or more, and a registry that names none, work as
  today.
- The page on stores says which registry is refused a large file.

## Out of scope

- A registry that names no limit and refuses a large body: timber passes on its
  refusal, as today. No later change waits for this, since the rule leaves it
  so.
- The parts that the cloud's own registry names, which its own repository sets.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `registry-store`: a file that exceeds a largest part of less than 1 MiB is
  refused, and the requirement on parts holds from 1 MiB up.

## Impact

- `crates/timber-command/src/profiles/store/registry/`: `parts.rs`, and
  `upload_to` and its tests in `mod.rs`.
- `site/src/content/docs/guides/integrations/stores.mdx`.
- No new dependency, setting, command or record.
