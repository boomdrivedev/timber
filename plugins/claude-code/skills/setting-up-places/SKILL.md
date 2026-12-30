---
name: setting-up-places
description: Set up where a timber repository's deploys keep their keys. Use when a person asks to choose or change the secrets provider of timber's deploys, to write the `[secrets]` table of `.config/timber.toml`, to make a vault, project or path for an installation, or to make the sign-in that a deploy opens it with; and when `timber init` says that a place cannot be read, that a key or a sign-in is missing, or an apply is refused because the address of its keys is not the one kept. Gives the steps for 1Password, Bitwarden Secrets Manager, HashiCorp Vault and AWS Secrets Manager.
---

# Setting up each installation's place

An installation is one place a repository deploys to. Its keys, the
credentials its target names and the key of each tool that is told of its
deploys, are in one **place** at a secrets provider: a vault, a project or a
path. A deploy opens its place with a **sign-in**. In 1Password,
`timber init` makes both once the person agrees. At every other provider a
person makes both, once, and `timber init` does the rest.

## Never take a secret into the conversation

- Never ask the person for a key or a sign-in here, and never read one from
  a file, a variable or a command's output. `timber init` asks for each at
  a terminal, hidden. Never pipe one to `timber init --sign-in-stdin`
  yourself: that is for a program of the person's own.
- A command below marked **the person runs this** prints a sign-in. Give it
  to them for a terminal of their own, outside this session: a command run
  with `!` puts its output in the conversation.
- If a secret does reach the conversation, say so, and have the person
  revoke it and make another.

## The steps

1. Ask which provider they use, if the repository does not say. Read
   `.config/timber.toml` for its installations and components.
2. Write `[secrets]`, from the provider's section below:

   ```toml
   [secrets]
   store = "<the address of a place>"
   sign_in = ["<SecretSpec's name for the sign-in>"]
   ```

   `{installation}` in `store` is filled with `<component>-<installation>`,
   the component `repository` where the repository declares none: `live` of
   `site` is `site-live`. Without it, every installation shares one place.
   `sign_in` is `[]` for a provider that opens with none. Each credential a
   target names is a key's name: letters, digits and `_`, not beginning
   with a digit.
For 1Password, go on at step 5: steps 3 and 4 are for each other provider.

3. Make one place for each installation that has a key, under its filled
   name. Show the person each command that makes something
   at their provider, and run it once they agree.
4. Have the person make a sign-in for each place that reads **that place
   alone**. timber cannot tell one that reads more.
5. Land the policy: `timber init` reads the landed one.
6. Look for an item of a key's name that holds no value, and have the
   person delete it before `timber init`: SecretSpec may give a new value
   for it to the provider's program as an argument, which other programs on
   the machine can see. In 1Password `timber init` finds one itself, names
   it and stores nothing for that key.
7. Run `timber init --json`. It asks and makes nothing, and names what is
   missing. Under `needs` it gives each missing key's provider, what the key
   must be allowed, and the page that makes one. Pass these on. Where
   `named_by` is `repository` or `host`, say first that timber did not write
   any of it, and show the page's `host`.
8. Have the person sign in to the provider and run `timber init` at a
   terminal of their own. For 1Password it lists the vault and the sign-in that
   it will make and asks once. It asks for each other missing key and sign-in,
   hidden, and tries a key at its provider before it stores it, where the
   adapter says how.
   For an installation in GitHub Actions they run it on a machine where
   `gh` is signed in with administration of the repository; for one that a
   host runs, on that host.
9. Run `timber init --json` again. It exits 0 once nothing is missing.
10. Where a deploy runs in GitHub Actions, run `timber init actions --force`
    and land the workflow it writes: the job has one line for each name in
    `sign_in`, so a workflow without the line hands the deploy no sign-in.

The person's own session opens the place in step 8, and must read and write
it. The sign-in they give is the deploy's, and only reads it.

To change provider, do the same steps with the new address and `sign_in`. Each apply is
refused until `timber init` has kept the new address where it runs.

## 1Password

```toml
[secrets]
store = "onepassword+token://acme-{installation}"
sign_in = ["service_account_token"]
```

The place is a vault, and the sign-in a service account's token.
**The person runs this** at a terminal of their own, and it makes both:

```console
$ timber init
```

It lists each vault and each sign-in that it will make, and makes them on one
yes. Each token reads the items of its one vault, and goes to where the deploy
runs without being shown. A vault that stands is left as it is. Where its
description does not say `made by timber init for` this repository, timber makes
no sign-in to it, and asks for one.

Before they run it, the person needs:

- `op`, version 2, on their `PATH`, outside the checkout.
- **Settings → Developer → Integrate with 1Password CLI** on, in 1Password's
  app. The app asks them to allow it, which can be twice in one run.
- An account that may make vaults and service accounts. Where 1Password
  refuses, `timber init` says so and asks them for the sign-in.
- `OP_SERVICE_ACCOUNT_TOKEN` unset, since SecretSpec's `op` would use it in
  place of their session.

With several accounts, `timber init` asks which.

A service account cannot read a built-in Personal, Private or Employee
vault, and its vaults and permissions cannot be changed later. To replace one,
the person deletes it in 1Password, and the sign-in where it is kept.

