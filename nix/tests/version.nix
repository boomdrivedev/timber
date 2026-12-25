# nix:test: each system's packages name no version, and the package timber
# gives its build the tree id of the flake's source, which
# `timber --version` names, by the script of the crate weir-git-tree, and no
# commit: a flake at another commit of the same files is the same package
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# No file of the tree carries timber's version, which timber's publish
# names and tags (no-file-of-a-tree-carries-a-version). The tests' `self`
# is the tree by its path, with no `rev`. And `withVersion` gives the
# package at a version, its files copied and the version written beside the
# binary, compiling nothing, and refuses what is not three release numbers
# (a-tool-reads-its-version-from-the-package-that-installed-it,
# whatever-installs-timber-writes-timber-version-beside-its-binary).
t:
let
  inherit (t) lib outputs systems;

  # Each system the flake gives.
  given = lib.filter (system: outputs.packages ? ${system}) systems;
in
{
  "The packages name no version" = lib.concatMap (
    system:
    let
      packages = outputs.packages.${system};
      timber = packages.default;
      # What the package's build runs before it compiles, and where the
      # flake's source lies, as words.
      build = builtins.unsafeDiscardStringContext (timber.drvAttrs.preBuild or "");
      source = builtins.unsafeDiscardStringContext "${t.self}";
    in
    t.expect (timber.name == "timber") "packages.${system}.default is named ${timber.name}, not timber"
    ++ t.expect (
      !(timber ? version)
    ) "packages.${system}.default gives the version ${timber.version or ""}"
    ++ t.expect (lib.hasInfix "TIMBER_TREE=$(sh \"$cargoDeps/weir-git-tree-0.0.0/source-tree.sh\" ${source})" build) "packages.${system}.default takes no tree id of the flake's source: ${build}"
    ++
      t.expect (!(packages.timber-verify-wasm ? version))
        "packages.${system}.timber-verify-wasm gives the version ${
          packages.timber-verify-wasm.version or ""
        }"
  ) given;

  # The package's derivation, whose inputs are all that its bytes can depend
  # on, where the flake's source is the same and its commit is not.
  "Two commits of the same files are one package" = lib.concatMap (
    system:
    let
      at =
        commit:
        let
          outputs = t.flake.outputs (t.inputs // { self = t.self // commit; });
        in
        builtins.unsafeDiscardStringContext outputs.packages.${system}.default.drvPath;
      first = at { rev = lib.concatStrings (lib.genList (_: "a") 40); };
      second = at { rev = lib.concatStrings (lib.genList (_: "b") 40); };
      changed = at { dirtyRev = lib.concatStrings (lib.genList (_: "c") 40) + "-dirty"; };
    in
    t.expect (first == second && first == changed)
      "packages.${system}.default is ${first}, ${second} and ${changed} at three commits of the same files"
  ) given;

  "withVersion writes the version beside the binary" = lib.concatMap (
    system:
    let
      timber = outputs.packages.${system}.default;
      name = "packages.${system}.default.withVersion";
      versioned = timber.withVersion "98.76.54";
      # Its build and the package's path as words, read with no store path
      # they refer to.
      inherit (builtins) unsafeDiscardStringContext;
      build = unsafeDiscardStringContext (versioned.buildCommand or "");
      package = unsafeDiscardStringContext timber.outPath;
      refused = builtins.tryEval (timber.withVersion "0.88");
    in
    t.expect (versioned.pname == "timber") "${name}'s pname is ${versioned.pname}, not timber"
    ++ t.expect (
      versioned.version == "98.76.54"
    ) "${name} \"98.76.54\" gives the version ${versioned.version}"
    ++ t.expect (lib.hasInfix "cp -R ${package}/. \"$out\"" build) "${name} copies no file of the package: ${build}"
    ++ t.expect (lib.hasInfix "printf '%s\\n' 98.76.54 > \"$out/bin/timber.version\"" build) "${name} writes no bin/timber.version of 98.76.54: ${build}"
    ++ t.expect (
      (versioned.nativeBuildInputs or [ ]) == [ ]
      && (versioned.buildInputs or [ ]) == [ ]
      && !(versioned.drvAttrs ? cargoDeps)
      && !(lib.hasInfix "cargo" build)
    ) "${name} builds timber again: ${build}"
    ++ t.expect (!refused.success) "${name} \"0.88\" evaluates"
  ) given;
}
