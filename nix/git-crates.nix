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
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-core-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-macros-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-schema-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sync-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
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
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-bounded-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-branch-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-cadence-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-capture-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-decide-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-delivery-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-duration-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-instance-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-ledger-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-policy-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-resident-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-schema-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-sign-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-tree-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
  "weir-words-0.0.0" = {
    rev = "f107dcc803e152a323a99ec2b5c2397ef47299c4";
    hash = "sha256-47vxv6g2qPwBl8hkJGNoVF0cVV5TcI6xGciI+nQoM+E=";
  };
}
