#!/bin/sh
# Whether the sluice at $1 names each signed result of a run in its landing
# commit, as sluice's b1af29aaf does with the files that `[cache] push` gets:
# exits 0 where it does, and 1 where it does not. A sluice that writes the
# trailer holds its name, so the program is read and never run: a release from
# before b1af29aaf takes `[cache] push` too, so its policy cannot tell. A file
# that is no sluice exits 2, so that a wrong path or a script around a sluice
# is never taken for an old one.
set -eu

holds() { LC_ALL=C grep -aqF -e "$1" -- "$2"; }

if ! holds Sluice-Submission "$1"; then
  echo "$1 is no program of sluice's: name the program itself" >&2
  exit 2
fi
holds Sluice-Signed-Result "$1"
