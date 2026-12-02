#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""No pull request starts a job on the Foundation's own runners.

This repository is public. A workflow that a pull request can start runs
the code of whoever opened it, and that must not execute on owned
hardware. So:

1. Every `runs-on:` is a label this file knows: a GitHub-hosted one, the
   expression `${{ matrix.runner }}` whose matrix values are GitHub-hosted
   ones, or the owned runners' label exactly, `[self-hosted, shekyl-gate]`.
   A label it does not know is refused: a mistyped one would wait for a
   runner that does not exist, and a new one has to be placed here first.
2. A workflow that has a job on the owned runners starts on `schedule` or
   `workflow_dispatch` and on nothing else. A dispatch needs write access
   to the repository. Any other trigger is refused, not only
   `pull_request`: `pull_request_target`, `workflow_run`, `issue_comment`
   and `push` are each a way in for someone else's code or input.
3. A workflow that is called (`workflow_call`) and has a job on the owned
   runners has no other trigger, and every workflow that calls it is held
   to rule 2 as if the job were its own.
4. The subject is there: at least one job is on the owned runners, and
   the nightly is such a workflow. A check that found none would be
   reading the wrong files.

PyYAML reads the workflow structure. Each job must name its execution
environment directly or call a local workflow whose runners can be inspected.

