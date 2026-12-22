#!/bin/sh
# Fila de compilacao: no maximo 2 compilacoes ao mesmo tempo no Mac, de qualquer pasta, copia ou worktree
# (pedido do usuario, 17/12/2026: "devemos rodar apenas 2 build por vez, nunca consumir tudo dos recursos do Mac").
# One build at a time, with 2 cores (user, 19/12: "todo build ta consumindo muita RAM", fan on). The other slot is for
# games and measurements, so a long build does not hold them. FORJA_FILA_BUILDS=2 allows two builds again.
# A script that holds the build slot and only waits (for a fix, a file, the clock) while a build waits in line gives it the
# slot after FORJA_QUEUE_IDLE seconds (60), and its own next build takes the slot back before anyone else (pass_on, back).
#
#   scripts/queue.sh cargo test -p forja_core      espera uma vaga, roda e solta a vaga ao terminar (ou ao cair)
#   scripts/queue.sh --ver                         mostra quem esta com as vagas
#
# Toda compilacao passa por aqui: cargo build/check/test/clippy/run, cargo ndk, gradle. O check.sh, o dev.sh
# e os scripts de medida ja usam. Dentro de uma vaga (FORJA_FILA_VAGA definida) roda direto, sem esperar de
# novo. FORJA_FILA_VAGAS muda o numero de vagas (padrao 2). As vagas ficam em /tmp/forja-fila.
D=${FORJA_FILA_DIR:-/tmp/forja-fila}
N=${FORJA_FILA_VAGAS:-2}
# Builds use only the first slot(s); everything else uses the ones after it. With 1 slot left, both share it.
B=${FORJA_FILA_BUILDS:-1}
IDLE=${FORJA_QUEUE_IDLE:-60}
mkdir -p "$D"

# The process that holds this slot, or the build that it started, is alive. Only shell built-ins: looking costs nothing.
ocupada() {
    p=""; f=""
    { read -r p < "$1/pid"; read -r f < "$1/filho"; } 2>/dev/null
    { [ -n "$p" ] && kill -0 "$p" 2>/dev/null; } || { [ -n "$f" ] && kill -0 "$f" 2>/dev/null; }
}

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
    for l in "$D"/lent-*; do
        [ -d "$l" ] || continue
        if ocupada "$l"; then echo "passed on: $(cat "$l/quem" 2>/dev/null) (it only waited; its next build comes first)"; else rm -rf "$l"; fi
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

# Bevy and the libraries are compiled once for the whole Mac: a folder where Cargo would compile them again (a new clone, or
# a change in third_party/ that came with a pull) takes them from a folder that has them. See scripts/share_compiled.py.
take_compiled() {
    [ "$1" = cargo ] && [ -f crates/forja_runtime/Cargo.toml ] && command -v python3 > /dev/null || return 0
    python3 "$(dirname "$0")/share_compiled.py" "$@"
    return 0
}

# A script that holds a slot calls `cargo` by itself, and these rules are for that too: before, each `-p` in a script compiled
# the engine once more and its release took 6.4 GB. The script finds in_slot/cargo first, which comes back here, and only
# then the real one runs.
real=$(printf %s "$PATH" | tr : '\n' | grep -v '/scripts/in_slot$' | paste -sd : -)
[ "$1" = cargo ] && PATH=$real || PATH=$(cd "$(dirname "$0")" && pwd)/in_slot:$real
export PATH

