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
    rev = "8e86c50f94291a0bdddc81b25e3c1d4ddb45d274";
    hash = "sha256-u+AYTJkr7eZPcpmuWeYQGlFK+MSNHCs9jwliGbs6xK0=";
  };
  "livestore-core-0.0.0" = {
    rev = "8e86c50f94291a0bdddc81b25e3c1d4ddb45d274";
    hash = "sha256-u+AYTJkr7eZPcpmuWeYQGlFK+MSNHCs9jwliGbs6xK0=";
  };
  "livestore-macros-0.0.0" = {
    rev = "8e86c50f94291a0bdddc81b25e3c1d4ddb45d274";
    hash = "sha256-u+AYTJkr7eZPcpmuWeYQGlFK+MSNHCs9jwliGbs6xK0=";
  };
  "livestore-schema-0.0.0" = {
    rev = "8e86c50f94291a0bdddc81b25e3c1d4ddb45d274";
    hash = "sha256-u+AYTJkr7eZPcpmuWeYQGlFK+MSNHCs9jwliGbs6xK0=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "8e86c50f94291a0bdddc81b25e3c1d4ddb45d274";
    hash = "sha256-u+AYTJkr7eZPcpmuWeYQGlFK+MSNHCs9jwliGbs6xK0=";
  };
  "livestore-sync-0.0.0" = {
    rev = "8e86c50f94291a0bdddc81b25e3c1d4ddb45d274";
    hash = "sha256-u+AYTJkr7eZPcpmuWeYQGlFK+MSNHCs9jwliGbs6xK0=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "8e86c50f94291a0bdddc81b25e3c1d4ddb45d274";
    hash = "sha256-u+AYTJkr7eZPcpmuWeYQGlFK+MSNHCs9jwliGbs6xK0=";
  };
  "weir-attach-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-bounded-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-branch-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-cadence-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-capture-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-delivery-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-instance-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-ledger-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-policy-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-resident-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-schema-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-sign-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
  "weir-tree-0.0.0" = {
    rev = "69cb5c1c5790d9baf6a5f2d7c9d524a2431997a5";
    hash = "sha256-7QKiK31r5MkSn3UDSfXaoCNTqK0wH+jvaJ0cKtu+tBg=";
  };
}
