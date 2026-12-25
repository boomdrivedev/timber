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
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-core-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-macros-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-schema-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "sluice-core-0.0.0" = {
    rev = "9804b334d12d52f03af71b92ecd9860b799c2f42";
    hash = "sha256-DSwzzWCFDStT3Vs7/MA/hnZjX8FpE9RnnD1aRalM9OY=";
  };
  "sluice-seams-0.0.0" = {
    rev = "9804b334d12d52f03af71b92ecd9860b799c2f42";
    hash = "sha256-DSwzzWCFDStT3Vs7/MA/hnZjX8FpE9RnnD1aRalM9OY=";
  };
  "sluice-setup-0.0.0" = {
    rev = "9804b334d12d52f03af71b92ecd9860b799c2f42";
    hash = "sha256-DSwzzWCFDStT3Vs7/MA/hnZjX8FpE9RnnD1aRalM9OY=";
  };
  "weir-attach-0.0.0" = {
    rev = "9485643a3366cf0215df4f05cbd8b484aa65cbf6";
    hash = "sha256-wbo/N1k7H2YKYhmm3maybH5fRsWCY+uu7kKI+RrMf+c=";
  };
  "weir-bounded-0.0.0" = {
    rev = "9485643a3366cf0215df4f05cbd8b484aa65cbf6";
    hash = "sha256-wbo/N1k7H2YKYhmm3maybH5fRsWCY+uu7kKI+RrMf+c=";
  };
  "weir-branch-0.0.0" = {
    rev = "9485643a3366cf0215df4f05cbd8b484aa65cbf6";
    hash = "sha256-wbo/N1k7H2YKYhmm3maybH5fRsWCY+uu7kKI+RrMf+c=";
  };
  "weir-cadence-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-capture-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-delivery-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "9485643a3366cf0215df4f05cbd8b484aa65cbf6";
    hash = "sha256-wbo/N1k7H2YKYhmm3maybH5fRsWCY+uu7kKI+RrMf+c=";
  };
  "weir-duration-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "b3a12ed09e39a29def2a326c390894f74bc5ea65";
    hash = "sha256-Xxu7ZsHM0ZIUe1WWUMHF48LuhyunyyWsx6e73N4SlaQ=";
  };
  "weir-instance-0.0.0" = {
    rev = "9485643a3366cf0215df4f05cbd8b484aa65cbf6";
    hash = "sha256-wbo/N1k7H2YKYhmm3maybH5fRsWCY+uu7kKI+RrMf+c=";
  };
  "weir-policy-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-resident-0.0.0" = {
    rev = "9485643a3366cf0215df4f05cbd8b484aa65cbf6";
    hash = "sha256-wbo/N1k7H2YKYhmm3maybH5fRsWCY+uu7kKI+RrMf+c=";
  };
  "weir-schema-0.0.0" = {
    rev = "9485643a3366cf0215df4f05cbd8b484aa65cbf6";
    hash = "sha256-wbo/N1k7H2YKYhmm3maybH5fRsWCY+uu7kKI+RrMf+c=";
  };
  "weir-sign-0.0.0" = {
    rev = "9485643a3366cf0215df4f05cbd8b484aa65cbf6";
    hash = "sha256-wbo/N1k7H2YKYhmm3maybH5fRsWCY+uu7kKI+RrMf+c=";
  };
}
