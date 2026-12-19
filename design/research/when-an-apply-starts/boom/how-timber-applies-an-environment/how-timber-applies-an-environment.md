This narrative explains how timber deploys an installation, for any operator's repositories. Each installation answers three questions in the repository's `.config/timber.toml`: the channel that it follows, the adapter that applies a version to its system, and what runs the apply. Who signs each move of a channel is the fourth question, and each apply checks the answer. Boomdrive Cloud's own two stages are one example.

## Who signs a move

A channel names the version that each installation following it runs, and whoever makes a move signs it. A move that a person asks for, such as `stable` on their yes, is their passkey's signature over the move. It names the channel, the version that it moves from and the version that it moves to, and nothing countersigns it. A move that the policy makes on its own, such as `beta` following each version that passed, is signed by main's CI job that built and tested the version. It counts only where the forge's signed build record of the version names the workflow on the repository's main branch. (`a-channel-move-is-signed-by-whoever-makes-it`, `a-yes-that-moves-a-channel-is-the-members-signed-ask`)

There is no gate, and no machine holds a key that accepts or promotes. A build anywhere but main's workflow never moves a channel, and a move that waits on a person is signed only by that person. The store keeps the order of the moves and signs none. Each move is one event of timber's store, and names the move before it. A stolen credential used through main's workflow can reach `beta`, and never a channel that waits on a person's yes. (`offering-is-never-trusting`, `only-the-gate-accepts-or-promotes`, `the-ledger-is-a-signed-chain-held-behind-a-seam`, `the-asker-of-a-promotion-is-a-signer-the-gate-verified`)

## Who lets a changed credential in

A credential changes when a person edits its installation's store, not by a move of a channel. Each apply's signed report names a keyed fingerprint of each credential that it used, and never the credential. An installation that moves on its own takes a changed credential at its next apply. An installation that waits on a person's yes refuses a changed credential, before it changes anything, until one of its approvers signs that credential's move. So an edit of a store never reaches production unseen, and the store stays the one copy. (`a-changed-credential-reaches-a-waiting-installation-by-a-signed-move`, `a-waiting-installation-takes-a-changed-credential-only-on-a-yes`, `each-report-names-a-fingerprint-of-each-credential-it-used`)

```mermaid
flowchart LR
  edit["CLOUDFLARE_SITES edited"] --> fp["a new fingerprint"]
  fp -->|"moves on its own"| beta["beta: applies"]
  fp -->|"waits on a yes"| prod["production: refuses"]
  prod -->|"a passkey signs the move"| yes["production: applies"]
```

```text
production refuses: CLOUDFLARE_SITES changed in boomdrive-site-production
  last signed move  fp 3f9a…  by chuck, 2026-12-10
  now               fp c41e…
  waits for a yes from an approver of production
```

## What an apply does

An installation follows one channel, and its apply converges it on the channel's head. The apply reads the channel from timber's store and checks the head's move as the move's own check did. It refuses:

- a move whose claim names no asker's kind, and a move whose signer the list of its kind does not hold: the promoters for a `ci` move, the approvers for a `person` move
- a `ci` move that main's workflow did not make, or that moves to a version that main's workflow did not build
- a move that does not start from the version that the channel was at
- for a bound channel, a version that the bound channel's chain never held
- a version that lacks a claim that the policy requires

Then it applies the version's own files through the installation's adapter, and signs a report of what it applied. A version that a check refuses is a signal to millpond. (`each-apply-checks-the-whole-move-it-runs`, `a-moves-kind-names-the-list-its-signer-counts-through`, `a-policys-move-counts-only-from-mains-workflow-for-a-version-it-built`, `an-apply-runs-wherever-the-operator-binds-it`, `a-version-timbers-gate-refuses-is-a-signal-to-millpond`)

## The adapter: what the apply does to the system

An installation names an adapter and the adapter's settings, and never a command line. An adapter is a definition in TOML: the program and the arguments that the apply runs, the settings that its installations give, the credentials that they name, and how to read what runs. timber ships an adapter for each tool that it knows. A host or the repository can define more under `[adapters.<name>]`. The repository's definition stands over the host's, and the host's stands over timber's own. (`timber-meets-each-system-through-an-adapter`)

```toml
[installations.control-plane.production.target.alchemy]
stage = "production"
```

An adapter has one of three shapes. A push adapter puts the version into the system: `alchemy`, `terraform`, `hcp_terraform`, `cloudformation`, `nix_cache`, `clan`, `github_release`, `dash0` and `paymaster`. A pointer adapter moves the pointer that the system's own reconciler follows, and the system converges itself. `flux` moves the channel's tag on the version's OCI artifact, and `argocd` commits the version's digest to a deploy repository. Each system's reconciler checks the signature before it converges. A self adapter, `nix_switch`, switches the machine that the apply runs on. (`timber-meets-each-system-through-an-adapter`)

## The binding: what runs the apply

