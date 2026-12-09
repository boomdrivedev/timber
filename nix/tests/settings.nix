# The settings the flake's module for the host's bindings is tested with,
# each rendered to its file under nix/tests/files
# (timbers-flake-gives-a-module-for-the-bindings-file). Between them,
# laptop, fleet and workflow hold every key the module declares but
# `credentials` and `adapters`, each seam's profiles split across them,
# since a seam's table names one; timber's reader reads each
# (the_modules_files_are_read_as_written).
{
  # "No settings": nothing set.
  empty = { };

  # "A laptop's file": a layout, a plain branch, a host key and one
  # trusted signer.
  laptop = {
    store.layout = "~/.local/share/timber/layout";
    landing.branch = { };
    signing = {
      signer = "host-a";
      key = "~/.config/timber/signing";
    };
    trust.host-b.ssh = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGt host-b";
  };

  # "A fleet's file": a registry, sluice on origin and a key service.
  fleet = {
    store.registry = "registry.example.com/timber";
    landing.sluice.remote = "origin";
    signing.kms = "arn:aws:kms:us-west-2:111122223333:key/1234abcd-12ab-34cd-56ef-1234567890ab";
  };

  # "A workflow identity's file": main's CI job signing as `main` by its
  # workflow identity, through another Sigstore instance.
  workflow = {
    signing = {
      signer = "main";
      workflow = "github-actions";
    };
    sigstore = {
      root = "~/.config/timber/sigstore/trusted_root.json";
      signing = "~/.config/timber/sigstore/signing_config.json";
    };
  };

  # "A host's credentials": two credentials by their paths, and nothing
  # else.
  credentials.credentials = {
    dash0 = "/run/secrets/dash0-token";
    npm = "/run/secrets/npm-token";
  };

  # "A host's adapter": one adapter for a system timber does not know, and
  # nothing else.
  adapters.adapters.fly = {
    settings.app = { };
    credentials = "value";
    apply = [
      [
        "flyctl"
        "deploy"
        "--app"
        "{{app}}"
      ]
    ];
  };
}
