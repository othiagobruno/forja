#!/bin/sh
# The engine ready in each Forja release (docs/BUILD_PIPELINE.md, section 9.1): the program `forja` for Mac (Apple chip) and the
# players that go inside the Android and iPhone store apps. A game's pipeline downloads it and never compiles the engine.
#
#   scripts/prebuilt.sh ci <game folder> <android_release|ios_release>...
#        In a game's pipeline, from the engine cloned at the tag of a release. Downloads the ready engine of that release, checks
#        its SHA-256 and checks that it serves this game. Anything wrong stops here, before the build. Does not need Rust.
#        FORJA_ENGINE_TOKEN: a token that can read the repository, while it is private.
#
#   scripts/prebuilt.sh pack <version>
#        In the release workflow: compiles it all and writes dist/Forja-<version>-ready-macos-arm64.tar.gz and its .sha256.
#        FORJA=<program> uses a `forja` that is already compiled.
set -e
cd "$(dirname "$0")/.."
export FORJA_HOME="$PWD"
mode=${1:-}
[ $# -gt 0 ] && shift
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
stop() { echo "Forja: $*" >&2; exit 1; }

# get <address> <kind of answer> <file>. The token goes through stdin: it does not show in the list of programs or in the log.
get() {
    { [ -z "${FORJA_ENGINE_TOKEN:-}" ] || printf 'header = "Authorization: Bearer %s"\n' "$FORJA_ENGINE_TOKEN"; } |
        curl -sSL --fail --retry 3 --config - -H "Accept: $2" -o "$3" "$1"
}

case "$mode" in
ci)
    [ $# -ge 2 ] || stop "usage: scripts/prebuilt.sh ci <game folder> <android_release|ios_release>..."
    game=$(cd "$1" && pwd); shift
    [ "$(uname -sm)" = "Darwin arm64" ] || stop "the ready engine is for a Mac with Apple chip, and this machine is $(uname -sm). Choose a Mac machine in the pipeline (Codemagic: instance_type: mac_mini_m2)."
    tag=$(git describe --tags --exact-match --match 'v*' HEAD 2> /dev/null) ||
        stop "this engine ($(git rev-parse --short HEAD)) is not the one of a release, so nothing is ready for it. In FORJA_REF, write the tag of a release, like v1.2.3, and not a branch."
    repo=$(git remote get-url origin | sed -E 's#\.git/?$##; s#.*[:/]([^/:]+/[^/]+)$#\1#')
    api=${FORJA_GITHUB_API:-https://api.github.com}/repos/$repo/releases
    get "$api/tags/$tag" application/vnd.github+json "$tmp/release" 2> "$tmp/why" ||
        stop "could not read the release $tag of $repo ($(tr '\n' ' ' < "$tmp/why")). Check that the release exists and that FORJA_ENGINE_TOKEN can read this repository (Contents: read-only)."
    pack=Forja-${tag#v}-ready-macos-arm64.tar.gz
    for f in "$pack" "$pack.sha256"; do
        id=$(python3 -c 'import json, sys
print(next((a["id"] for a in json.load(open(sys.argv[1]))["assets"] if a["name"] == sys.argv[2]), ""))' "$tmp/release" "$f")
        [ -n "$id" ] || stop "the release $tag has no file $f. Use a release that has the engine ready."
        get "$api/assets/$id" application/octet-stream "$tmp/$f" || stop "could not download $f from the release $tag. Run the build again."
    done
    (cd "$tmp" && shasum -a 256 -c "$pack.sha256" > /dev/null 2>&1) || stop "$pack does not match its SHA-256. Run the build again."
    to=${FORJA_PREBUILT:-$HOME/.forja/ready}
    rm -rf "$to"
    mkdir -p "$to"
    tar -xzf "$tmp/$pack" -C "$to"
    export FORJA_PREBUILT="$to"
    "$to/forja" -p "$game" prebuilt "$@"
    # The next steps of the pipeline see these: Codemagic reads CM_ENV, GitHub Actions reads GITHUB_ENV.
    for e in "${CM_ENV:-}" "${GITHUB_ENV:-}"; do
        [ -z "$e" ] || printf 'FORJA=%s\nFORJA_HOME=%s\nFORJA_PREBUILT=%s\n' "$to/forja" "$FORJA_HOME" "$to" >> "$e"
    done
    echo "Forja $tag ready, nothing to compile"
    ;;
pack)
    [ $# -eq 1 ] || stop "usage: scripts/prebuilt.sh pack <version>"
    [ -z "$(git status --porcelain)" ] || stop "there are changes that nobody committed. The ready engine has to be the one of a commit."
    export PATH="$HOME/.cargo/bin:$PATH" FORJA_PREBUILT="$tmp/ready"
    mkdir "$FORJA_PREBUILT"
    if [ -z "${FORJA:-}" ]; then
        FORJA_QUEUE_EXACT=1 sh scripts/queue.sh cargo build --release -p forja_cli
        FORJA=${CARGO_TARGET_DIR:-target}/release/forja
    fi
    cp "$FORJA" "$FORJA_PREBUILT/forja"
    sh scripts/queue.sh "$FORJA_PREBUILT/forja" prebuilt android_release ios_release --make
    pack=Forja-$1-ready-macos-arm64.tar.gz
    mkdir -p dist
    tar -czf "dist/$pack" -C "$FORJA_PREBUILT" .
    (cd dist && shasum -a 256 "$pack" > "$pack.sha256")
    ls -lh "dist/$pack"
    ;;
*)
    sed -n '2,/^set -e/{/^set -e/d;s/^# \{0,1\}//;p;}' "$0"; exit 2 ;;
esac