Each installation's binding, `runs`, names what runs its apply, and never a host. `{ ci = "github-actions" }` is the repository's CI: the cloud starts the job that timber's setup writes, by GitHub's workflow dispatch. `{ kind = "timber/apply" }` is a kind: the cloud offers a launch, and any host of the drive that can take it runs the apply. `{ sluice = "preview" }` is sluice's preview of a bolt, on a host that a member picks from the bolt's drawer (`a-bolts-preview-is-deployed-by-timber-or-run-by-sluice-as-its-installation-says`). `{ schedule = "dagu" }` is the operator's scheduler, such as Dagu, cron or a systemd timer, which runs `timber apply` on its own clock. A CI service that the cloud does not start, such as GitLab, runs as a `schedule` binding. The cloud also starts main's CI job when each installation that an `after` channel names reports a version that the channel does not name yet, and the job signs that move. (`an-apply-runs-wherever-the-operator-binds-it`, `the-cloud-reaches-github-through-the-one-boomdrive-app-in-every-stage`, `an-after-channel-moves-only-to-what-every-environment-last-reported`)

Each binding is level-triggered. timber's rule of when compares the version that the channel names with the version that the installation last reported, and makes a start where they differ. The cloud's TimberStore object runs the rule for `ci` and `kind`. timber's command line runs it for the installation that it applies, by hand or on a scheduler's clock. One apply of an installation runs at a time, and a repeated start finds nothing to do. The narrative `when-an-installations-apply-starts` explains the rule, the record of each start, and what each end of a run does. (`an-apply-runs-wherever-the-operator-binds-it`, `timber-records-each-apply-start-in-its-own-store`, `one-apply-of-an-installation-runs-at-a-time`)

```mermaid
flowchart LR
  move["a signed move, a run's end, an ask"] --> cloud["timber's rule in the cloud"]
  cloud -->|"runs = ci"| ci["CI job"]
  cloud -->|"runs = kind"| host["any host that can take it"]
  clock["the operator's clock"] -->|"runs = schedule"| sched["scheduler: timber's rule on the host"]
  ci --> report["run's end, signed report"]
  host --> report
  sched --> report
  report --> cloud
```

## In a CI job

In a CI job, the apply is one step of timber's own action, in the job that timber's setup writes. The action installs timber, runs the start that the dispatch names, reads the channel from timber's store and checks the move. SecretSpec reads the installation's store and gives each credential to the target's tool, as on a host. The action applies the installation, and signs its report with the job's own identity. So the job holds no signing key and no credential's value. (`timber-runs-in-a-ci-job-by-its-own-action`, `timber-gets-each-credential-through-secretspec`)

The job's GitHub environment has the installation's name and admits the default branch alone. Its one secret is a token that reads only the installation's store, and it holds the store's address as a variable. `timber init actions` makes it with the operator's own sign-ins. An apply that cannot read a credential changes nothing, and its end says so: the start keeps its wait and is tried again. (`timbers-setup-makes-each-installations-github-environment`, `each-installation-in-github-actions-has-a-github-environment-of-its-own`, `an-apply-that-cannot-read-its-credential-changes-nothing`)

```yaml
    env:
      SECRETSPEC_PROVIDER: ${{ vars.SECRETSPEC_PROVIDER }}
      OP_SERVICE_ACCOUNT_TOKEN: ${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}
    steps:
      - uses: boomdrivedev/timber-action@v1
        with:
          drive: ${{ vars.TIMBER_DRIVE }}
```

## The examples

Each example answers the three questions in its own way. Boomdrive Cloud's stages follow `beta` and `stable`, run in GitHub Actions, and push through `alchemy`. A Terraform root module and an HCP Terraform workspace follow `stable`, run in GitHub Actions, and push through `terraform` and `hcp_terraform`. A cluster with Flux or with Argo CD follows `stable` and runs in GitHub Actions, and its adapter, `flux` or `argocd`, moves a pointer. (`each-installation-in-github-actions-has-a-github-environment-of-its-own`)

flume's Nix cache follows `beta` and runs as a kind on any host of the drive, through `nix_cache`. Paymaster's close follows its own channel, `close`, and runs on Dagu's clock through `paymaster`, which makes Zoho Books match the approved figure set. A Nix machine follows `stable` on its own systemd timer, through `nix_switch`, which switches the machine itself.

```mermaid
flowchart LR
  subgraph ci["runs = ci"]
    bc["Boomdrive Cloud: alchemy"]
    tf["Terraform: terraform"]
    hcp["HCP Terraform: hcp_terraform"]
    fx["Flux: flux"]
    ar["Argo CD: argocd"]
  end
  subgraph kind["runs = kind"]
    nc["flume's Nix cache: nix_cache"]
  end
  subgraph schedule["runs = schedule"]
    pm["Paymaster's close: paymaster"]
    nm["a Nix machine: nix_switch"]
  end
```

