"""Run one batch of requests through the implementation under test.

The adapter is a separate program chosen by BDD_ADAPTER, so that step
definitions carry no knowledge of the implementation language. With no
BDD_ADAPTER the adapter is the debug binary of this repository; it is built
once, before the first request of a test process.
"""

import functools
import json
import os
import shlex
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BINARY = "datelogic-adapter"


@functools.cache
def command():
    """The adapter command line as a tuple of words."""
    override = os.environ.get("BDD_ADAPTER")
    if override:
        return tuple(shlex.split(override))
    subprocess.run(["cargo", "build", "--quiet", "--bin", BINARY], cwd=ROOT, check=True)
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    return (str(ROOT / target / "debug" / BINARY),)


def run(family, requests):
    """Return one result per request, all made in one fresh process."""
    env = {"PATH": os.environ["PATH"], "TZ": "Etc/UTC",
           "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"}
    done = subprocess.run(
        command(), input=json.dumps({"family": family, "requests": requests}),
        capture_output=True, text=True, env=env, check=False)
    if done.returncode != 0:
        raise AssertionError(
            f"adapter exit {done.returncode}: {done.stderr[-4000:]}")
    results = json.loads(done.stdout)["results"]
    assert len(results) == len(requests), "one result is needed for each request"
    for request, result in zip(requests, results):
        # A rejection is an answer. A missing feature is not.
        if result.get("error") == "not-implemented":
            raise AssertionError(f"not implemented: {family} {request['op']}")
    return results
