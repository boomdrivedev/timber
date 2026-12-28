# nix:test: `libraries`, the Nix build of every crate that timber takes from
# others, is one derivation for two trees that differ in a line of a crate
# and in the revision, so a landing that changes timber's own code compiles
# no library again; and another where Cargo.lock differs. nix/check.sh
# writes the two trees, copies of this one, and names them in TIMBER_TREES.
# The program is another derivation in each, which shows that the trees
# differ. A macOS and a Linux system are read, whose builds differ in
# bindgen's hook alone.
t:
let
  inherit (t) lib outputs;
  trees = builtins.fromJSON (builtins.getEnv "TIMBER_TREES");

  # The packages of the tree at `path`, landed as `rev`.
  packagesOf =
    path: rev:
    let
      other = (import (/. + "${path}/flake.nix")).outputs (t.inputs // { inherit self; });
      self = other // {
        outPath = path;
        inherit rev;
        inherit (t) inputs;
        outputs = other;
        _type = "flake";
      };
    in
    other.packages;
  code = packagesOf trees.code "1111111111111111111111111111111111111111";
  lock = packagesOf trees.lock "2222222222222222222222222222222222222222";

  # Compared as text, with no store path they refer to.
  drvOf = package: builtins.unsafeDiscardStringContext package.drvPath;
in
{
  "The libraries of a change to timber's own code" =
    lib.concatMap
      (
        system:
        let
          here = outputs.packages.${system}.default;
          there = code.${system}.default;
        in
        t.expect (drvOf here.libraries == drvOf there.libraries)
          "packages.${system}.default.libraries is ${drvOf here.libraries}, and ${drvOf there.libraries} after a changed line of a crate"
        ++ t.expect (
          drvOf here != drvOf there
        ) "packages.${system}.default is ${drvOf here} after a changed line of a crate too"
      )
      [
        "aarch64-darwin"
        "x86_64-linux"
      ];

  "The libraries of a change to Cargo.lock" =
    let
      here = drvOf outputs.packages.aarch64-darwin.default.libraries;
    in
    t.expect (
      here != drvOf lock.aarch64-darwin.default.libraries
    ) "packages.aarch64-darwin.default.libraries is ${here} after a changed Cargo.lock too";
}
