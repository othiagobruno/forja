#!/usr/bin/env python3
"""Bevy and the libraries are compiled once for the whole Mac, not once in each folder.

A folder where Cargo would compile them again (a new clone, or a change in third_party/ that came with a pull) takes the
compiled pieces of another folder that made them from the same source: the one of scripts/warm.sh, or one that compiled
lately. They share the disk: seconds instead of 17 minutes of CPU, and then only our crates are compiled. When nobody has
them, on another disk, or on a computer that is not a Mac, Cargo compiles, as always.

scripts/queue.sh calls it before each `cargo`, with the whole command: share_compiled.py cargo test -p forja_core
"""
import contextlib
import fcntl
import glob
import os
import plistlib
import re
import shutil
import subprocess
import sys
import time
import zlib

WARM = os.environ.get("FORJA_WARM") or os.path.expanduser("~/Library/Caches/forja-warm")


def inside(path):
    try:
        return os.listdir(path)
    except OSError:
        return []


def date(path):
    """When a file changed. One that is not there counts as newer than everything."""
    try:
        return os.stat(path).st_mtime_ns
    except OSError:
        return 1 << 63


def content(path):
    try:
        with open(path, "rb") as f:
            return f.read()
    except OSError:
        return None


def asked(words):
    """What a cargo command needs: the folder (debug or release), and the libraries whole or only checked, which are other
    pieces. None for a command that compiles nothing, or somewhere else."""
    words = words[1:words.index("--")] if "--" in words else words[1:]
    name = next((word for word in words if not word.startswith(("+", "-"))), "")
    checked = name in ("check", "c", "clippy")
    if not checked and name not in ("build", "b", "test", "t", "run", "r", "bench", "rustc"):
        return None
    if any(word.startswith("--target") for word in words):
        return None
    profile = "release" if name == "bench" or "--release" in words or "-r" in words else "dev"
    for i, word in enumerate(words):
        if word.startswith("--profile"):
            profile = word[10:] or "".join(words[i + 1:i + 2])
    return {"dev": "debug", "test": "debug", "bench": "release"}.get(profile, profile), "checked" if checked else "whole"


class Folder:
    """The libraries of third_party/ that a folder has compiled, seen with Cargo's own rule: a piece is good while it is
    complete and none of its sources changed after it was made. Bevy on top of it has to be there too: half a build does not
    count."""

    def __init__(self, root, build, under_bevy):
        self.root, self.build, self.under_bevy, self.bevy = root, build, under_bevy, {}
        for piece in inside(f"{build}/bevy"):
            top, what = f"{build}/bevy/{piece}/fingerprint/lib-bevy", self.what("bevy", piece)
            if content(top):
                self.bevy[what] = max(date(top), self.bevy.get(what, 0))

    def what(self, name, piece):
        """A piece is the library whole, for a build or a test; or only checked, for clippy; or its build script."""
        made = inside(f"{self.build}/{name}/{piece}/out")
        if "build_script_build" in made:
            return "script"
        return "whole" if any(file.endswith((".rlib", ".dylib")) for file in made) else "checked"

    def good(self, name, user):
        """The good pieces of a library, and what each one is. With `user`, only those made from the source that it has."""
        good = {}
        for piece in inside(f"{self.build}/{name}"):
            marks, what = f"{self.build}/{name}/{piece}/fingerprint", self.what(name, piece)
            for mark in inside(marks):
                # dep-X has the date when the compiler started. X is written at the end, and is empty until then.
                if not mark.startswith("dep-") or not content(f"{marks}/{mark[4:]}"):
                    continue
                if what != "script" and name in self.under_bevy and date(f"{marks}/{mark[4:]}") > self.bevy.get(what, 0):
                    continue
                sources = self.sources(name, piece)
                old = any(date(f"{self.root}/{source}") > date(f"{marks}/{mark}") for source in sources)
                same = not user or all(content(f"{self.root}/{s}") == content(f"{user}/{s}") for s in sources)
                if sources and same and not old:
                    good[piece] = what
        script = os.path.exists(f"{self.root}/third_party/{name}/build.rs")
        return {} if script and "script" not in good.values() else good

    def sources(self, name, piece):
        """What the compiler read to make a piece, which it writes next to it, and what Cargo reads."""
        out = f"{self.build}/{name}/{piece}/out"
        listed = b"".join(content(f"{out}/{file}") or b"" for file in inside(out) if file.endswith(".d"))
        files = re.findall(r"^(third_party/.+):$", listed.decode(), re.M)
        return files and [*files, f"third_party/{name}/Cargo.toml"]

    def offer(self, names, user=None):
        """The good pieces of each library: what `user` can take from here."""
        return {name: good for name in names if (good := self.good(name, user))}

    def number(self):
        """It changes when the pieces of the folder are taken from another one. None while there is nothing."""
        return os.stat(self.build).st_ino if os.path.isdir(self.build) else None


