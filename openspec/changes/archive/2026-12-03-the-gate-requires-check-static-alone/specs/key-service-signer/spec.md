## MODIFIED Requirements

### Requirement: The signer group passes against a stand-in and against a real key

The profile SHALL pass the conformance suite's signer group, every
scenario played, in its own tests twice: in `check-fast` against an
in-process stand-in for KMS's API reached through the SDK, and by hand
against a real KMS key in a test account, outside the gate (93,
core.38).

#### Scenario: The signer group over the stand-in

- **WHEN** the profile's tests run the signer group over a rig whose KMS is the in-process stand-in
- **THEN** every scenario of the group passes, none reported not applicable

#### Scenario: The signer group against the test account

- **WHEN** `moon run ':#check-kms'` runs with a live session on a host whose `devenv.local.nix` names a key and a second key in a test account
- **THEN** every scenario of the group passes against those keys, the expired identity's scenario disabling the key and the key enabled again afterwards