# Everything under the process $1 only waits: shells, sleep, git and small text tools. Not a build, a test or a game.
# ps writes the name of a process that is starting or ending in parentheses, like (git).
waits() {
    kill -0 "$1" 2>/dev/null || return 1
    ps -axo pid=,ppid=,comm= | awk -v r="$1" '
        { up[$1] = $2; name[$1] = $3 }
        END {
            for (q in up) {
                x = q; k = 0
                while (x != r && (x in up) && x > 1 && k < 99) { x = up[x]; k++ }
                if (x != r) continue
                n = name[q]; sub(/.*\//, "", n); gsub(/^[(]|[)]$/, "", n)
                if (n !~ /^(sh|bash|dash|zsh|sleep|git|git-[a-z-]+|ssh|cat|tee|grep|sed|awk|date|head|tail|tr|wc|cut|sort|uniq|expr|test|ls|stat|readlink|dirname|basename|env|printf|echo|true|false|xargs)$/) exit 1
            }
        }'
}
# Some slot is held by the queue $1.
mine() {
    for ms in "$D"/vaga*; do
        mp=""; { read -r mp < "$ms/pid"; } 2>/dev/null
        [ "$mp" = "$1" ] && return 0
    done
    return 1
}
# Moves aside the slot $1 of a script that only waits ($2 its queue, $3 the script), so that the oldest build in line takes
# it. The lock `moving` keeps this from crossing with that script ending at the same moment (free_mine).
pass_on() {
    if [ -d "$1/moving" ] && [ $(( $(date +%s) - $(stat -f %m "$1/moving" 2>/dev/null || date +%s) )) -gt 10 ]; then rmdir "$1/moving" 2>/dev/null; fi
    mkdir "$1/moving" 2>/dev/null || return 1
    pp=""; { read -r pp < "$1/pid"; } 2>/dev/null
    if [ "$pp" = "$2" ] && waits "$3"; then
        rm -rf "$D/lent-$2"
        mv "$1" "$D/lent-$2" 2>/dev/null && { rmdir "$D/lent-$2/moving"; return 0; }
    fi
    rmdir "$1/moving" 2>/dev/null
    return 1
}
# The oldest build in line looks every 5 s whether a build slot is held by a script that only waits. Only a slot taken by
# this version of the queue (the mark `lends`) is passed on: an older one would free the slot of the next command when its
# script ends.
idle_build() {
    [ $((esperou % 5)) -eq 0 ] || return 1
    ii=1
    while [ $ii -le "$B" ]; do
        iv="$D/vaga$ii"; ip=""; ic=""
        { read -r ip < "$iv/pid"; read -r ic < "$iv/filho"; } 2>/dev/null
        if [ -f "$iv/lends" ] && [ -n "$ic" ] && waits "$ic"; then
            now=$(date +%s)
            [ "$watched" = "$ii.$ip.$ic" ] || { watched="$ii.$ip.$ic"; since=$now; }
            [ $((now - since)) -ge "$IDLE" ] || return 1
            pass_on "$iv" "$ip" "$ic" || return 1
            echo "queue: build slot $ii passed on: $(cat "$D/lent-$ip/quem" 2>/dev/null) only waited for $((now - since)) s, and takes it back first when it builds again" >&2
            echo "$now passed on after $((now - since)) s: $(cat "$D/lent-$ip/quem" 2>/dev/null) -> $quem" >> "$D/log"
            watched=""
            return 0
        fi
        [ "${watched%%.*}" = "$ii" ] && watched=""
        ii=$((ii + 1))
    done
    return 1
}
# Waits in line (ticket $senha, kind $tipo) until a slot is free and makes its directory: $v, number $i. First come, first
# served: each one waiting has a ticket, and only the oldest of its kind looks for a slot. Before, a build that had just
# arrived could pass others waiting for 10 minutes. With $1, the queue of a script whose slot was passed on, it stops without
# a slot when that script holds one again (two of its builds came back at the same time).
turn() {
    esperou=0; aviso=0; watched=""; since=0
    while :; do
        if [ -n "$1" ] && mine "$1"; then rm -f "$senha"; return 1; fi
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
            [ -z "$livre" ] && [ $tipo = build ] && idle_build && livre=1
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
                rm -f "$senha"
                [ $esperou -gt 0 ] && echo "fila: vaga $i livre depois de $esperou s" >&2
                return 0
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
            echo "fila: esperando vaga de $tipo (1 build por vez; emulador e Unity contam) para: $typed" >&2
            ver >&2
        fi
        sleep $passo
        esperou=$((esperou + passo))
    done
}
# This script held a build slot and only waited, so the slot went to the oldest build in line (pass_on). Its next build or
# game takes it back before anyone else: it waits only for the command that has the slot now.
back() {
    h=${FORJA_QUEUE_HOLDER:-}
    { [ -n "$h" ] && ! mine "$h"; } || return 0
    bt=$(date +%s)
    tipo=build
    quem=$(cat "$D/lent-$h/quem" 2>/dev/null || echo "$(basename "$PWD"): $typed")
    senha="$D/espera-build/${FORJA_QUEUE_ARRIVED:-0}-$$"
    echo "queue: this script only waited for more than $IDLE s with the build slot, so it went to the next build in line; it comes back first" >&2
    turn "$h" || return 0
    echo "$h" > "$v/pid"; echo "$quem" > "$v/quem"; date +%s > "$v/desde"; echo "${FORJA_QUEUE_CHILD:-$$}" > "$v/filho"
    echo "${FORJA_QUEUE_ARRIVED:-0}" > "$v/lends"
    rm -rf "$D/lent-$h"
    echo "$(date +%s) back after $(( $(date +%s) - bt )) s: $quem" >> "$D/log"
    echo "queue: the build slot came back after $(( $(date +%s) - bt )) s" >&2
}
# Frees the slot that this queue holds, wherever it is now, under the lock of pass_on: a slot passed on while this command
# was ending is someone else's now, and it stays.
free_mine() {
    for fs in "$D"/vaga*; do
        fp=""; { read -r fp < "$fs/pid"; } 2>/dev/null
        [ "$fp" = $$ ] || continue
        fk=0
        until mkdir "$fs/moving" 2>/dev/null || [ $fk -ge 20 ]; do sleep 0.1; fk=$((fk + 1)); done
        fp=""; { read -r fp < "$fs/pid"; } 2>/dev/null
        if [ "$fp" = $$ ]; then rm -rf "$fs"; else rmdir "$fs/moving" 2>/dev/null; fi
    done
    rm -rf "$D/lent-$$"
}

# Inside a slot the command runs at once, unless the slot was passed on while the script only waited (back).
[ -n "$FORJA_FILA_VAGA" ] && { back; take_compiled "$@"; exec "$@"; }

# `forja build` compiles the app, for a phone or a computer: it is a build. `forja textures` too: 2 cores for minutes the first
# time. Before, they held the slot of the games.
forja_build() {
    [ "$(basename "$1")" = forja ] || return 1
    shift
    while [ $# -gt 0 ]; do
        case "$1" in -p|--project) shift; [ $# -gt 0 ] && shift ;; -*) shift ;; build|textures|prebuilt) return 0 ;; *) return 1 ;; esac
    done
    return 1
}
case "$*" in *cargo*|*gradle*|*check.sh*|*warm.sh*|*make-app.sh*) tipo=build ;; *) tipo=game; forja_build "$@" && tipo=build ;; esac
# A script that compiles is a build too, even when the command does not say so. Not with --no-build.
case " $* " in *" --no-build "*|*" --sem-build "*) ;; *)
    for a in "$@"; do
        case "$a" in *queue.sh) ;; *.sh|*.py) grep -qE "(cargo|gradlew?)['\" ]|check\.sh|warm\.sh|make-app\.sh" "$a" 2>/dev/null && tipo=build ;; esac
    done ;;
