# What every case reads: flake.nix imported as an attribute set, and its
# outputs called with the lock's inputs and `self` as this tree, as
# flake-compat calls them
# (timbers-flake-gives-a-module-for-the-bindings-file); and the trees of
# Cargo.lock's git sources, by source, where the devenv shell fetched
# them. boomdrivedev/sluice's nix/tests/lib.nix at 7ce112b4, for timber's
# flake.
{ paths, trees }:
let
  inherit ((import ../inputs.nix { inherit paths; })) inputs;
  flake = import ../../flake.nix;
  outputs = flake.outputs (inputs // { inherit self; });
  # The tree by its path, never copied: the checks write nothing.
  self = outputs // {
    outPath = toString ../..;
    inherit inputs outputs;
    _type = "flake";
  };
in
{
  inherit
    flake
    inputs
    outputs
    self
    trees
    ;
  inherit (inputs.nixpkgs) lib;

  # Cargo.lock, the git crates the package fetches by their hashes, and
  # sluice's check of the two, from the flake's input sluice
  # (a-tools-flake-takes-each-git-dependency-from-its-lock).
  cargoLock = builtins.fromTOML (builtins.readFile ../../Cargo.lock);
  gitCrates = import ../git-crates.nix;
  checkGitCrates = import "${inputs.sluice}/nix/tests/git-crates.nix" {
    inherit (inputs.nixpkgs) lib;
  };

  # The systems the flake gives: nixpkgs refuses x86_64-darwin since
  # 26.11.
  systems = [
    "aarch64-darwin"
    "aarch64-linux"
    "x86_64-linux"
  ];

  # A failure where `holds` is false, as a list of what fails.
  expect = holds: what: if holds then [ ] else [ what ];

  # A nix-darwin system of aarch64-darwin with the flake's module enabled
  # for the primary user alice, at /Users/alice, and the module `given`.
  darwinSystem =
    given:
    inputs.nix-darwin.lib.darwinSystem {
      modules = [
        outputs.darwinModules.default
        {
          nixpkgs.hostPlatform = "aarch64-darwin";
          system.primaryUser = "alice";
          users.users.alice.home = "/Users/alice";
          system.stateVersion = 6;
          services.timber.enable = true;
        }
        given
      ];
    };

  # A NixOS system of x86_64-linux with the flake's module enabled for the
  # normal user alice, beside the normal user bob, and the module `given`.
  nixosSystem =
    given:
    inputs.nixpkgs.lib.nixosSystem {
      modules = [
        outputs.nixosModules.default
        {
          nixpkgs.hostPlatform = "x86_64-linux";
          users.users.alice.isNormalUser = true;
          users.users.bob.isNormalUser = true;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "/dev/disk/by-label/nixos";
            fsType = "ext4";
          };
          system.stateVersion = "26.11";
          services.timber = {
            enable = true;
            user = "alice";
          };
        }
        given
      ];
    };

  # The messages of the assertions a system fails.
  failures =
    evaluated: map (a: a.message) (builtins.filter (a: !a.assertion) evaluated.config.assertions);
}
