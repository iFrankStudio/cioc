"""Audit literal include! dependencies of the modularized C38 and C39-R21 native studies.

This is a structural check, not native experimental evidence.
"""
from pathlib import Path
import re

INCLUDE = re.compile(r'\binclude!\s*\(\s*"([^"\n]+)"\s*\)')
SCOPE = re.compile(r"cl1b_c(?:19[ab]|20|21)_paid_|cl1b_c38_|cl1b_c39_r(?:3|20[abcd]|21[abfghjkl])_")
SHARED = {"c19_c21_frozen_shared", "c38_frozen_shared", "c39_r20cd_shared", "c39_r21gh_shared", "c39_r21jk_shared"}


def push_paths(source):
    push = re.search(r"(?m)^  push:\s*\n([\s\S]*?)(?=^  \S|^\S|\Z)", source)
    if not push:
        raise ValueError("Missing push configuration")
    paths = re.search(r"(?m)^    paths:\s*\n((?:^      - [^\n]+\n?)+)", push.group(1))
    if not paths:
        raise ValueError("Missing literal push.paths configuration")
    return [line.strip()[2:].strip().strip("'\042") for line in paths.group(1).splitlines()]


def covers(pattern, path):
    # Exact paths and directory/** are the supported declarations for
    # these fixtures; unsupported broad globs cannot silently certify coverage.
    return pattern == path or (
        pattern.endswith("/**") and path.startswith(pattern[:-2])
    )


def is_watched(patterns, path):
    watched = False
    for pattern in patterns:
        if pattern.startswith("!"):
            if covers(pattern[1:], path):
                watched = False
        elif covers(pattern, path):
            watched = True
    return watched


def dependencies(entry, tests):
    seen = set()
    visiting = set()

    def walk(path):
        if path in visiting:
            raise ValueError(f"Include cycle: {path}")
        if path in seen:
            return
        if not path.is_file():
            raise ValueError(f"Missing included file: {path}")
        if not path.is_relative_to(tests):
            raise ValueError(f"Include escapes integration test tree: {path}")
        visiting.add(path)
        source = path.read_text()
        includes = INCLUDE.findall(source)
        if len(includes) != len(re.findall(r"\binclude!\s*\(", source)):
            raise ValueError(f"Unsupported nonliteral include in {path}")
        for name in includes:
            child = (path.parent / name).resolve()
            if not child.is_relative_to(tests):
                raise ValueError(f"Include escapes integration test tree: {child}")
            if path != entry:
                parent_dir = path.relative_to(tests).parts[0]
                child_dir = child.relative_to(tests).parts[0]
                if child_dir != parent_dir and child_dir not in SHARED:
                    raise ValueError(f"Direct cross-study include: {path} -> {child}")
            walk(child)
        visiting.remove(path)
        seen.add(path)

    walk(entry)
    return seen


def audit_frozen_fixtures(root, tests_rel, owners):
    tests = (root / tests_rel).resolve()
    checked = 0
    edges = 0
    for target, workflow in sorted(owners.items()):
        if not SCOPE.match(target):
            continue
        entry = tests / (target + ".rs")
        # Legacy monolithic experiments retain their existing native gate.
        if not INCLUDE.search(entry.read_text()):
            continue
        deps = dependencies(entry, tests)
        patterns = push_paths((root / workflow).read_text())
        for path in sorted(deps):
            rel = path.relative_to(root).as_posix()
            if not is_watched(patterns, rel):
                raise ValueError(f"{workflow} does not watch {target} dependency {rel}")
        checked += 1
        edges += len(deps) - 1
    print(f"Frozen fixture coverage: {checked} modular targets, {edges} target-to-dependency references")