Where an apply runs, on a host or in a job, leave `OP_CONNECT_HOST` and
`OP_CONNECT_TOKEN` unset: `op` takes a Connect server's variables before the
token that timber hands it, and would read there.

Step 6 matters here: look for a `secretspec/timber/default/<key>` item with
no value. List the titles alone, which show no value:

```console
$ op item list --vault acme-site-live
```

## Bitwarden Secrets Manager

```toml
[secrets]
store = "bws://<the project's id>"
sign_in = ["access_token"]
```

The place is a project, and the sign-in a machine account's access token.
The address holds the project's id, a UUID, so it cannot hold
`{installation}`: every installation shares the one project, a key of one
name is one key for all of them, and each sign-in reads them all. Say this
to the person before they choose it. Where each deploy must read its own
keys alone, use another provider.

For an account on another server, put it before the id:
`bws://vault.bitwarden.eu@<id>`.

In the web app, under Secrets Manager:

1. **New → Project**, and take its id from the project's address.
2. **New → Machine account**. In its **Projects** tab add the project with
   **Can read**.
3. In its **Access tokens** tab, **Create access token**. The token is shown
   once, and by default never expires.

`timber init` needs the program `bws`, and a token that can write: the
person makes a second machine account with **Can read, write** for
themselves, and sets its token as `BWS_ACCESS_TOKEN` in their terminal,
typed at a hidden prompt:

```console
$ read -rs BWS_ACCESS_TOKEN && export BWS_ACCESS_TOKEN
```

They give `timber init` the first account's token, never this one.
SecretSpec gives `bws` a key's value as an argument each time it stores one,
so the person can also make each key in the web app, under its own name in
the project, before `timber init`, which then asks for none.

## HashiCorp Vault

```toml
[secrets]
store = "vault://vault.acme.dev:8200/acme-{installation}?auth=approle"
sign_in = ["role_id", "secret_id"]
```

The place is a KV version 2 mount, and the sign-in an AppRole that reads it.

```console
$ vault secrets enable -path=acme-site-live kv-v2
$ vault policy write acme-site-live - <<'EOF'
path "acme-site-live/data/*" {
  capabilities = ["read"]
}
EOF
$ vault auth enable approle     # once for the server
$ vault write auth/approle/role/acme-site-live token_policies=acme-site-live token_ttl=20m
$ vault read auth/approle/role/acme-site-live/role-id
```

**The person runs this**. It prints the secret id:

```console
$ vault write -f auth/approle/role/acme-site-live/secret-id
```

A role may end its secret ids by `secret_id_ttl` and `secret_id_num_uses`.
A deploy whose secret id ended cannot open its place, so the person chooses
between a lasting one and putting a new one each time.

The address says `auth=approle`, so `timber init` signs in by an AppRole
too: the person makes one for themselves whose policy has `create`, `read`
and `update` on the same paths, and sets its two ids as `VAULT_ROLE_ID` and
`VAULT_SECRET_ID` in their terminal, the second at a hidden prompt:

```console
$ read -rs VAULT_SECRET_ID && export VAULT_SECRET_ID
```

They give `timber init` the deploy's ids, never these. Where they would
rather use their own `vault login`, leave out `?auth=approle` and name
`sign_in = ["token"]`. The deploy's sign-in is then a token, which ends at
its TTL, and nothing renews it. A Vault namespace goes before the host:
`vault://team-a@vault.acme.dev:8200/acme-{installation}`.

## AWS Secrets Manager

```toml
[secrets]
store = "awssm://us-east-1?prefix=acme-{installation}"
sign_in = []
```

The place is a prefix of secrets' names, which needs no making: the keys of
`site-live` are at `acme-site-live/secretspec/timber/default/<key>`.
SecretSpec has no name for a sign-in here. It signs in as AWS's SDK does,
from the deploy's own role, profile or variables, so `sign_in` is empty and
`timber init` asks for none. This suits an installation that a host runs.
The workflow that `timber init actions` writes has no step that signs in to
AWS, so for a deploy in GitHub Actions use another provider.

Give the role that the host's deploy has this policy, with the account's own
number, and no other statement on Secrets Manager:

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Effect": "Allow",
      "Action": "secretsmanager:BatchGetSecretValue",
      "Resource": "*"
    },
    {
      "Effect": "Allow",
      "Action": "secretsmanager:GetSecretValue",
      "Resource": "arn:aws:secretsmanager:us-east-1:123456789012:secret:acme-site-live/secretspec/*"
    }
  ]
}
```

`BatchGetSecretValue` takes no narrower resource, and by itself reads no
secret. A key of the account's own in KMS also needs `kms:Decrypt` on it.

For `timber init`, the person signs in to AWS as someone who also has
`secretsmanager:CreateSecret` and `secretsmanager:PutSecretValue` on the
same secrets, and names their profile with `AWS_PROFILE`. Never write a
profile in the address: the deploy would need one of the same name.

## Another provider

SecretSpec's page for it, under <https://secretspec.dev/providers/>, gives
its address and, under its credentials, the names that `sign_in` takes. Make
a place and a sign-in that reads it alone by the provider's own current
documentation, and follow the steps above. timber's build leaves out
SecretSpec's keychain store, `keyring://`.
