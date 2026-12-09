## ADDED Requirements

### Requirement: Publish prints each version's link

`timber publish` SHALL print, beneath each version's line and before its
artifacts, one line naming the version's link by its signer and its
envelope's digest; and with `--json`, the core's answer, each version's
link as its member `link` (19, 57, 144).

#### Scenario: The link's line

- **WHEN** `timber publish` offers `0.2.0`, whose link the host `main` signed
- **THEN** the line beneath `0.2.0`'s names the link, `main` and the link's envelope digest, and `--json` holds the link as `link`, value for value

#### Scenario: The link in the built binary's answer

- **WHEN** the built binary publishes a landed revision with `--json`
- **THEN** the version's `link` names the kind `link`, the host's signer, an envelope digest and the index's digest, and the claims the store holds beside the index include an envelope of that digest
