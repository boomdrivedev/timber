## MODIFIED Requirements

### Requirement: Apply reaches the target the environment names

An environment that names no target SHALL be absent naming the
environment's `target`. Where the policy at the landed head carries the
repository's definition of the adapter the target names, the core SHALL
ask the binding's maker for a target from it; otherwise it SHALL find
the target bound by that name, and absent naming the adapter where none
is (92). In each case no target SHALL be asked anything before.

#### Scenario: A target profile no binding holds

- **WHEN** the environment's target names the profile `bucket` and the binding holds no target of that profile
- **THEN** the answer is absent naming `bucket`, and no target is asked anything

#### Scenario: An environment with no target

- **WHEN** the environment names no target
- **THEN** the answer is absent naming the environment's `target`, and no target is asked anything

#### Scenario: The repository's definition first

- **WHEN** the environment's target names `alchemy`, the binding holds a target bound as `alchemy`, and the policy at the landed head carries the repository's definition of `alchemy`
- **THEN** the binding's maker is handed `alchemy` and that definition, and the target it makes is asked; the target bound as `alchemy` is asked nothing

#### Scenario: A definition the maker cannot read

- **WHEN** the policy carries the repository's definition of `fly`, and the maker answers it unreadable naming `[adapters.fly]` and `command`
- **THEN** the apply answers unreadable with those words, and no target is asked anything
