#!/bin/sh
# Fila de compilacao: no maximo 2 compilacoes ao mesmo tempo no Mac, de qualquer pasta, copia ou worktree
# (pedido do usuario, 17/12/2026: "devemos rodar apenas 2 build por vez, nunca consumir tudo dos recursos do Mac").
# One build at a time, with 2 cores (user, 19/12: "todo build ta consumindo muita RAM", fan on). The other slot is for
# games and measurements, so a long build does not hold them. FORJA_FILA_BUILDS=2 allows two builds again.
#
#   scripts/queue.sh cargo test -p forja_core      espera uma vaga, roda e solta a vaga ao terminar (ou ao cair)
#   scripts/queue.sh --ver                         mostra quem esta com as vagas
#
# Toda compilacao passa por aqui: cargo build/check/test/clippy/run, cargo ndk, gradle. O check.sh, o dev.sh
# e os scripts de medida ja usam. Dentro de uma vaga (FORJA_FILA_VAGA definida) roda direto, sem esperar de
# novo. FORJA_FILA_VAGAS muda o numero de vagas (padrao 2). As vagas ficam em /tmp/forja-fila.
D=${FORJA_FILA_DIR:-/tmp/forja-fila}
N=${FORJA_FILA_VAGAS:-2}
mkdir -p "$D"

