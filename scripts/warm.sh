#!/bin/sh
# Your commit (HEAD), without the edits that nobody committed yet, in one folder that stays compiled. A new copy of the
# project compiles everything from zero: 17 minutes of CPU (docs/BENCH.md, "Agents' builds and tests").
#
#   scripts/warm.sh                        checks the commit (scripts/check.sh)
#   scripts/warm.sh cargo test -p ...      runs this on it instead
#   scripts/warm.sh --copy <new folder>    a folder of your own, on the newest main and already compiled
#
# The folder is ~/Library/Caches/forja-warm (or FORJA_WARM), one for each slot of the queue. It is only a cache: what a
# command changes there goes away, and deleting it is safe.
set -e
here=$(cd "$(dirname "$0")/.." && pwd)
to=""
if [ "${1:-}" = --copy ]; then
    to=${2:-}
    case "$to" in ""|/*) ;; *) to=$PWD/$to ;; esac
    [ -n "$to" ] && [ ! -e "$to" ] || { echo "usage: scripts/warm.sh --copy <folder that does not exist yet>" >&2; exit 2; }
    set -- --copy "$to"
fi
cd "$here"
# A command takes a slot of the queue. A copy compiles nothing, so it does not wait in that line.
[ -n "$to" ] || [ -n "${FORJA_FILA_VAGA:-}" ] || exec sh scripts/queue.sh sh scripts/warm.sh "$@"
cache=$HOME/.cache
[ ! -d "$HOME/Library/Caches" ] || cache=$HOME/Library/Caches
warm=${FORJA_WARM:-$cache/forja-warm}/${FORJA_FILA_VAGA:-1}

# One at a time in the folder, so nobody copies it half compiled. The system lets go when the command ends, in any way.
if [ -z "${FORJA_WARM_MINE:-}" ]; then
    mkdir -p "$(dirname "$warm")"
    # The Mac has lockf, Linux has flock.
    if command -v lockf > /dev/null; then lock="lockf -k"; now="-t 0"; else lock=flock; now=-n; fi
    $lock $now "$warm.lock" true 2> /dev/null || echo "warm.sh: another command is using $warm, waiting for it to end" >&2
    export FORJA_WARM_MINE=1
    exec $lock "$warm.lock" sh scripts/warm.sh "$@"
fi
unset FORJA_WARM_MINE

# On the Mac the copy shares the disk with the original until a file changes. The dates stay, so Cargo sees nothing new.
light_copy() { cp -cRp "$1/." "$2" 2> /dev/null || cp -Rp "$1/." "$2"; }
# In a copied folder git thinks that every file changed and would write them all again: new dates, and Cargo compiles
# everything. Looking at them first keeps the ones that are the same.
go_to() { git update-index -q --refresh > /dev/null || true; git checkout -q --force "$@"; }

if [ -n "$to" ]; then
    if [ -d "$warm/.git" ]; then light_copy "$warm" "$to"; else git clone -q --no-checkout "$here" "$to"; fi
    cd "$to"
    git remote set-url origin "$(git -C "$here" remote get-url origin)"
    git fetch -q origin main
    go_to -B main FETCH_HEAD
    # Tests and tools that open files of the project keep its path inside them (the compiler writes down which ones):
    # they would still read the old folder. Cargo compiles only these again.
    grep -rl --include='*.d' '^# env-dep:CARGO_.*=/' target/*/build/forja_*/*/out 2> /dev/null | while read -r f; do
        rm -rf "${f%/out/*}/fingerprint"
    done
    git branch -q --set-upstream-to=origin/main
    echo "$to: main at $(git log -1 --format='%h %s')"
    [ -d target ] || echo "nothing compiled yet: run scripts/warm.sh once, and the next copies come compiled"
    exit
fi

[ -d "$warm/.git" ] || git clone -q --no-checkout "$here" "$warm"
# The texture tool is not in git, and its test only runs where it is.
[ -e "$warm/tools" ] || [ ! -d tools ] || light_copy "$here/tools" "$warm/tools"
cd "$warm"
git fetch -q "$here" HEAD
go_to --detach FETCH_HEAD
echo "== $(git log -1 --format='%h %s') in $warm" >&2
[ $# -gt 0 ] || set -- sh scripts/check.sh
exec sh scripts/queue.sh "$@"