esac

# Games without a window (`forja run` and the engine tests) use 2 threads: same report, less CPU and not slower
# (docs/BENCH.md, "Agents' builds and tests"). Measurements keep every core. FORJA_THREADS=0 turns the limit off.
case "$*" in *bench*|*lightweight*) ;; *) export FORJA_THREADS="${FORJA_THREADS:-2}" ;; esac

quem="$(basename "$PWD"): $typed"
arrived=$(date +%s)
senha="$D/espera-$tipo/$arrived-$$"
turn
echo $$ > "$v/pid"; echo "$quem" > "$v/quem"; date +%s > "$v/desde"
# Only a build passes its slot on while it waits: a game may be measuring, and its quiet moments are part of it.
[ $tipo = build ] && echo "$arrived" > "$v/lends"
trap 'free_mine' EXIT
trap 'free_mine; exit 130' INT TERM HUP
[ $tipo = game ] || take_compiled "$@"
# The command writes its own number too: when the queue is killed (an agent's command that took too long), the slot stays
# taken until the build itself ends. What it runs finds this queue in FORJA_QUEUE_HOLDER (back).
FORJA_FILA_VAGA=$i FORJA_QUEUE_HOLDER=$$ FORJA_QUEUE_ARRIVED=$arrived sh -c 'echo $$ > "$0/filho"; FORJA_QUEUE_CHILD=$$; export FORJA_QUEUE_CHILD; exec "$@"' "$v" "$@"
st=$?
free_mine
trap - EXIT INT TERM HUP
exit $st