ver() {
    i=1
    while [ $i -le "$N" ]; do
        v="$D/vaga$i"
        if [ -d "$v" ]; then
            desde=$(cat "$v/desde" 2>/dev/null || echo 0)
            echo "vaga $i: $(cat "$v/quem" 2>/dev/null) (ha $(( $(date +%s) - desde )) s)"
        else
            echo "vaga $i: livre"
        fi
        i=$((i + 1))
    done
    for k in build game; do
        for f in "$D/espera-$k"/*; do
            na_fila "$f" && echo "esperando ($k): $(cat "$f" 2>/dev/null) (ha $(( $(date +%s) - $(basename "$f" | cut -d- -f1) )) s)"
        done
    done
}
# The one that made this ticket (<arrival>-<process>) is still waiting.
na_fila() { [ -f "$1" ] && case "$(ps -o command= -p "${1##*-}" 2>/dev/null)" in *queue.sh*) ;; *) false ;; esac; }

# Heavy things that run outside the queue take a slot while they are open (user, 19/12: "o pc ta travando"):
# the Android emulator and a Unity editor or import. At least 1 slot stays.
vagas() {
    n=$N
    pgrep -q qemu-system && n=$((n - 1))
    # [U]: without it, this search finds the same search of another queue running now, and a slot is lost.
    pgrep -qf '[U]nity.app/Contents/MacOS/Unity' && n=$((n - 1))
    [ $n -lt 1 ] && n=1
    echo $n
}

[ "$1" = "--ver" ] && { ver; echo "vagas agora: $(vagas) de $N (emulador e Unity abertos ocupam uma cada)"; exit 0; }
[ $# -gt 0 ] || { echo "uso: scripts/queue.sh comando... | scripts/queue.sh --ver" >&2; exit 2; }
typed="$*"
# Cores of each build, also for a build inside a script. CARGO_BUILD_JOBS=4 before the command asks for more.
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

# Debug commands with `-p` use the same pieces as the whole project. `-p forja_player` alone gives other features to
# about 20 small crates, and Cargo compiles Bevy once more just for that command (docs/BENCH.md, "Agents' builds and
# tests"). With forja_editor and forja_cli in the selection the features are the ones of the whole project, so nothing is
# compiled twice; the target flags keep the command doing only what was asked. Release, phone and other features stay as
# typed, and so does everything with FORJA_QUEUE_EXACT=1 (to measure the player that ships).
tests_of() {
    if grep -q '^autotests = false' "$1/Cargo.toml"; then
        sed -n '/^\[\[test\]\]/,/^name/s/^name = "\(.*\)"/--test \1/p' "$1/Cargo.toml"
    else
        for f in "$1"/tests/*.rs; do [ -f "$f" ] && echo "--test $(basename "$f" .rs)"; done
    fi
}
if [ "$1" = cargo ] && [ -z "$FORJA_QUEUE_EXACT" ] && [ -f crates/forja_editor/Cargo.toml ]; then
    kind=""; crates=""; pick=""; all=""; next=""
    case "$2" in build|b) kind=build ;; run|r) kind=run ;; test|t) kind=test ;; check|c|clippy) kind=check ;; esac
    for a in "$@"; do
        [ -z "$next" ] || { crates="$crates $a"; next=""; continue; }
        case "$a" in
            --) break ;;
            -p|--package) next=1 ;;
            --package=*) crates="$crates ${a#*=}" ;;
            -p?*) crates="$crates ${a#-p}" ;;
            --lib|--bin|--bin=*|--test|--test=*|--example|--example=*) pick=1 ;;
            --all-targets|--tests) all=1 ;;
            --release|-r|--profile*|--target|--target=*|-F*|--features*|--all-features|--no-default-features) kind="" ;;
            --manifest-path*|--workspace|--all|--exclude*|--doc|--bins|--examples|--bench*) kind="" ;;
        esac
    done
    for c in $crates; do [ -f "crates/$c/Cargo.toml" ] || kind=""; done
    if [ -n "$kind" ] && [ -n "$crates" ]; then
        add=""; want=""
        for c in $crates; do
            [ $kind = run ] || add="$add -p $c"
            [ -z "$pick" ] || continue
            case "$c" in forja_cli) bin=forja ;; *) bin=$c ;; esac
            [ -f "crates/$c/src/lib.rs" ] && [ $kind != run ] && case "$want" in *--lib*) ;; *) want="$want --lib" ;; esac
            [ -f "crates/$c/src/main.rs" ] && want="$want --bin $bin"
            [ $kind = test ] || [ -n "$all" ] && want="$want $(tests_of "crates/$c")"
        done
        if [ $kind != run ]; then
            for c in forja_editor forja_cli; do case "$crates " in *" $c "*) ;; *) add="$add -p $c" ;; esac; done
            [ $kind = check ] && [ -n "$all" ] && want="$want --profile test"
        fi
        n=$#; next=""; put=1
        while [ $n -gt 0 ]; do
            a=$1; shift; n=$((n - 1))
            if [ -n "$put" ]; then
                [ -z "$next" ] || { next=""; continue; }
                case "$a" in
                    -p|--package) next=1; continue ;;
                    --package=*|-p?*|--all-targets|--tests) continue ;;
                    --) put=""; set -- "$@" $add $want ;;
                esac
            fi
            set -- "$@" "$a"
        done
        [ -z "$put" ] || set -- "$@" $add $want
        echo "fila: com as pecas do projeto inteiro (nada compila duas vezes): $*" >&2
    fi
fi
# Release of the engine: its two big crates in 16 pieces instead of 1. A player after an engine change takes 4.1 GB instead
# of 6.4 and 301 s instead of 355; in the game the CPU is the same (+0.4%), and only the skeletons cost more, up to 0.2 ms a
# frame. What ships stays in 1 piece: make-app.sh, the phone and exported builds, and FORJA_QUEUE_EXACT=1.
if [ "$1" = cargo ] && [ -z "$FORJA_QUEUE_EXACT" ] && [ -f crates/forja_runtime/Cargo.toml ]; then
    release=""
    case "$2" in build|b|run|r|test|t)
        for a in "$@"; do case "$a" in --) break ;; --release|-r) release=${release:-1} ;; --target|--target=*) release=0 ;; esac; done ;;
    esac
    if [ "$release" = 1 ]; then
        kind=$2; shift 2
        for c in forja_runtime forja_core; do set -- --config "profile.release.package.$c.codegen-units=16" "$@"; done
        set -- cargo "$kind" "$@"
        echo "fila: release em 16 pecas, gasta menos memoria (FORJA_QUEUE_EXACT=1 compila como o que vai para o jogador)" >&2
    fi
fi

# The first build of a new clone takes Bevy and the libraries already compiled from the folder of scripts/warm.sh, sharing
# the disk: seconds instead of 17 minutes of CPU. Only our crates are compiled. Nothing there, or another disk: as always.
take_compiled() {
    [ -f crates/forja_runtime/Cargo.toml ] || return 0
    warm=${FORJA_WARM:-$HOME/Library/Caches/forja-warm}/1
    to=${CARGO_TARGET_DIR:-target}
    kinds=debug
    case " $* " in *" --release "*|*" -r "*) kinds=release ;; esac
    for a in "$@"; do case "$a" in *.sh|*.py) grep -q -e --release "$a" 2>/dev/null && kinds="debug release" ;; esac; done
    for k in $kinds; do
        [ -d "$warm/target/$k/build" ] && [ ! -e "$to/$k/build" ] || continue
        echo "fila: pasta nova, o Bevy e as bibliotecas ja compilados vem de $warm ($k)" >&2
        mkdir -p "$to/$k" && tmutil addexclusion "$to" 2>/dev/null
        # With the lock of that folder, so nothing comes half compiled. Whole or not at all: it gets its name at the end.
        lockf -k "$warm.lock" sh -c 'mkdir "$1" && cd "$0" && ls | grep -v "^forja_" | tr "\n" "\0" | xargs -0 -J % cp -cRp % "$1/"' \
            "$warm/target/$k/build" "$(cd "$to/$k" && pwd)/taking.$$" 2>/dev/null && mv "$to/$k/taking.$$" "$to/$k/build"
    done
    return 0
}

# A script that holds a slot calls `cargo` by itself, and these rules are for that too: before, each `-p` in a script compiled
# the engine once more and its release took 6.4 GB. The script finds in_slot/cargo first, which comes back here, and only
# then the real one runs.
real=$(printf %s "$PATH" | tr : '\n' | grep -v '/scripts/in_slot$' | paste -sd : -)
[ "$1" = cargo ] && PATH=$real || PATH=$(cd "$(dirname "$0")" && pwd)/in_slot:$real
export PATH
[ -n "$FORJA_FILA_VAGA" ] && { take_compiled "$@"; exec "$@"; }

# Builds use only the first slot(s); everything else uses the ones after it. With 1 slot left, both share it.
B=${FORJA_FILA_BUILDS:-1}
case "$*" in *cargo*|*gradle*|*check.sh*|*warm.sh*|*make-app.sh*) tipo=build ;; *) tipo=game ;; esac
# A script that compiles is a build too, even when the command does not say so. Not with --no-build.
case " $* " in *" --no-build "*|*" --sem-build "*) ;; *)
    for a in "$@"; do
        case "$a" in *queue.sh) ;; *.sh|*.py) grep -qE "(cargo|gradlew?)['\" ]|check\.sh|warm\.sh|make-app\.sh" "$a" 2>/dev/null && tipo=build ;; esac
    done ;;
esac

# Games without a window (`forja run` and the engine tests) use 2 threads: same report, less CPU and not slower
# (docs/BENCH.md, "Agents' builds and tests"). Measurements keep every core. FORJA_THREADS=0 turns the limit off.
case "$*" in *bench*|*lightweight*) ;; *) export FORJA_THREADS="${FORJA_THREADS:-2}" ;; esac

# The process that holds this slot, or the build that it started, is alive. Only shell built-ins: looking costs nothing.
ocupada() {
    p=""; f=""
    { read -r p < "$1/pid"; read -r f < "$1/filho"; } 2>/dev/null
    { [ -n "$p" ] && kill -0 "$p" 2>/dev/null; } || { [ -n "$f" ] && kill -0 "$f" 2>/dev/null; }
}

quem="$(basename "$PWD"): $typed"
esperou=0
aviso=0
# First come, first served: each one waiting has a ticket, and only the oldest of its kind (build or game) looks for a
# slot. Before, a build that had just arrived could pass others waiting for 10 minutes.
senha="$D/espera-$tipo/$(date +%s)-$$"
while :; do
    [ -f "$senha" ] || { mkdir -p "$D/espera-$tipo"; echo "$quem" > "$senha"; }
    for f in "$D/espera-$tipo"/*; do
        [ "$f" = "$senha" ] && break
        # Left without its turn (killed): the ticket goes away.
        na_fila "$f" && break
        rm -f "$f"
    done
    # The first in line looks every second, so a short game does not leave the slot empty for long.
    n=0
    passo=3
    if [ "$f" = "$senha" ]; then
        passo=1
        [ $tipo = build ] && { i=1; fim=$B; } || { i=$((B + 1)); fim=$N; }
        livre=1
        while [ $i -le "$fim" ]; do
            ocupada "$D/vaga$i" || { livre=1; break; }
            livre=""
            i=$((i + 1))
        done
        [ -z "$livre" ] || n=$(vagas)
    fi
    i=1
    fim=$n
    if [ "$n" -gt "$B" ]; then
        [ $tipo = build ] && fim=$B || i=$((B + 1))
    fi
    while [ $i -le "$fim" ]; do
        v="$D/vaga$i"
        if mkdir "$v" 2>/dev/null; then
            echo $$ > "$v/pid"; echo "$quem" > "$v/quem"; date +%s > "$v/desde"
            rm -f "$senha"
            [ $esperou -gt 0 ] && echo "fila: vaga $i livre depois de $esperou s" >&2
            trap 'rm -rf "$v"' EXIT
            trap 'rm -rf "$v"; exit 130' INT TERM HUP
            [ $tipo = game ] || take_compiled "$@"
            # The command writes its own number too: when the queue is killed (an agent's command that took too long),
            # the slot stays taken until the build itself ends.
            FORJA_FILA_VAGA=$i sh -c 'echo $$ > "$0/filho"; exec "$@"' "$v" "$@"
            st=$?
            rm -rf "$v"
            trap - EXIT INT TERM HUP
            exit $st
        fi
        # Vaga de quem ja morreu (processo caiu sem soltar) volta a ficar livre.
        p=$(cat "$v/pid" 2>/dev/null)
        f=$(cat "$v/filho" 2>/dev/null || echo "$p")
        criada=$(stat -f %m "$v" 2>/dev/null || date +%s)
        if { [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null && ! kill -0 "$f" 2>/dev/null; } || { [ -z "$p" ] && [ $(( $(date +%s) - criada )) -gt 60 ]; }; then
            rm -rf "$v"
            continue
        fi
        i=$((i + 1))
    done
    if [ $esperou -ge $aviso ]; then
        aviso=$((esperou + 120))
        echo "fila: esperando vaga de $tipo (1 build por vez; emulador e Unity contam) para: $*" >&2
        ver >&2
    fi
    sleep $passo
    esperou=$((esperou + passo))
done