def ready(offer, wanted, what):
    return {name for name in wanted if what in offer.get(name, {}).values()}


def read_lock(names):
    """Our own crates, which are never taken, and the libraries of third_party/ that Bevy uses: without these, Bevy is
    compiled again. The others (Rhai) only our crates use: they take seconds."""
    ours, used = set(), set()
    for package in content("Cargo.lock").decode().split("[[package]]")[1:]:
        name = re.search(r'\nname = "(.+?)"', package)[1]
        needs = re.search(r"\ndependencies = \[(.*?)\]", package, re.S)
        if "\nsource = " not in package and name not in names:
            ours.add(name)
        elif needs:
            used.update(re.findall(r'"([^" ]+)', needs[1]))
    return ours, used & set(names)


def others(here):
    """Where to look: the ready folder of scripts/warm.sh, then the folders that compiled lately, the last one first."""
    links, seen = {}, {here}
    for link in inside(f"{WARM}/folders"):
        with contextlib.suppress(OSError):  # Another build may be changing the list right now.
            if "." not in link:
                links[f"{WARM}/folders/{link}"] = os.lstat(f"{WARM}/folders/{link}").st_mtime_ns
    ready_ones = sorted(f"{WARM}/{n}" for n in inside(WARM) if n.isdigit())
    for folder in ready_ones + sorted(links, key=links.get, reverse=True):
        real = os.path.realpath(folder)
        if not os.path.isdir(real):
            with contextlib.suppress(OSError):
                os.remove(folder)
        elif real not in seen:
            seen.add(real)
            yield real


def remember(here):
    """This folder is one more where the others can look."""
    os.makedirs(f"{WARM}/folders", exist_ok=True)
    link = f"{WARM}/folders/{zlib.crc32(here.encode()):08x}"
    os.symlink(here, f"{link}.{os.getpid()}")
    os.replace(f"{link}.{os.getpid()}", link)


def make_target(target):
    """Like the one that Cargo makes: backups skip it. `tmutil` writes the mark of Time Machine too, but in 11 seconds."""
    os.makedirs(target, exist_ok=True)
    with open(f"{target}/CACHEDIR.TAG", "w") as tag:
        tag.write("Signature: 8a477f597d28d172789f06886806bc55\n")
    mark = plistlib.dumps("com.apple.backupd", fmt=plistlib.FMT_BINARY).hex()
    subprocess.run(["xattr", "-wx", "com.apple.metadata:com_apple_backup_excludeItem", mark, target], capture_output=True)


def hold(build, how):
    """Cargo's own lock of a build folder, so nothing is taken or changed while somebody compiles there. Who comes to
    compile waits for it too."""
    held = []
    for name in (".cargo-build-lock", ".cargo-lock"):
        try:
            held.append(open(f"{os.path.dirname(build)}/{name}", "ab" if how == fcntl.LOCK_EX else "rb"))
            fcntl.flock(held[-1], how | fcntl.LOCK_NB)
        except FileNotFoundError:
            pass
        except OSError:
            return None
    return held


def older_script(name, made, mine):
    """A build script gets the date that it has in the other folder, or Cargo would run it again and compile what is on top.
    What this folder made for a phone, or in release, with the script of before must not look up to date because of that."""
    script = f"third_party/{name}/build.rs"
    if not os.path.exists(script) or made >= (now := date(script)):
        return
    target = glob.escape(os.path.dirname(os.path.dirname(mine.build)))
    for piece in glob.glob(f"{target}/*/build/{name}/*") + glob.glob(f"{target}/*/*/build/{name}/*"):
        files = glob.glob(f"{glob.escape(piece)}/fingerprint/*") + glob.glob(f"{glob.escape(piece)}/run/*")
        of_script = any("build-script-" in os.path.basename(file) for file in files)
        if of_script and not piece.startswith(f"{mine.build}/") and min(map(date, files)) < now:
            shutil.rmtree(f"{piece}/fingerprint", ignore_errors=True)
    os.utime(script, ns=(made, made))


