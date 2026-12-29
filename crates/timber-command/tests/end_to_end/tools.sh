#!/bin/sh
# The binary tier but for its `live` runs, from the workspace's root. The tests
# marked `#[ignore]` need a sluice that holds b1af29aaf: they run with the rest
# where TIMBER_TOOLS_SLUICE names one, and where it lacks that they are left
# out, each told by its name as ignored and counted so, after a line that says
# which sluice was given. Where it is unset they run and fail naming it, as
# each test of sluice does.
set -eu

here=crates/timber-command/tests/end_to_end
sluice=${TIMBER_TOOLS_SLUICE:-}

waiting=--include-ignored
if [ -n "$sluice" ]; then
  lacks=0
  sh "$here/scratch/sluice-names-results.sh" "$sluice" || lacks=$?
  case $lacks in
  0) ;;
  1)
    waiting=
    echo "not run: each test below told as ignored needs a sluice that holds b1af29aaf," \
      "and was given $("$sluice" --version), $sluice"
    ;;
  *) exit "$lacks" ;;
  esac
fi

exec cargo test -p timber-command --features tools --test end_to_end -- \
  --skip live:: ${waiting:+"$waiting"}
