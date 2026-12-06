"""Run a deterministic, exhaustive partition of Cargo workspace test targets.

Integration test targets are enumerated by Cargo, not by the historical CL1B
routing manifest. The separate 'other' shard covers non-integration targets
and doctests. All commands preserve the default debug profile and locked
dependencies; failures do not prevent later packages in the same shard.
"""
import collections
import json
import subprocess
import sys

shard, count = sys.argv[1], int(sys.argv[2])
assert count > 0
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
    text=True,
))
members = set(metadata["workspace_members"])
targets = sorted(
    (p["name"], t["name"])
    for p in metadata["packages"] if p["id"] in members
    for t in p["targets"] if "test" in t["kind"] and t["test"]
)
assert len(targets) == len(set(targets)), "ambiguous integration targets"
parts = [targets[i::count] for i in range(count)]
assert sorted(t for part in parts for t in part) == targets
assert all(parts), "empty shard; check workspace layout"
print(json.dumps({"integration_target_count": len(targets),
                  "partition": [len(part) for part in parts],
                  "selected_shard": shard}, sort_keys=True), flush=True)
commands = []
if shard == "other":
    commands.append(["cargo", "test", "--locked", "--workspace",
                     "--lib", "--bins", "--examples", "--no-fail-fast"])
    commands.append(["cargo", "test", "--locked", "--workspace", "--doc"])
else:
    i = int(shard)
    assert 0 <= i < count
    packages = collections.defaultdict(list)
    for package, target in parts[i]:
        packages[package].append(target)
    for package, names in sorted(packages.items()):
        command = ["cargo", "test", "--locked", "-p", package, "--no-fail-fast"]
        for name in names:
            command.extend(["--test", name])
        commands.append(command)
failed = []
for command in commands:
    print("RUN", json.dumps(command), flush=True)
    result = subprocess.run(command, check=False)
    if result.returncode:
        failed.append({"command": command, "exit": result.returncode})
print(json.dumps({"shard": shard, "failures": failed}), flush=True)
sys.exit(bool(failed))
