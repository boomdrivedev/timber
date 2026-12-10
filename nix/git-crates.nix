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
  "weir-attach-0.0.0" = {
    rev = "7660469906bc7b549767a5588cadc6bc7f32cb34";
    hash = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  };
  "weir-bounded-0.0.0" = {
    rev = "7660469906bc7b549767a5588cadc6bc7f32cb34";
    hash = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  };
  "weir-instance-0.0.0" = {
    rev = "7660469906bc7b549767a5588cadc6bc7f32cb34";
    hash = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  };
  "weir-resident-0.0.0" = {
    rev = "7660469906bc7b549767a5588cadc6bc7f32cb34";
    hash = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  };
  "weir-schema-0.0.0" = {
    rev = "7660469906bc7b549767a5588cadc6bc7f32cb34";
    hash = "sha256-mxHJp0C4cH50L5azUilvexiFvMaAuynJijXNmzO9BNw=";
  };
}
