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
2. The nightly is the only entry point to owned runners. It must retain
   both its schedule and maintainer dispatch. Any other workflow that
   reaches the owned runners is callable only through `workflow_call`.
3. The nightly reaches at least one owned job. Its orchestration,
   reporting, s390x, barrier-copy and estate-copy jobs exist and run on
   GitHub's runners.
   Those jobs must remain available when no owned runner is available.

PyYAML reads the workflow structure. Each job must name its execution
environment directly or call a local workflow whose runners can be inspected.

`--selftest` plants a breach of each rule in copies of the real files.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path
from tempfile import TemporaryDirectory

import yaml

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"
OWNED_LABELS = ("self-hosted", "shekyl-gate")
MATRIX = "${{ matrix.runner }}"
HOSTED_LABELS = {"ubuntu-latest", "ubuntu-24.04-arm"}
NIGHTLY_EVENTS = {"schedule", "workflow_dispatch"}
CALL_EVENT = "workflow_call"
NIGHTLY = "nightly.yml"
NIGHTLY_HOSTED_JOBS = {"dispatch", "big-endian", "ct-barrier-copy", "estate-copy", "mutants-summary", "report-red"}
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


@dataclass(frozen=True)
class Workflow:
    events: frozenset[str]
    owned_jobs: frozenset[str]
    hosted_jobs: frozenset[str]
    calls: frozenset[str]


def inspect_workflow(name: str, text: str) -> Workflow:
    workflow = yaml.load(text, Loader=WorkflowLoader)
    if not isinstance(workflow, dict) or not isinstance(workflow.get("jobs"), dict):
        raise ValueError(f"{name}: expected a jobs mapping")
    trigger = workflow.get("on")
    events = [trigger] if isinstance(trigger, str) else trigger
    if not isinstance(events, (list, dict)) or not events or not all(isinstance(e, str) for e in events):
        raise ValueError(f"{name}: expected one or more workflow triggers")

    owned_jobs, hosted_jobs, calls = set(), set(), set()
    if not workflow["jobs"]:
        raise ValueError(f"{name}: empty jobs mapping")
    for job_name, job in workflow["jobs"].items():
        where = f"{name}: job {job_name}"
        if not isinstance(job, dict):
            raise ValueError(f"{where}: expected a job mapping")
        if "uses" in job:
            target = job["uses"]
            call = LOCAL_USE.fullmatch(target) if isinstance(target, str) else None
            if not call or "runs-on" in job:
                raise ValueError(f"{where}: expected a local reusable workflow")
            calls.add(call[1])
            continue
        label = job.get("runs-on")
        if label == list(OWNED_LABELS):
            owned_jobs.add(job_name)
            continue
        if label == MATRIX:
            strategy = job.get("strategy")
            matrix = strategy.get("matrix") if isinstance(strategy, dict) else None
            if not isinstance(matrix, dict) or set(matrix) != {"include"}:
                raise ValueError(f"{where}: expected explicit matrix runner legs")
            legs = matrix["include"]
            if not isinstance(legs, list) or not legs or not all(
                isinstance(leg, dict) and isinstance(leg.get("runner"), str)
                and leg["runner"] in HOSTED_LABELS for leg in legs
            ):
                raise ValueError(f"{where}: unrecognized matrix runner")
        elif not isinstance(label, str) or label not in HOSTED_LABELS:
            raise ValueError(f"{where}: runs-on {label!r} is not a label this check knows")
        hosted_jobs.add(job_name)
    return Workflow(frozenset(events), frozenset(owned_jobs), frozenset(hosted_jobs), frozenset(calls))


def validate(files: dict[str, str]) -> list[str]:
    """Return the names of workflows with owned jobs after validating the full graph."""
    workflows = {name: inspect_workflow(name, content) for name, content in files.items()}
    if NIGHTLY not in workflows:
        raise ValueError(f"{NIGHTLY} is not among the workflows")

    for name, workflow in workflows.items():
        for target in sorted(workflow.calls):
            if target not in workflows:
                raise ValueError(f"{name}: calls {target}, which is not among the workflows")
            if CALL_EVENT not in workflows[target].events:
                raise ValueError(f"{name}: calls {target}, which has no {CALL_EVENT} trigger")

    owned = sorted(name for name, workflow in workflows.items() if workflow.owned_jobs)
    if not owned:
        raise ValueError("no job is on the owned runners: this check has no subject")

    # A caller reaches owned runners whenever any workflow it calls does.
    reaches = set(owned)
    while True:
        callers = {name for name, workflow in workflows.items() if workflow.calls & reaches}
        if callers <= reaches:
            break
        reaches.update(callers)

    if NIGHTLY not in reaches:
        raise ValueError(f"{NIGHTLY} does not reach an owned runner")
    nightly = workflows[NIGHTLY]
    unexpected_events = nightly.events - NIGHTLY_EVENTS
    if unexpected_events:
        raise ValueError(f"{NIGHTLY}: reaches the owned runners and starts on "
                         + ", ".join(sorted(unexpected_events)))
    missing_events = NIGHTLY_EVENTS - nightly.events
    if missing_events:
        raise ValueError(f"{NIGHTLY}: missing required trigger(s): "
                         + ", ".join(sorted(missing_events)))
    missing_hosted = NIGHTLY_HOSTED_JOBS - nightly.hosted_jobs
    if missing_hosted:
        raise ValueError(f"{NIGHTLY}: required GitHub-hosted job(s): "
                         + ", ".join(sorted(missing_hosted)))

    for name in sorted(reaches - {NIGHTLY}):
        unexpected_events = workflows[name].events - {CALL_EVENT}
        if unexpected_events:
            raise ValueError(f"{name}: reaches the owned runners and starts on "
                             + ", ".join(sorted(unexpected_events)))
    return owned


