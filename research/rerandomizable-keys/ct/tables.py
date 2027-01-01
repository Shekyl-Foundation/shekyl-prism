#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""The tables of REPORT.md's part 4 from the result files of the runs.

Usage: tables.py memcheck MEMCHECK.json [COMPACT.json]
       tables.py traces TRACES.json [TRACES.json ...]

`memcheck` prints the processes and the classes of errors by mode and
set, the sites of each class, and the sites the `variable` mode is
reported at; with a second name it also writes the compact result that
is committed (one line a mode, a set, a class and a site, with the
number of processes), since the full result of the driver holds every
stack of every process.
`traces` prints one line a group: the walks, the classes with nothing
ignored and with fp2's located blocks ignored.
"""
import collections
import json
import re
import sys

SETS = ["p248", "p324", "p376", "p500", "p664"]


def memcheck(path, compact=None):
    data = json.load(open(path))
    processes = collections.Counter()
    marked = collections.defaultdict(set)
    sites = collections.Counter()
    for key, result in data.items():
        mode, name = key.split()[:2]
        processes[(mode, name)] += 1
        marked[(mode, name)].add(result["marked"])
        seen = set()
        for error in result["errors"]:
            row = (mode, name, error["cls"], error["kind"], error["site"])
            if row not in seen:
                seen.add(row)
                sites[row] += 1
    group = lambda mode: "prim" if mode.startswith("prim-") else mode
    print("| Mode | Set | Processes | Bytes marked | Processes with an error, by class |")
    print("| --- | --- | ---: | --- | --- |")
    modes = []
    for mode, _ in processes:
        if group(mode) not in modes:
            modes.append(group(mode))
    for g in modes:
        for name in SETS:
            n = sum(v for (mode, s), v in processes.items() if group(mode) == g and s == name)
            bytes_marked = sorted({b for (mode, s), v in marked.items() if group(mode) == g and s == name for b in v})
            by_class = collections.defaultdict(set)
            for key, result in data.items():
                mode, s = key.split()[:2]
                if group(mode) == g and s == name:
                    for error in result["errors"]:
                        by_class[error["cls"]].add(key)
            cells = ", ".join(f"{cls} {len(keys)}" for cls, keys in sorted(by_class.items()))
            print(f"| `{g}` | `{name}` | {n} | {', '.join(map(str, bytes_marked))} | {cells} |")
    print()
    by_site = collections.defaultdict(lambda: collections.Counter())
    for (mode, name, cls, kind, site), n in sites.items():
        if cls in ("startup",) or group(mode) == "variable":
            continue
        label = mode if cls == "FINDING" else group(mode)
        by_site[(group(mode), cls, kind, site, label if cls == "FINDING" else "")][name] += n
    print("| Mode | Class | Kind | Site | Processes, by set |")
    print("| --- | --- | --- | --- | --- |")
    for (g, cls, kind, site, label), counts in sorted(by_site.items()):
        cells = ", ".join(f"`{name}` {counts[name]}" for name in SETS if counts[name])
        print(f"| `{label or g}` | {cls} | {kind} | `{site}` | {cells} |")
    print()
    variable = collections.defaultdict(lambda: collections.Counter())
    for (mode, name, cls, kind, site), n in sites.items():
        if mode == "variable":
            # A walk entered from a tweak and one entered from drawn values
            # reach the same line through different callers: one row.
            short = re.sub(r" < (rerandomize walk\.rs:\d+|\S* ?ct_probe\.rs:\d+|run ct_probe\.rs:\d+)", "", site)
            variable[(kind, short)][name] += n
    print("| Kind | Site of the `variable` mode | Processes, by set |")
    print("| --- | --- | --- |")
    for (kind, site), counts in sorted(variable.items(), key=lambda item: item[0][1]):
        cells = ", ".join(f"`{name}` {counts[name]}" for name in SETS if counts[name])
        print(f"| {kind} | `{site}` | {cells} |")
    if compact:
        rows = [{"mode": mode, "set": name, "class": cls, "kind": kind, "site": site, "processes": n}
                for (mode, name, cls, kind, site), n in sorted(sites.items())]
        out = {"processes": {f"{mode} {name}": n for (mode, name), n in sorted(processes.items())},
               "marked_bytes": {f"{mode} {name}": sorted(v) for (mode, name), v in sorted(marked.items())},
               "errors": rows}
        with open(compact, "w") as handle:
            json.dump(out, handle, indent=0)
            handle.write("\n")


def traces(paths):
    print("| Architecture | Group | Walks | Classes, nothing ignored | Blocks to the exit | Classes, fp2's blocks ignored | Classes with the exit |")
    print("| --- | --- | ---: | ---: | --- | ---: | ---: |")
    for path in paths:
        data = json.load(open(path))
        prims = collections.defaultdict(list)
        for label, item in data["groups"].items():
            raw = item["nothing_ignored"]
            past = item.get("fp2_blocks_ignored", raw)
            if label.startswith("prim-"):
                prims[label.split()[1]].append((label.split()[0], raw["classes"], past["classes"]))
                continue
            blocks = raw["blocks"]
            span = f"{min(blocks)}" if len(set(blocks)) == 1 else f"{min(blocks)} to {max(blocks)}"
            if len(blocks) < raw["classes"]:
                # A result file written before the driver kept every count.
                span += f" (the {len(blocks)} shortest classes)"
            print(f"| {data['arch']} | `{label}` | {item['walks']} | {raw['classes']} | {span} | "
                  f"{past['classes']} | {raw['classes_with_the_exit']} |")
        for name, ops in prims.items():
            split = ", ".join(f"`{op}` {raw} ({past} with fp2's blocks ignored)" for op, raw, past in ops if raw != 1)
            print(f"| {data['arch']} | the {len(ops)} operations at `{name}`, 20 value pairs each | {20 * len(ops)} | "
                  f"{'1 each' if not split else 'more than 1: ' + split} | | | |")
        print()
        print(data["arch"], "control-branch:", data["controls"]["control-branch"])
        print()


if sys.argv[1] == "memcheck":
    memcheck(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
else:
    traces(sys.argv[2:])
