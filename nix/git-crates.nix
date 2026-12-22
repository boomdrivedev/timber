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
    rev = "ebe2035751ebdc9de8822d6acf0026041dcc35bb";
    hash = "sha256-Yhf0maaEzi58tUEvKhBD/R0/GZpOV8VgcDR7WrRzW9Q=";
  };
  "weir-bounded-0.0.0" = {
    rev = "ebe2035751ebdc9de8822d6acf0026041dcc35bb";
    hash = "sha256-Yhf0maaEzi58tUEvKhBD/R0/GZpOV8VgcDR7WrRzW9Q=";
  };
  "weir-branch-0.0.0" = {
    rev = "ebe2035751ebdc9de8822d6acf0026041dcc35bb";
    hash = "sha256-Yhf0maaEzi58tUEvKhBD/R0/GZpOV8VgcDR7WrRzW9Q=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "ebe2035751ebdc9de8822d6acf0026041dcc35bb";
    hash = "sha256-Yhf0maaEzi58tUEvKhBD/R0/GZpOV8VgcDR7WrRzW9Q=";
  };
  "weir-instance-0.0.0" = {
    rev = "ebe2035751ebdc9de8822d6acf0026041dcc35bb";
    hash = "sha256-Yhf0maaEzi58tUEvKhBD/R0/GZpOV8VgcDR7WrRzW9Q=";
  };
  "weir-resident-0.0.0" = {
    rev = "ebe2035751ebdc9de8822d6acf0026041dcc35bb";
    hash = "sha256-Yhf0maaEzi58tUEvKhBD/R0/GZpOV8VgcDR7WrRzW9Q=";
  };
  "weir-schema-0.0.0" = {
    rev = "ebe2035751ebdc9de8822d6acf0026041dcc35bb";
    hash = "sha256-Yhf0maaEzi58tUEvKhBD/R0/GZpOV8VgcDR7WrRzW9Q=";
  };
  "weir-sign-0.0.0" = {
    rev = "ebe2035751ebdc9de8822d6acf0026041dcc35bb";
    hash = "sha256-Yhf0maaEzi58tUEvKhBD/R0/GZpOV8VgcDR7WrRzW9Q=";
  };
}
