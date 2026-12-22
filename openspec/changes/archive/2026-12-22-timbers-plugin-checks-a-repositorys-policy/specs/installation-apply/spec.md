# Spec Delta

## ADDED Requirements

### Requirement: Apply reads the whole policy first, as timber check does

Once the branch's head is landed, the core's apply SHALL run the reading
of `policy-check` over the policy at that head, before it looks for the
installation, reads a chain, opens a credential or asks a target what it
runs. Where the reading refuses, apply SHALL answer its first refusal, in
the words `timber check` gives of the same file.

#### Scenario: The same policy, the same words

- **WHEN** `[installations.web.live]` of a policy names `runs = { ci = "jenkins" }`, `timber check` reads it in the checkout, and an apply of `live` reads it landed
- **THEN** each refuses naming `[installations.web.live]`, the words of one are the words of the other, and the apply asked the drive store, the store, the signer and the target nothing

#### Scenario: Another installation's settings

- **WHEN** an apply of `live` of `web` is asked, and the installation `docs` of `web` gives `cloudflare_workers` a setting it does not read
- **THEN** apply answers unreadable naming `docs` and the setting, and nothing is applied

#### Scenario: A workflow table that cannot be read

- **WHEN** an apply of `live` is asked, and `[workflow]` names `action = "v1"`
- **THEN** apply answers unreadable naming `[workflow]`, and no chain is read

### Requirement: Apply passes over another installation's adapter that its host lacks

Where an installation other than the one asked for names an adapter that
neither the repository nor the binding gives, apply SHALL read no settings
of it and go on, since the host that applies it may define the adapter.
The host's own definition of a name SHALL be what reads the settings of an
installation that names it.

#### Scenario: Another host's adapter

- **WHEN** an apply of `live` is asked, and `lab` names `target.fly`, which the repository does not define and this host does not bind
- **THEN** `live` is applied

#### Scenario: The host's definition reads its settings

- **WHEN** the host defines `[adapters.nix_cache]` with a setting `bucket`, and the installation asked for gives it
- **THEN** the reading refuses nothing

### Requirement: Reading a target's settings asks it nothing of what it runs

The reading SHALL judge an installation's settings by asking its target
the credentials they name, which opens none. That question alone SHALL be
no ask of a target where a spec says a target is asked nothing, or is
asked something first: such words are of its desired, its current, its
report and its apply.

#### Scenario: A chain that cannot be read

- **WHEN** the policy reads, and the drive store answers the chain of `live`'s channel as last read
- **THEN** apply answers unreadable, and the target was asked for no desired, current, report or apply

## MODIFIED Requirements

### Requirement: Apply reaches the target the installation names

An installation that names no target SHALL be absent naming the
installation's `target`. Where the policy at the landed head carries the
repository's definition of the adapter the target names, the core SHALL
ask the binding's maker for a target from it; otherwise it SHALL find
the target bound by that name, and absent naming the adapter where none
is (92). In each case no target SHALL be asked before what it runs, or
to apply.

#### Scenario: A target profile no binding holds

- **WHEN** the installation's target names the profile `bucket` and the binding holds no target of that profile
- **THEN** the answer is absent naming `bucket`, and no target is asked anything

#### Scenario: An installation with no target

- **WHEN** the installation names no target
- **THEN** the answer is absent naming the installation's `target`, and no target is asked anything

#### Scenario: The repository's definition first

- **WHEN** the installation's target names `alchemy`, the binding holds a target bound as `alchemy`, and the policy at the landed head carries the repository's definition of `alchemy`
- **THEN** the binding's maker is handed `alchemy` and that definition, and the target it makes is asked; the target bound as `alchemy` is asked nothing

#### Scenario: A definition the maker cannot read

- **WHEN** the policy carries the repository's definition of `fly`, and the maker answers it unreadable naming `[adapters.fly]` and `command`
- **THEN** the apply answers unreadable with those words, and no target is asked anything
