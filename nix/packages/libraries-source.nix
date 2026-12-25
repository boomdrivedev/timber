# The source of `libraries`, the Nix build of every crate that timber takes
# from others: Cargo.lock, each Cargo.toml of the workspace, and an empty
# stand-in for each target that cargo needs to build a crate, its library,
# its program and its build script, since cargo builds a crate's
# build-dependencies only where it has a build script. Each target that a
# manifest names by its path has one too. A crate's tests, examples and
# benches that cargo finds by their folders have none: a build of the
# program compiles none of them, so a new test file makes no new libraries.
#
# Each file is taken by its own path or written from its text, never from
# the flake's `self`, whose path changes at each commit. So the source is
# new only where one of those files is.
{
  lib,
  runCommandLocal,
  writeText,
  # The workspace's folder, as a path.
  root,
}:
let
  manifestOf = folder: builtins.fromTOML (builtins.readFile (folder + "/Cargo.toml"));
  inherit ((manifestOf root).workspace) members;

  program = writeText "stand-in-program.rs" "fn main() {}\n";
  library = writeText "stand-in-library.rs" "";

  # The stand-ins of a member, by their paths in its folder.
  standInsOf =
    member:
    let
      folder = root + "/${member}";
      manifest = manifestOf folder;
      found = path: lib.optional (builtins.pathExists (folder + "/${path}")) path;
      named =
        kind: map (target: target.path) (lib.filter (target: target ? path) (manifest.${kind} or [ ]));
      build = manifest.package.build or null;
      programs =
        found "src/main.rs"
        ++ (
          if builtins.isString build then [ build ] else lib.optionals (build != false) (found "build.rs")
        )
        ++ lib.concatMap named [
          "bin"
          "example"
          "test"
          "bench"
        ];
      libraries = if manifest ? lib.path then [ manifest.lib.path ] else found "src/lib.rs";
    in
    lib.genAttrs programs (_: program) // lib.genAttrs libraries (_: library);

  files = {
    "Cargo.lock" = root + "/Cargo.lock";
    "Cargo.toml" = root + "/Cargo.toml";
  }
  // lib.mergeAttrsList (
    map (
      member:
      {
        "${member}/Cargo.toml" = root + "/${member}/Cargo.toml";
      }
      // lib.mapAttrs' (path: lib.nameValuePair "${member}/${path}") (standInsOf member)
    ) members
  );
in
runCommandLocal "source" { } (
  lib.concatStrings (
    lib.mapAttrsToList (path: file: ''
      install -D -m 644 ${file} "$out"/${lib.escapeShellArg path}
    '') files
  )
)
