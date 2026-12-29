# timber's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash of
# fetchgit's tree there, which the package fetches it by. This is the
# form sluice's check reads: nix:typecheck runs it, and fails where an
# entry's revision is not Cargo.lock's, its hash is not its tree's, or a
# git package has no entry
# (a-tools-flake-takes-each-git-dependency-from-its-lock). A revision
# moves with its hash, in one commit. A hash is taken by `nix hash path`
# of the tree the devenv shell fetched, which the check's failure names.
{
  "livestore-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-core-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-macros-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-schema-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sync-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "sluice-core-0.0.0" = {
    rev = "76b5facd39538a5cb0f873d172210d3ea64b36f6";
    hash = "sha256-Dw71y1bYngG2TJgUaqO3H+/4av7j7TRw7pb5kMW1sq8=";
  };
  "sluice-events-0.0.0" = {
    rev = "76b5facd39538a5cb0f873d172210d3ea64b36f6";
    hash = "sha256-Dw71y1bYngG2TJgUaqO3H+/4av7j7TRw7pb5kMW1sq8=";
  };
  "sluice-seams-0.0.0" = {
    rev = "76b5facd39538a5cb0f873d172210d3ea64b36f6";
    hash = "sha256-Dw71y1bYngG2TJgUaqO3H+/4av7j7TRw7pb5kMW1sq8=";
  };
  "sluice-setup-0.0.0" = {
    rev = "76b5facd39538a5cb0f873d172210d3ea64b36f6";
    hash = "sha256-Dw71y1bYngG2TJgUaqO3H+/4av7j7TRw7pb5kMW1sq8=";
  };
  "weir-attach-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-bounded-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-branch-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-cadence-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-capture-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-decide-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-delivery-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-duration-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-instance-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-ledger-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-policy-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-resident-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-schema-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-sign-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-tree-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
  "weir-words-0.0.0" = {
    rev = "5276689720ca441399a23e960df6c0222c5ad981";
    hash = "sha256-+qja98fGELG84zveCQ7XK89mzzggoeSBTQnVEdPzIbY=";
  };
}
