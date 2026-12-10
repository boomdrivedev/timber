# nix:test: the type check's case "Each git crate's hash is its tree's",
# sluice's check over timber's files, fails where the claim's break
# happens (a-tools-flake-takes-each-git-dependency-from-its-lock): over
# a Cargo.lock that moves weir without its hash, and over a hash that is
# not weir's tree's. Each failure names each of weir's crates. sluice's
# own cases prove the check's other failures, and the type check runs the
# case over the tree's own files, where it holds.
t:
let
  inherit (t)
    cargoLock
    checkGitCrates
    gitCrates
    lib
    trees
    ;
  file = "nix/git-crates.nix";

  isWeir = lib.hasPrefix "git+https://github.com/boomdrivedev/weir";
  isLivestore = lib.hasPrefix "git+https://github.com/afterthought/livestore-contrib";
  sourceOf = is: (lib.findFirst (package: is (package.source or "")) null cargoLock.package).source;
  weirSource = sourceOf isWeir;
  cratesOf =
    source:
    map (package: "${package.name}-${package.version}") (
      builtins.filter (package: (package.source or "") == source) cargoLock.package
    );
  weirCrates = cratesOf weirSource;
  weirHeld = gitCrates.${builtins.head weirCrates};

  # What fails where `found` is not one line for each of `crates`, each
  # starting with its crate and holding each of `infixes`.
  linesFor =
    found: crates: infixes:
    t.expect (builtins.length found == builtins.length crates) "it gives ${builtins.toJSON found}"
    ++ lib.concatMap (
      crate:
      t.expect (builtins.any (
        line: lib.hasPrefix "${crate}: " line && builtins.all (infix: lib.hasInfix infix line) infixes
      ) found) "no line names ${crate} with ${builtins.toJSON infixes}: ${builtins.toJSON found}"
    ) crates;
in
{
  "weir moved without its hash" =
    let
      moved = "1111111111111111111111111111111111111111";
      lock = cargoLock // {
        package = map (
          package:
          if (package.source or "") == weirSource then
            package // { source = "git+https://github.com/boomdrivedev/weir?rev=${moved}#${moved}"; }
          else
            package
        ) cargoLock.package;
      };
    in
    linesFor (checkGitCrates file lock gitCrates trees) weirCrates [
      moved
      weirHeld.rev
    ];

  "A hash that is not its tree's" =
    let
      # livestore-contrib's tree's hash, held for each of weir's crates.
      other = gitCrates.${builtins.head (cratesOf (sourceOf isLivestore))}.hash;
      crates = lib.mapAttrs (
        crate: held: if builtins.elem crate weirCrates then held // { hash = other; } else held
      ) gitCrates;
    in
    linesFor (checkGitCrates file cargoLock crates trees) weirCrates [
      other
      "nix hash path ${trees.${weirSource}}"
    ];
}
