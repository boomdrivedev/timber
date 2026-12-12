# nix:test: each system's packages name no version, and the package
# timber gives its build the tested flake's revision, which
# `timber --version` names
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# No file of the tree carries timber's version, which timber's publish
# names and tags (no-file-of-a-tree-carries-a-version). The tests' `self`
# is the tree by its path, with no `rev` and no `dirtyRev`, so its
# revision is `unknown`.
t:
let
  inherit (t) lib outputs systems;
  revision = t.self.rev or t.self.dirtyRev or "unknown";

  # Each system the flake gives.
  given = lib.filter (system: outputs.packages ? ${system}) systems;
in
{
  "The packages name no version" = lib.concatMap (
    system:
    let
      packages = outputs.packages.${system};
      timber = packages.default;
      # The package's env.TIMBER_REVISION, which the derivation gives its
      # build as an attribute of its own.
      held = timber.drvAttrs.TIMBER_REVISION or "nothing";
    in
    t.expect (timber.name == "timber") "packages.${system}.default is named ${timber.name}, not timber"
    ++ t.expect (
      !(timber ? version)
    ) "packages.${system}.default gives the version ${timber.version or ""}"
    ++ t.expect (
      held == revision
    ) "packages.${system}.default gives TIMBER_REVISION ${held}, not the flake's revision ${revision}"
    ++
      t.expect (!(packages.timber-verify-wasm ? version))
        "packages.${system}.timber-verify-wasm gives the version ${
          packages.timber-verify-wasm.version or ""
        }"
  ) given;
}