def take(there, mine, names, ours, offer, begun):
    """The libraries of `there` become the ones of this folder, with the dates that they have there. What was here goes
    away: it was made with the old ones, and Cargo would compile it again."""
    top = os.path.dirname(mine.build)
    for left in inside(top):
        if left.startswith(("taking.", "old.")):
            shutil.rmtree(f"{top}/{left}", ignore_errors=True)
    new, old = f"{top}/taking.{os.getpid()}", f"{top}/old.{os.getpid()}"
    os.mkdir(new)
    pieces = [f"{there.build}/{name}" for name in inside(there.build) if name not in ours]
    if subprocess.run(["cp", "-cRp", *pieces, new], stderr=subprocess.DEVNULL).returncode:
        shutil.rmtree(new, ignore_errors=True)
        return False
    for name in names:
        for piece in inside(f"{new}/{name}"):
            marks, what = f"{new}/{name}/{piece}/fingerprint", offer.get(name, {}).get(piece)
            for mark in inside(marks):
                if mark.startswith("dep-") and not what:
                    shutil.rmtree(marks, ignore_errors=True)  # Not good, or from another source: Cargo compiles it.
                elif mark.startswith("dep-"):
                    # Cargo compares the sources with the date of this file alone. The sources here keep their dates: an
                    # older one would make what this folder compiled for a phone, or in release, look up to date. One that
                    # changes from now on is newer than this.
                    os.utime(f"{marks}/{mark}", ns=(begun, begun))
    if os.path.isdir(mine.build):
        os.rename(mine.build, old)
    os.rename(new, mine.build)
    for name in offer:
        older_script(name, date(f"{there.root}/third_party/{name}/build.rs"), mine)
    if os.path.isdir(old):
        quiet = {"stdin": subprocess.DEVNULL, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
        subprocess.Popen(["nice", "rm", "-rf", old], start_new_session=True, **quiet)
    return True


def main(command):
    begun, need = time.time_ns(), asked(command)
    if not need:
        return
    kind, what = need
    here, target = os.path.realpath("."), os.path.realpath(os.environ.get("CARGO_TARGET_DIR") or "target")
    if target == f"{here}/target":
        remember(here)
    names = [name for name in inside("third_party") if os.path.isfile(f"third_party/{name}/Cargo.toml")]
    ours, wanted = read_lock(names)
    mine = Folder(here, f"{target}/{kind}/build", wanted)
    before, have = mine.number(), ready(mine.offer(wanted), wanted, what)
    best, offer, most = None, {}, len(have) if before else -1
    for folder in others(here) if most < len(wanted) else ():
        there = Folder(folder, f"{folder}/target/{kind}/build", wanted)
        if most < len(wanted) and there.number():
            good = there.offer(names, here)
            if len(ready(good, wanted, what)) > most and have <= ready(good, wanted, what):
                best, offer, most = there, good, len(ready(good, wanted, what))
    if not best:
        return
    if not os.path.isdir(target):
        make_target(target)
    os.makedirs(os.path.dirname(mine.build), exist_ok=True)
    held = [hold(best.build, fcntl.LOCK_SH), hold(mine.build, fcntl.LOCK_EX)]
    # With the locks nobody compiles in the two folders: is everything still as it was seen?
    if None in held or mine.number() != before or best.offer(names, here) != offer:
        return
    if os.stat(best.build).st_dev == os.stat(target).st_dev and take(best, mine, names, ours, offer, begun):
        taken = "Bevy and the libraries come" if most == len(wanted) else "a part of the libraries comes"
        print(f"queue: {taken} compiled from {best.root} ({kind})", file=sys.stderr)


if __name__ == "__main__" and sys.platform == "darwin":
    try:
        main(sys.argv[1:])
    except Exception as error:  # Never in the way of a build: without this, Cargo compiles.
        print(f"queue: no compiled libraries from another folder: {error}", file=sys.stderr)
