#!/bin/sh
# A RUSTC_WRAPPER that runs the compiler and logs its peak memory and time.
#
# Usage, from the workspace root (see docs/ui-crates.md):
#
#   RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/test.log \
#       cargo test --workspace --locked --no-run -j3
#   RUSTC_WRAPPER="$PWD/scripts/rustc-peak-rss.sh" KOOPAGIT_RSS_LOG=/tmp/clippy.log \
#       cargo clippy --workspace --all-targets --locked -j3 -- -D warnings
#   sort -t "$(printf '\t')" -k3 -n -r /tmp/test.log | head
#
# Each compiler call appends one tab-separated line to $KOOPAGIT_RSS_LOG:
#
#   <crate name> <test|lib> <peak resident memory in MB> <wall time in seconds>
#
# "test" means the call had `--test` (a test harness build). Without
# KOOPAGIT_RSS_LOG the script only runs the command and logs nothing. Under
# `cargo clippy`, cargo passes `clippy-driver` as the command, so the same
# script measures clippy.
#
# The command's stdout, stderr and exit code pass through unchanged: cargo reads
# the compiler's messages from them. The measurement uses /usr/bin/time: the
# BSD one on macOS (`-l`), GNU time on Linux (`-f`).

if [ -z "$KOOPAGIT_RSS_LOG" ]; then
    exec "$@"
fi

# Without /usr/bin/time (GNU time is not installed on every Linux), run the
# command unmeasured rather than fail every compile.
if [ ! -x /usr/bin/time ]; then
    exec "$@"
fi

crate=""
kind="lib"
prev=""
for arg in "$@"; do
    if [ "$prev" = "--crate-name" ]; then
        crate="$arg"
    fi
    if [ "$arg" = "--test" ]; then
        kind="test"
    fi
    prev="$arg"
done

# Cargo also calls the wrapper to ask the compiler for its version and
# targets. Those calls have no crate name and are not worth a line.
if [ -z "$crate" ]; then
    exec "$@"
fi

stats=$(mktemp "${TMPDIR:-/tmp}/rustc-peak-rss.XXXXXX") || exec "$@"
case "$(uname -s)" in
Darwin)
    /usr/bin/time -l -o "$stats" "$@"
    status=$?
    # "<s> real <s> user <s> sys" and "<bytes>  maximum resident set size".
    line=$(awk '/ real / { secs = $1 }
        /maximum resident set size/ { mb = $1 / 1048576 }
        END { printf "%.0f\t%.1f", mb, secs }' "$stats")
    ;;
*)
    /usr/bin/time -f '%M %e' -o "$stats" "$@"
    status=$?
    # The last line is "<kilobytes> <seconds>"; GNU time puts a line about a
    # non-zero exit status above it.
    line=$(tail -n 1 "$stats" | awk '{ printf "%.0f\t%.1f", $1 / 1024, $2 }')
    ;;
esac
rm -f "$stats"

printf '%s\t%s\t%s\n' "$crate" "$kind" "$line" >>"$KOOPAGIT_RSS_LOG"
exit "$status"
