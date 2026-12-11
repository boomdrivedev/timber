## ADDED Requirements

### Requirement: A layout's admission counts a promotion through the checks of a move

A layout's admission of a version by a promotion SHALL count the
promotion through the same tests of its member, its run and its
version's build record that each check of a move makes, given the
layout's governed branch and the signers its required claim names in
place of the channel's lists, so a promotion counts, and is refused in
words, alike at an apply and at a layout
(`a-given-layout-admits-what-a-counted-move-reached`,
`a-channel-move-is-signed-by-whoever-makes-it`).

#### Scenario: One move made on another branch, met by an apply and a layout

- **WHEN** `beta`'s head is a `ci` move signed by `main`, one of `beta`'s promoters, in a run on `dev`, and the same promotion is the one by which the given layout of a consumer whose file names `main` for promotion, synced for `main`, admits its version
- **THEN** each apply of `beta`'s head is refused naming `main`, the branch `main` and the run on `dev`, and the layout refuses the version naming the promotion as the claim found wanting, its words holding the apply's refusal

#### Scenario: One version without its build record, met by a move and a layout

- **WHEN** `0.2.0`'s notes carry `laptop`'s provenance alone, `timber follow 0.2.0` runs in a run of main's workflow on `main`, and a promotion of `beta` to `0.2.0` by `main`, made in a run on `main`, is the one by which a consumer's layout synced for `main` admits it
- **THEN** `beta` is refused naming the notes, the branch `main` and `0.2.0`'s revision, and the layout refuses the version naming the promotion as the claim found wanting, its words naming the notes, the branch `main` and the same revision
