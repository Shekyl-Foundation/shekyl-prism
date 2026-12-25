# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""Run a list of tasks in child interpreters, without `multiprocessing`.

`multiprocessing.Pool` reads results in a thread of the parent, and
Sage's PARI layer is not safe there: the first version of `toy.py`
crashed with a segmentation fault after its first pool closed. Here a
child is a fresh `sage -python` that rebuilds the task list itself, runs
every `workers`-th task and prints one JSON line a result. The parent
runs no thread.
"""
import json
import subprocess
import sys
import tempfile


def run_child(tasks, function, shard, workers):
    """In a child: run this shard's tasks and print `[index, result]` lines."""
    for index in range(shard, len(tasks), workers):
        print(json.dumps([index, function(tasks[index])]), flush=True)


def run_parent(script, child_args, count, workers):
    """In the parent: start the children, wait, and return the results in task order."""
    workers = max(1, min(workers, count))
    children = []
    for shard in range(workers):
        out = tempfile.TemporaryFile(mode="w+")
        argv = [sys.executable, str(script), "--child", str(shard), str(workers)] + [str(a) for a in child_args]
        children.append((subprocess.Popen(argv, stdout=out), out))
    results = [None] * count
    seen = 0
    for process, out in children:
        if process.wait() != 0:
            raise SystemExit(f"a child failed with status {process.returncode}")
        out.seek(0)
        for line in out:
            index, result = json.loads(line)
            results[index] = result
            seen += 1
        out.close()
    if seen != count:
        raise SystemExit(f"{seen} results for {count} tasks")
    return results
