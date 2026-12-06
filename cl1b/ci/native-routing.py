"""Audit CL-1B native target ownership and select the historical focused suite.

A routing-only success is NOT evidence of a native experiment passing.
Dedicated campaigns retain their own commands, controls and artifacts.
"""
from pathlib import Path
import os
import re
import subprocess
from frozen_fixture_audit import audit_frozen_fixtures

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
TESTS = "cl0/crates/world/tests/"
FOCUSED = ".github/workflows/cl1b-focused.yml"


def read_names(filename):
    names = (HERE / filename).read_text().splitlines()
    if any(not re.fullmatch(r"cl1b_\w+", n) for n in names):
        raise ValueError(f"Invalid manifest: {filename}")
    if len(names) != len(set(names)):
        raise ValueError(f"Duplicate target: {filename}")
    return set(names)


def read_owners():
    owners = {}
    for row in (HERE / "dedicated-native-targets.tsv").read_text().splitlines():
        target, workflow = row.split("\t")
        if not re.fullmatch(r"cl1b_\w+", target) or target in owners:
            raise ValueError(f"Invalid or duplicate dedicated target: {target}")
        if not re.fullmatch(r"\.github/workflows/cl1b-[\w-]+\.yml", workflow):
            raise ValueError(f"Invalid workflow path: {workflow}")
        source = (ROOT / workflow).read_text()
        # These dedicated workflows use a literal push.paths entry and a
        # literal cargo --test target. Do not delegate based on a filename alone.
        push = re.search(r"(?m)^  push:\s*\n([\s\S]*?)(?=^  \S|^\S|\Z)", source)
        path_pattern = r"(?m)^\s*-\s*['\"]?" + re.escape(TESTS + target + ".rs") + r"['\"]?\s*$"
        if not push or not re.search(path_pattern, push.group(1)):
            raise ValueError(f"{workflow} lacks exact push trigger for {target}")
        if not re.search(r"--test\s+" + re.escape(target) + r"(?![\w-])", source):
            raise ValueError(f"{workflow} lacks native command for {target}")
        owners[target] = workflow
    return owners


def audit():
    focused = read_names("focused-native-targets.txt")
    legacy = read_names("legacy-dedicated-native-targets.txt")
    owners = read_owners()
    audit_frozen_fixtures(ROOT, TESTS, owners)
    dedicated = legacy | set(owners)
    if focused & dedicated or legacy & set(owners):
        raise ValueError("Native target has overlapping ownership")
    actual = {p.stem for p in (ROOT / TESTS).glob("cl1b_*.rs")}
    declared = focused | dedicated
    if actual != declared:
        raise ValueError(f"Unregistered: {sorted(actual - declared)}; absent: {sorted(declared - actual)}")
    if len(focused) != 104:
        raise ValueError(f"Historical focused denominator changed: {len(focused)}")
    print(f"Native ownership: {len(focused)} focused + {len(legacy)} legacy dedicated + {len(owners)} dedicated = {len(actual)}")
    return focused, dedicated


def requires_focused(dedicated):
    base = os.environ.get("DIFF_BASE_SHA", "")
    if os.environ.get("GITHUB_EVENT_NAME") == "workflow_dispatch" or not base or set(base) == {"0"}:
        return True
    if subprocess.run(["git", "cat-file", "-e", base + "^{commit}"], cwd=ROOT).returncode:
        return True
    changed = subprocess.check_output(
        ["git", "diff", "--name-only", "-z", base, "HEAD"], cwd=ROOT
    ).decode().split("\0")
    for path in changed:
        if path.startswith(("cl0/crates/world/src/", "cl1b/analysis/", "cl1b/ci/")) or path in {
            FOCUSED, "cl0/crates/world/Cargo.toml", "cl0/Cargo.toml", "cl0/Cargo.lock"
        }:
            return True
        if path.startswith(TESTS + "cl1b_") and path.endswith(".rs"):
            if Path(path).stem not in dedicated:
                return True
    return False


def main():
    _, dedicated = audit()
    if "GITHUB_OUTPUT" not in os.environ:
        return
    run = requires_focused(dedicated)
    with open(os.environ["GITHUB_OUTPUT"], "a") as output:
        output.write(f"run_focused={'true' if run else 'false'}\n")
    if not run:
        print("Routing audit only; dedicated push workflows own the native evidence. No focused native execution claimed.")


if __name__ == "__main__":
    main()
