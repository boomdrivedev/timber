# Tasks

One agent works these in order, after reading this change's proposal,
design and specs. Every command runs from the place's root inside
`devenv shell`.

## 1. The gate

- [x] 1.1 In `.config/sluice.toml`, add `#check-fast` to the `required`
  of `[branches."bolt/*"]` and of `[branches.main]`, and quote both
  rulings in the file's comment (design decisions 1 and 2). In
  `check-release-cases.sh`, plant the case "A bolt's gate that builds
  the archives" in the new list. Check:
  `moon run root:release root:release-cases`.
- [x] 1.2 Run the whole layer once: `moon run ':#check-fast'`.

## 2. The words

- [x] 2.1 `CLAUDE.md`'s layers: every branch's gate requires
  `check-static` and `check-fast`, `sluice exec` runs them before a
  submit, and the slow layers run by hand. The comments of `ci.yml` and
  of `cli:tools` say the same.

## 3. The specs

- [x] 3.1 `openspec validate every-gate-requires-the-fast-layer --strict`,
  and `moon run root:specs root:changes`.
