# Spec Delta

## MODIFIED Requirements

### Requirement: An account's drive in a job is bound to its sign-in's registry

In a GitHub Actions job, publish, rebuild, push, `push --left` and prune
SHALL bind an account's drive to the registry that the job's trade
answer names (`ci-job-sync`), its `name` followed by the drive's `path`,
as `[store] registry` binds a registry, whether or not it is `hosted`.
Each SHALL reach the drive store in binding, so that its trade is made,
and SHALL read no `[store]` of the file.

#### Scenario: A job's publish

- **WHEN** a job of the drive `d1` publishes from a checkout whose `origin` is `https://github.com/Acme/Site.git`, and its trade answer's `registry` is `{ "name": "localhost:5000/acme", "path": "shop", "hosted": false }`
- **THEN** publish puts its bytes into the repository `acme/shop/acme/site`, and records the store `registry localhost:5000/acme/shop`

#### Scenario: A job's push

- **WHEN** a job of the drive `d1` runs `timber push`, and its trade answer's `registry` names `localhost:5000/acme` and the path `shop`
- **THEN** push makes a trade before it puts anything, and puts its cache entries under `localhost:5000/acme/shop`

### Requirement: A job whose cloud names no registry binds none

Where a job's trade answer names no registry, or a `registry` that is
neither `null` nor an object of `name`, `path` and `hosted` alone whose
`<name>/<path>` is a registry host followed by a root's path, each
command that binds an account's drive to its registry SHALL answer
unreadable. It SHALL name the cloud's origin, and the value where there
is one. Nothing SHALL be built or written.

#### Scenario: A cloud before the registry

- **WHEN** a job of the drive `d1` publishes, and its trade answer holds no `registry`
- **THEN** publish answers unreadable naming the cloud's origin and that it names no registry, and nothing is built, put or tagged

#### Scenario: A registry in version 1's form

- **WHEN** a job of the drive `d1` publishes, and its trade answer's `registry` is the string `localhost:5000/acme/shop`
- **THEN** publish answers unreadable naming the cloud's origin and that value, and nothing is built, put or tagged
