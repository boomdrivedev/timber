## Context

`.config/sluice.toml` read the person's ruling of 2026-12-03 as keeping
both `check-fast` and `check-tools` out of every gate, and `CLAUDE.md`
said agents and people run them by hand. `ci.yml`'s `fast` job ran the
fast layer after each merge, which no gate waited on. The person's
ruling of 2026-12-17 puts the fast layer in the gate.

## Decisions

### 1. `#check-fast` beside `#check-static` on every branch

Both branches' `required` lists name the tag, so sluice runs the fast
tasks that a candidate affects, as it runs the static ones. The whole
layer passes on this tree in about two minutes, under the branches'
`timeout` of 20 minutes. `main` runs it on deneb, `macos-arm64`, as it
runs `#check-static`; the pool keeps the archives alone.

Not taken: the fast layer on main alone. A bolt's merge would land a
unit that fails a test, which main's gate then finds against the whole
bolt (`each-gate-requires-the-layers-that-the-changes-risk-tier-asks-for`).

### 2. The slow layers stay by hand

`#check-tools` and each live check's tag stay out of every gate, under
the ruling of 2026-12-03. The comment of `.config/sluice.toml` quotes
both rulings.