`--selftest` plants a breach of each rule in copies of the real files.
"""

import re
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

import yaml

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"
OWNED = "[self-hosted, shekyl-gate]"
MATRIX = "${{ matrix.runner }}"
HOSTED = {"ubuntu-latest", "ubuntu-24.04-arm"}
# What may start a workflow that reaches the owned runners.
TRUSTED_TRIGGERS = {"schedule", "workflow_dispatch"}
CALL = "workflow_call"
NIGHTLY = "nightly.yml"
LOCAL_USE = re.compile(r"\./\.github/workflows/([A-Za-z0-9_.-]+\.ya?ml)")


class WorkflowLoader(yaml.BaseLoader):
    """Keep event names such as 'on' as strings. Refuse ambiguous mappings."""

    def construct_mapping(self, node, deep=False):
        seen = set()
        for key, _ in node.value:
            if not isinstance(key, yaml.ScalarNode):
                raise ValueError("workflow keys must be scalars")
            name = key.value.casefold()
            if name == "<<" or name in seen:
                raise ValueError(f"merged or duplicate workflow key: {key.value}")
            seen.add(name)
        return super().construct_mapping(node, deep=deep)


def inspect_workflow(name, text):
    workflow = yaml.load(text, Loader=WorkflowLoader)
    if not isinstance(workflow, dict) or not isinstance(workflow.get("jobs"), dict):
        raise ValueError(f"{name}: expected a jobs mapping")
    trigger = workflow.get("on")
    events = [trigger] if isinstance(trigger, str) else trigger
    if not isinstance(events, (list, dict)) or not events or not all(isinstance(e, str) for e in events):
        raise ValueError(f"{name}: expected one or more workflow triggers")
    owned = False
    calls = set()
    for job_name, job in workflow["jobs"].items():
        where = f"{name}: job {job_name}"
        if not isinstance(job, dict):
            raise ValueError(f"{where}: expected a job mapping")
        if "uses" in job:
            call = LOCAL_USE.fullmatch(str(job["uses"]))
            if not call or "runs-on" in job:
                raise ValueError(f"{where}: expected a local reusable workflow")
            calls.add(call[1])
            continue
        label = job.get("runs-on")
        if label == ["self-hosted", "shekyl-gate"]:
            owned = True
        elif label == MATRIX:
            strategy = job.get("strategy")
            matrix = strategy.get("matrix") if isinstance(strategy, dict) else None
            if not isinstance(matrix, dict) or set(matrix) != {"include"}:
                raise ValueError(f"{where}: expected explicit matrix runner legs")
            legs = matrix["include"]
            if not isinstance(legs, list) or not legs or not all(
                isinstance(leg, dict) and isinstance(leg.get("runner"), str) and leg["runner"] in HOSTED
                for leg in legs
            ):
                raise ValueError(f"{where}: unrecognized matrix runner")
        elif not isinstance(label, str) or label not in HOSTED:
            raise ValueError(f"{where}: runs-on {label!r} is not a label this check knows")
    if not workflow["jobs"]:
        raise ValueError(f"{name}: empty jobs mapping")
    return set(events), owned, calls


def fault(files):
    """Validate all runner selections and trace local workflow calls to their triggers."""
    try:
        workflows = {n: inspect_workflow(n, text) for n, text in files.items()}
    except (ValueError, yaml.YAMLError) as error:
        return str(error)
    owned = {name for name, (_, uses_owned, _) in workflows.items() if uses_owned}
    if not owned:
        return "no job is on the owned runners: this check has no subject"
    if NIGHTLY not in files:
        return f"{NIGHTLY} is not among the workflows"

    # Reaching the owned runners: a job of its own there, or a call, at
    # any depth, of a workflow that has one.
    reaches = set(owned)
    changed = True
    while changed:
        changed = False
        for name, (_, _, calls) in workflows.items():
            for called in calls:
                if called not in files:
                    return f"{name}: calls {called}, which is not among the workflows"
                if called in reaches and name not in reaches:
                    reaches.add(name)
                    changed = True
    if NIGHTLY not in reaches:
        return f"{NIGHTLY} has no job on the owned runners"
    for name in sorted(reaches):
        events = workflows[name][0]
        if CALL in events:
            if events != {CALL}:
                other = ", ".join(sorted(events - {CALL}))
                return f"{name}: is called and reaches the owned runners, and also starts on {other}"
            continue
        untrusted = events - TRUSTED_TRIGGERS
        if untrusted:
            return (
                f"{name}: reaches the owned runners and starts on "
                + ", ".join(sorted(untrusted))
            )
    # A called workflow that reaches the owned runners and that nothing
    # calls is harmless; one that something calls was covered above,
    # since its caller is in `reaches`.
    return None


def read(directory=WORKFLOWS):
    return {p.name: p.read_text() for p in sorted(directory.iterdir())
            if p.suffix in {".yaml", ".yml"} and p.is_file()}


def selftest(files):
    real = fault(files)
    if real:
        raise SystemExit("selftest: the tree itself fails: " + real)

    def changed(name, old, new, count=1):
        text = files[name]
        if old not in text:
            raise SystemExit(f"selftest: {name} no longer has the text a plant needs: {old!r}")
        return {**files, name: text.replace(old, new, count)}

    ci = "ci.yml"
    shard = "mutants-shard.yml"
    plants = {
        "the nightly starts on a pull request":
            (changed(NIGHTLY, "on:\n  schedule:", "on:\n  pull_request:\n  schedule:"),
             "starts on pull_request"),
        "the nightly starts on a push":
            (changed(NIGHTLY, "on:\n  schedule:", "on:\n  push:\n  schedule:"),
             "starts on push"),
        "the nightly starts on pull_request_target":
            (changed(NIGHTLY, "on:\n  schedule:", "on:\n  pull_request_target:\n  schedule:"),
             "starts on pull_request_target"),
        "a job of the PR workflow is on the owned runners":
            (changed(ci, "runs-on: ubuntu-latest", f"runs-on: {OWNED}"),
             "starts on pull_request"),
        "the PR workflow calls the shard workflow":
            (changed(ci, "\njobs:\n", "\njobs:\n  borrowed:\n    uses: ./.github/workflows/"
                     + shard + "\n"),
             "starts on pull_request"),
        "the shard workflow can also be started by a pull request":
            (changed(shard, "on:\n  workflow_call:", "on:\n  pull_request:\n  workflow_call:"),
             "also starts on pull_request"),
        "a matrix leg is on the owned runners":
            (changed(ci, "runner: ubuntu-latest", "runner: self-hosted"),
             "matrix runner"),
        "a runner label nobody placed":
            (changed(ci, "runs-on: ubuntu-latest", "runs-on: self-hosted"),
             "not a label this check knows"),
        "the owned label, mistyped":
            (changed(shard, f"runs-on: {OWNED}", "runs-on: [self-hosted, shekyl-gates]"),
             "not a label this check knows"),
        "no job is on the owned runners":
            ({name: text.replace(f"runs-on: {OWNED}", "runs-on: ubuntu-latest")
              for name, text in files.items()},
             "no subject"),
        "the nightly is not there":
            ({name: text for name, text in files.items() if name != NIGHTLY},
             f"{NIGHTLY} is not among"),
        "a call of a workflow that does not exist":
            (changed(NIGHTLY, "uses: ./.github/workflows/" + shard,
                     "uses: ./.github/workflows/absent.yml"),
             "not among the workflows"),
    }
    annotated = changed(ci, "\njobs:\n", "\njobs:\n  borrowed:\n    uses: ./.github/workflows/shard.yaml # shared shard\n")
    annotated["shard.yaml"] = files[shard]
    plants["annotated call with alternate extension"] = (annotated, "starts on pull_request")
    plants["quoted event key"] = (changed(NIGHTLY, "on:\n", "on:\n  'pull_request' :\n"), "starts on pull_request")
    plants["block labels"] = (changed(ci, "runs-on: ubuntu-latest", "runs-on:\n      - self-hosted\n      - shekyl-gate"), "starts on pull_request")
    plants["duplicate runner field"] = (changed(ci, "runs-on: ubuntu-latest", "runs-on: ubuntu-latest\n    runs-on: ubuntu-latest"), "duplicate workflow key")
    with TemporaryDirectory() as tmp:
        directory = Path(tmp)
        (directory / "extra.yaml").write_text(files[shard].replace("workflow_call:", "pull_request:"))
        plants["alternate workflow extension on disk"] = ({**files, **read(directory)}, "starts on pull_request")
    for name, (planted, expected) in plants.items():
        found = fault(planted)
        if found is None:
            raise SystemExit(f"selftest: not refused: {name}")
        if expected not in found:
            raise SystemExit(f"selftest: {name}: refused for another reason: {found}")
    print(f"selftest: {len(plants)} planted breaches refused, each for its own reason")


def main():
    files = read()
    if sys.argv[1:] == ["--selftest"]:
        selftest(files)
        return
    if sys.argv[1:]:
        raise SystemExit("usage: check_runner_boundary.py [--selftest]")
    found = fault(files)
    if found:
        raise SystemExit(found)
    owned = sorted(
        name for name, text in files.items() if inspect_workflow(name, text)[1]
    )
    print(
        f"{len(files)} workflows: jobs on the owned runners in {', '.join(owned)}, "
        "reached only from a schedule or a dispatch; every other runner is GitHub's"
    )


if __name__ == "__main__":
    main()
