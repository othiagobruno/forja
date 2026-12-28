#!/bin/sh
# The engine ready in each Forja release (docs/BUILD_PIPELINE.md, section 9.1): the program `forja` for Mac (Apple chip) and the
# players that go inside the Android and iPhone store apps. A game's pipeline downloads it and never compiles the engine.
#
#   scripts/prebuilt.sh ci <game folder> <android_release|ios_release>...
#        In a game's pipeline, from the engine cloned at the tag of a release. Downloads the ready engine of that release, checks
#        its SHA-256 and checks that it serves this game. Anything wrong stops here, before the build. Does not need Rust.
#
#   scripts/prebuilt.sh player <android_release|ios_release>
#        In the release workflow: compiles only that player, into dist/players. It does not need `forja`, so a machine does this
#        while another one compiles Forja.app.
#
#   scripts/prebuilt.sh pack <version>
#        In the release workflow: writes dist/Forja-<version>-ready-macos-arm64.tar.gz and its .sha256. It compiles what is missing:
#        FORJA=<program> is a `forja` already compiled, and FORJA_PLAYERS=<folder> has both players that `player` compiled.
set -e
cd "$(dirname "$0")/.."
export FORJA_HOME="$PWD"
mode=${1:-}
[ $# -gt 0 ] && shift
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
stop() { echo "Forja: $*" >&2; exit 1; }

case "$mode" in
ci)
    [ $# -ge 2 ] || stop "usage: scripts/prebuilt.sh ci <game folder> <android_release|ios_release>..."
    game=$(cd "$1" && pwd); shift
    [ "$(uname -sm)" = "Darwin arm64" ] || stop "the ready engine is for a Mac with Apple chip, and this machine is $(uname -sm). Choose a Mac machine in the pipeline (Codemagic: instance_type: mac_mini_m2)."
    tag=$(git describe --tags --exact-match --match 'v*' HEAD 2> /dev/null) ||
        stop "this engine ($(git rev-parse --short HEAD)) is not the one of a release, so nothing is ready for it. In FORJA_REF, write the tag of a release, like v1.2.3, and not a branch."
    repo=$(git remote get-url origin | sed -E 's#\.git/?$##; s#.*[:/]([^/:]+/[^/]+)$#\1#')
    pack=Forja-${tag#v}-ready-macos-arm64.tar.gz
    # The link of the file, and not the GitHub API: without a key, the API answers only 60 times an hour for each network.
    for f in "$pack" "$pack.sha256"; do
        curl -sSL --fail --retry 3 -o "$tmp/$f" "${FORJA_GITHUB:-https://github.com}/$repo/releases/download/$tag/$f" 2> "$tmp/why" ||
            stop "could not download $f from the release $tag of $repo ($(tr '\n' ' ' < "$tmp/why")). With error 404, that release does not have the engine ready: use another one in FORJA_REF. With any other error, run the build again."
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
player)
    export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
    # The commands of compile_android and compile_iphone (crates/forja_cli/src/mobile.rs), for the oldest systems that a game can
    # ask for. The test in crates/forja_cli/tests/prebuilt.rs fails when they are not the same.
    case "${1:-}" in
    android_release)
        t=aarch64-linux-android made=libforja_player.so
        set -- cargo ndk -t arm64-v8a -P 26 build --profile phone -p forja_player --lib ;;
    ios_release)
        t=aarch64-apple-ios made=forja_player
        export IPHONEOS_DEPLOYMENT_TARGET=15.0
        set -- cargo rustc --profile phone --target $t -p forja_player --bin forja_player -- -C strip=none ;;
    *) stop "usage: scripts/prebuilt.sh player <android_release|ios_release>" ;;
    esac
    FORJA_QUEUE_EXACT=1 sh scripts/queue.sh "$@"
    to=dist/players/$t/release
    mkdir -p "$to"
    # The .d is the list of the sources that Cargo read: `pack` checks it.
    cp "$CARGO_TARGET_DIR/$t/phone/$made" "$CARGO_TARGET_DIR/$t/phone/${made%.so}.d" "$to/"
    ls -lh "$to"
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
    sh scripts/queue.sh "$FORJA_PREBUILT/forja" prebuilt android_release ios_release --make ${FORJA_PLAYERS:+--players "$FORJA_PLAYERS"}
    pack=Forja-$1-ready-macos-arm64.tar.gz
    mkdir -p dist
    tar -czf "dist/$pack" -C "$FORJA_PREBUILT" .
    (cd dist && shasum -a 256 "$pack" > "$pack.sha256")
    ls -lh "dist/$pack"
    ;;
*)
    sed -n '2,/^set -e/{/^set -e/d;s/^# \{0,1\}//;p;}' "$0"; exit 2 ;;
esac
