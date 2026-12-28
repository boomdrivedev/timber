## REMOVED Requirements

### Requirement: Main's tree names no release

**Reason**: No file of a tree carries a version, not even `0.0.0`
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`).
**Migration**: `versioning`'s "No file of the tree carries timber's
version". `root:versions` now fails a manifest that gives any version.

### Requirement: set-version.sh writes a release's version into every file that carries timber's

**Reason**: No commit writes a version
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
timber writes the version into each package that it packs.
**Migration**: None. `set-version.sh` is removed.

### Requirement: release-commit.sh makes one release commit wherever it runs

**Reason**: A release commit holds only git-cliff's outputs, and timber
takes none
(`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).
**Migration**: None. `release-commit.sh` is removed. `versioning`'s
"timber makes no version, tag or release of its own" holds `cliff.toml`
to no output.

### Requirement: A release's tag names its release commit

**Reason**: A version's tag names a commit that `main` landed, and
timber's publish makes it
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
**Migration**: `versioning`'s "timber makes no version, tag or release of
its own". The change that releases timber through its own publish tags
each version, as `component-versions` says.

### Requirement: The release's binaries are built from the release commit with nothing given

**Reason**: No release commit is made. A release's binaries are the
bytes that the gate built for the landed commit
(`timbers-own-github-release-follows-its-stable@2c147a9fe544`).
**Migration**: The change that releases timber through its own publish
has `main`'s gate build the binaries.

### Requirement: A build takes its version from its tree alone

**Reason**: A build names its revision and its build and takes no
version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
**Migration**: `versioning`'s "The flake's packages name no version".

### Requirement: CI reckons the next release from the newest tag by version

**Reason**: timber's publish names each version, and CI reckons none
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
**Migration**: `versioning`'s "Each commit since the newest tag is
conventional" keeps the conventional job's range. `next-version.sh` and
`root:next-version` are removed.

### Requirement: Two pushes never reckon one tag

**Reason**: CI reckons no version. timber's publish claims a version's
name as a tag before it packs anything, and refuses a name that another
revision holds (`component-versions`).
**Migration**: None. The workflow's `release` group is removed.

### Requirement: Main's binary names the commit built and no version

**Reason**: The requirement moves to the capability that holds timber's
version.
**Migration**: `versioning`'s "CI holds main's binary to the commit it
built", which `root:versions` checks.

### Requirement: Each release carries Linux binaries that need no Nix

**Reason**: timber's CI makes no release of its own.
**Migration**: The change that releases timber through its own publish
attaches the Linux binaries that the gate built to the GitHub release
that follows `stable`
(`timbers-own-github-release-follows-its-stable@2c147a9fe544`,
`a-timber-release-runs-on-a-runner-with-no-nix@333abd580bb6`).
