## ADDED Requirements

### Requirement: verify tells a bundle a signature carries whole

Where a signature's material carries a Sigstore bundle under `bundle`,
as a pool's verdict carries the record sluice wrote, verify SHALL tell
that bundle, every byte of it, under the bound root and by the listing,
as it tells a bundle it rebuilds (142,
`a-carried-act-counts-only-by-its-makers-own-signature`). It SHALL
refuse the signature, saying so, where the bundle's envelope holds
another payload, payload type or signature than the envelope it signs.

#### Scenario: A pool's record carried whole

- **WHEN** sluice 0.135.0's pool record of `cli:dist-x86_64-linux`, read by the sluice landing, is verified against `forge` listed by `https://github.com/boomdrivedev/sluice/.github/workflows/sluice.yml@refs/heads/main` under the public-good root
- **THEN** verify names `forge` and the run on `main` at `c158d1305a6a15e24221dcad57532bcf96f30869`, and nothing is reached

#### Scenario: A bundle beside another payload

- **WHEN** the same record's bundle is carried beside the payload of the `cli:dist-aarch64-linux` record
- **THEN** verify is refused, saying that the bundle holds another envelope than the one it signs
