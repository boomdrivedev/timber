## REMOVED Requirements

### Requirement: The Nix cache target on Cachix runs the target group

**Reason**: The Nix cache target is timber's own definition, with no
read, and the adapter's own tests run the target group over a
definition with no read; the definition holds no code of its own for
the group to prove.

**Migration**: None. The live Cachix proof under `check-cachix` pushes
and realises a closure through the definition, without the group.
