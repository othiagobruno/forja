#!/usr/bin/env python3
"""Writes assets/THIRD_PARTY_NOTICES.txt: the notices of every library that can go inside a game.

  python3 scripts/notices.py          writes the file
  python3 scripts/notices.py --check  fails when the file is out of date

Both fail when a library of the player has a license that does not allow closed games (LICENSING.md).
Reads `cargo metadata` and the sources cargo already has. Does not compile. Covers all platforms and all features,
so the list can name a library that one build does not use. Leaves out tools that only run while compiling.
"""
import json, re, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/THIRD_PARTY_NOTICES.txt"
OK = {"MIT", "MIT-0", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "0BSD",
      "BSL-1.0", "CC0-1.0", "Unlicense", "Unicode-3.0", "CDLA-Permissive-2.0", "MPL-2.0", "MPL-2.0+", "OFL-1.1"}
# These do not ask for a notice in a compiled program: the name in the list is enough when the source has no file.
NO_TEXT = {"MIT-0", "Zlib", "0BSD", "BSL-1.0", "CC0-1.0", "Unlicense"}
MIT = (ROOT / "LICENSE-MIT").read_text().split("\n\n", 2)[2].strip()
APACHE = (ROOT / "LICENSE-APACHE").read_text().strip("\n")
NAMES = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "UNLICENSE")


def tokens(expr):
    return re.findall(r"\(|\)|\bAND\b|\bOR\b|[^\s()]+(?: WITH [^\s()]+)?", expr.replace("/", " OR "))


def choose(expr):
    """The licenses we use from an SPDX expression: a set that must all hold, or None. Prefers Apache-2.0 (one text)."""
    t = tokens(expr)

    def atom():
        x = t.pop(0)
        if x == "(":
            r = either()
            t.pop(0)
            return r
        return {x} if x in OK else None

    def both():
        r = atom()
        while t and t[0] == "AND":
            t.pop(0)
            o = atom()
            r = r | o if r is not None and o is not None else None
        return r

    def either():
        opts = [both()]
        while t and t[0] == "OR":
            t.pop(0)
            opts.append(both())
        opts = [o for o in opts if o is not None]
        return min(opts, key=lambda o: ("Apache-2.0" not in o, len(o), sorted(o))) if opts else None

    return either()


def packages():
    m = json.loads(subprocess.run(["cargo", "metadata", "--locked", "--format-version", "1", "--all-features"],
                                  cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout)
    pk = {p["id"]: p for p in m["packages"]}
    nodes = {n["id"]: n for n in m["resolve"]["nodes"]}
    todo, seen = [i for i, p in pk.items() if p["name"] == "forja_player"], set()
    while todo:
        i = todo.pop()
        if i in seen or any("proc-macro" in t["kind"] for t in pk[i]["targets"]):
            continue
        seen.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    return sorted((pk[i] for i in seen), key=lambda p: (p["name"], p["version"]))


def texts(p, names):
    d = Path(p["manifest_path"]).parent
    return [f.read_text(errors="replace").replace("\r\n", "\n").strip("\n")
            for f in sorted(d.iterdir()) if f.is_file() and f.name.upper().startswith(names)]


def build():
    apache, own, bad = [], {}, []
    for p in packages():
        if p["name"].startswith("forja_"):
            if p["license"] != "MIT OR Apache-2.0":
                bad.append(f"{p['name']}: {p['license']} (it goes inside the game: use MIT OR Apache-2.0)")
            continue
        use = choose(p["license"] or "")
        if use is None:
            bad.append(f"{p['name']} {p['version']}: license {p['license']}")
            continue
        name = f"{p['name']} {p['version']}"
        if use == {"Apache-2.0"}:
            apache.append(name)
            found = texts(p, ("NOTICE",))
        else:
            found = texts(p, NAMES + ("NOTICE",))
            if not found and use == {"MIT"}:
                who = ", ".join(re.sub(r"\s*<[^>]*>", "", a) for a in p["authors"]) or f"the {p['name']} authors"
                found = [f"MIT License\n\nCopyright (c) {who}\n\n{MIT}"]
            if not found and not use <= NO_TEXT:
                bad.append(f"{name}: no license text in its source ({p['license']})")
            label = f"{name} ({' AND '.join(sorted(use))})"
            if any(u.startswith("MPL") for u in use):
                label += f"\n  Source code: https://crates.io/crates/{p['name']}/{p['version']}"
            name = label
            if not found:
                found = ["No notice required."]
        for t in found:
            own.setdefault(t, []).append(name)
    if bad:
        sys.exit("These libraries cannot go inside a game as they are:\n  " + "\n  ".join(bad)
                 + "\nUse another library, or add its license to scripts/notices.py if it allows closed games.")
    line = "\n\n" + "=" * 80 + "\n\n"
    nunito = (ROOT / "crates/forja_runtime/assets/Nunito-OFL.txt").read_text().strip("\n")
    ofl = nunito[nunito.index("This Font Software is licensed"):]
    head = ("THIRD-PARTY NOTICES\n\nThis game was made with the Forja engine, which includes the software and fonts below.\n"
            "These notices are about the engine, not about the game.")
    forja = "Forja (MIT)\n\n" + (ROOT / "LICENSE-MIT").read_text().strip("\n")
    fonts = ("Fonts (SIL Open Font License 1.1)\n\nNunito: " + nunito.split("\n")[0]
             + "\nFira Mono (subset): Digitized data copyright (c) 2012-2015, The Mozilla Foundation and Telefonica S.A.\n\n" + ofl)
    common = ("Apache License 2.0\n\nUsed by:\n  " + "\n  ".join(apache)
              + "\n  the Rust standard library\n  AndroidX, with Games Activity (Android only)\n\n"
              "bevy_ecs, bevy_pbr, bevy_shader, offset-allocator, rhai, wesl, wgpu-core and wgpu-hal are modified copies. The changes are in third_party/README.md of the Forja source.\n\n" + APACHE)
    rest = ["Used by:\n  " + "\n  ".join(sorted(set(n))) + "\n\n" + t for t, n in sorted(own.items(), key=lambda x: (x[1][0], x[0]))]
    return line.join([head, forja, fonts, common] + rest) + "\n", len(apache), len(own)


text, n, m = build()
if "--check" in sys.argv:
    if not OUT.is_file() or OUT.read_text() != text:
        sys.exit("assets/THIRD_PARTY_NOTICES.txt is out of date. Run: python3 scripts/notices.py")
    print("third-party notices OK")
else:
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)}: {len(text) // 1024} KB, {n} libraries under Apache-2.0, {m} other texts")