def read(directory=WORKFLOWS):
    return {p.name: p.read_text() for p in sorted(directory.iterdir())
            if p.suffix in {".yaml", ".yml"} and p.is_file()}


def selftest(files):
    validate(files)
    owned_label = "[" + ", ".join(OWNED_LABELS) + "]"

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
            (changed(ci, "runs-on: ubuntu-latest", f"runs-on: {owned_label}"),
             "starts on pull_request"),
        "the PR workflow calls the shard workflow":
            (changed(ci, "\njobs:\n", "\njobs:\n  borrowed:\n    uses: ./.github/workflows/"
                     + shard + "\n"),
             "starts on pull_request"),
        "the shard workflow can also be started by a pull request":
            (changed(shard, "on:\n  workflow_call:", "on:\n  pull_request:\n  workflow_call:"),
             "starts on pull_request"),
        "a matrix leg is on the owned runners":
            (changed(ci, "runner: ubuntu-latest", "runner: self-hosted"),
             "matrix runner"),
        "a runner label nobody placed":
            (changed(ci, "runs-on: ubuntu-latest", "runs-on: self-hosted"),
             "not a label this check knows"),
        "the owned label, mistyped":
            (changed(shard, f"runs-on: {owned_label}", "runs-on: [self-hosted, shekyl-gates]"),
             "not a label this check knows"),
        "no job is on the owned runners":
            ({name: text.replace(f"runs-on: {owned_label}", "runs-on: ubuntu-latest")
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
        (directory / "extra.yaml").write_text(files[shard].replace("  workflow_call:", "  pull_request:\n  workflow_call:"))
        plants["alternate workflow extension on disk"] = ({**files, **read(directory)}, "starts on pull_request")
    start = files[NIGHTLY].index("  schedule:\n")
    stop = files[NIGHTLY].index("  workflow_dispatch:\n", start)
    dispatch_only = files[NIGHTLY][:start] + files[NIGHTLY][stop:]
    plants["dispatch without schedule"] = (
        {**files, NIGHTLY: dispatch_only}, "missing required trigger(s): schedule",
    )
    reporter = files[NIGHTLY].index("  report-red:\n")
    before, job = files[NIGHTLY][:reporter], files[NIGHTLY][reporter:]
    plants["failure reporter moved to an owned runner"] = (
        {**files, NIGHTLY: before + job.replace("runs-on: ubuntu-latest", f"runs-on: {owned_label}", 1)},
        "required GitHub-hosted job(s): report-red",
    )
    daily = "on: schedule\njobs:\n  work:\n    runs-on: " + owned_label
    plants["another scheduled entry point"] = ({**files, "other.yml": daily}, "other.yml: reaches")
    no_call = changed(shard, "  workflow_call:", "  workflow_dispatch:")
    plants["reusable workflow loses its callable trigger"] = (no_call, "which has no workflow_call trigger")

    for name, (planted, expected) in plants.items():
        try:
            validate(planted)
        except (ValueError, yaml.YAMLError) as error:
            if expected not in str(error):
                raise SystemExit(f"selftest: {name}: refused for another reason: {error}") from error
        else:
            raise SystemExit(f"selftest: not refused: {name}")
    print(f"selftest: {len(plants)} planted breaches refused, each for its own reason")


def main():
    files = read()
    if sys.argv[1:] == ["--selftest"]:
        selftest(files)
        return
    if sys.argv[1:]:
        raise SystemExit("usage: check_runner_boundary.py [--selftest]")
    try:
        owned = validate(files)
    except (ValueError, yaml.YAMLError) as error:
        raise SystemExit(str(error)) from error
    print(
        f"{len(files)} workflows: jobs on the owned runners in {', '.join(owned)}, "
        "reached only from a schedule or a dispatch; every other runner is GitHub's"
    )


if __name__ == "__main__":
    main()
