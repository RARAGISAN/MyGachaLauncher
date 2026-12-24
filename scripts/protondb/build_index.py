#!/usr/bin/env python3
"""Build src-tauri/resources/protondb/reports.json from an official ProtonDB data dump.

Usage: python3 scripts/protondb/build_index.py <reports_xxx.tar.gz>

Dumps are published monthly at https://github.com/bdefore/protondb-data under the
Open Database License (ODbL) 1.0. The generated index is a derivative database and is
distributed under the same license, see src-tauri/resources/protondb/LICENSE.md.

Only the Steam games listed in appids.json are kept, and only the fields the launcher
needs. Free text notes are never copied. Values with a path in them are dropped, because
launch options regularly contain the reporter's home directory.
"""
import json
import re
import shlex
import sys
import tarfile
from pathlib import Path

RESOURCES = Path(__file__).resolve().parents[2] / "src-tauri" / "resources" / "protondb"
MAX_AGE_SECONDS = 540 * 24 * 3600
ENV_RE = re.compile(r"^([A-Z_][A-Z0-9_]*)=([A-Za-z0-9_.,=:+\-]{1,300})$", re.I)
ARG_RE = re.compile(r"^-[A-Za-z][\w\-]*(=[\w.]+)?$")
WRAPPERS = {"gamemoderun": "gamemode", "mangohud": "mangohud", "gamescope": "gamescope"}
VERSION_RE = re.compile(r"(\d+)[.\-](\d+)(?:-(\d{8}|\d+))?")


def parse_launch_options(raw):
    """Split a Steam launch option string into (env, args, wrappers)."""
    try:
        tokens = shlex.split(raw or "")
    except ValueError:
        return [], [], []
    if "%command%" in tokens:
        cut = tokens.index("%command%")
        before, after = tokens[:cut], tokens[cut + 1:]
    else:
        # Without %command% Steam passes the whole string to the game as arguments
        before, after = [], tokens
    env, wrappers = {}, set()
    for token in before:
        match = ENV_RE.match(token)
        if match:
            env[match.group(1)] = match.group(2)
        elif token in WRAPPERS:
            wrappers.add(WRAPPERS[token])
    if env.get("MANGOHUD") == "1":
        wrappers.add("mangohud")
    args = []
    for i, token in enumerate(after):
        takes_value = i + 1 < len(after) and not after[i + 1].startswith("-")
        if ARG_RE.match(token) and not takes_value:
            args.append(token)
    return [f"{k}={v}" for k, v in sorted(env.items())], sorted(set(args)), sorted(wrappers)


def parse_proton(responses):
    """Return (family, version) for the Proton build a report used."""
    variant = responses.get("variant")
    notes = responses.get("notes") or {}
    text = " ".join(str(v) for v in (responses.get("customProtonVersion"), notes.get("variant"), responses.get("protonVersion")) if v)
    low = text.lower()
    if "cachyos" in low:
        family = "cachyos"
    elif re.search(r"\bdw[\s\-]?proton", low):
        family = "dw"
    elif re.search(r"\bproton[\s\-]?em\b", low):
        family = "em"
    elif variant == "ge" or re.search(r"\bge[\s\-]?proton|proton[\s\-]?ge\b", low):
        family = "ge"
    elif variant == "experimental" or "experimental" in low:
        return "experimental", None
    elif variant in ("official", "older"):
        family = "valve"
    else:
        return None, None
    match = VERSION_RE.search(text)
    if not match:
        return family, None
    version = f"{match.group(1)}.{match.group(2)}"
    if match.group(3) and family == "cachyos":
        version += f"-{match.group(3)}"
    return family, version


def clean_gpu(raw):
    name = re.sub(r"\(.*", "", raw or "").strip()
    return re.sub(r"\s+", " ", name)[:60]


def gpu_arch(raw):
    """AMD drivers report the chip next to the name, which helps when the name is just "AMD Radeon"."""
    match = re.search(r"\b(gfx\d{3,4}|navi\d{2}|vangogh|phoenix|rembrandt|raphael|strix\d?)\b", raw or "", re.I)
    return match.group(1).lower() if match else None


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    appids = set(json.loads((RESOURCES / "appids.json").read_text()).values())
    dump = Path(sys.argv[1])
    with tarfile.open(dump, "r:gz") as tar:
        member = next(m for m in tar if m.isfile() and m.name.endswith(".json"))
        reports = json.load(tar.extractfile(member))

    newest = max(r["timestamp"] for r in reports)
    games = {appid: [] for appid in sorted(appids)}
    for report in reports:
        appid = str(((report.get("app") or {}).get("steam") or {}).get("appId"))
        if appid not in games or report["timestamp"] < newest - MAX_AGE_SECONDS:
            continue
        responses, system = report["responses"], report.get("systemInfo") or {}
        env, args, wrappers = parse_launch_options(responses.get("launchOptions"))
        family, version = parse_proton(responses)
        entry = {"t": report["timestamp"], "ok": responses.get("verdict") == "yes", "gpu": clean_gpu(system.get("gpu"))}
        for key, value in (("arch", gpu_arch(system.get("gpu"))), ("fam", family), ("ver", version), ("env", env), ("args", args), ("wrap", wrappers)):
            if value:
                entry[key] = value
        games[appid].append(entry)

    for entries in games.values():
        entries.sort(key=lambda e: -e["t"])
    index = {"source": dump.name, "generated_from": newest, "games": games}
    out = RESOURCES / "reports.json"
    out.write_text(json.dumps(index, separators=(",", ":")) + "\n")
    print(f"{out}: {out.stat().st_size} bytes, " + ", ".join(f"{k}={len(v)}" for k, v in games.items()))


if __name__ == "__main__":
    main()
