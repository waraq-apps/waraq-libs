#!/usr/bin/env python3
"""Runs the tests of the crates CI names, and fails when tests would be skipped without a word.

A test can be skipped silently in two ways: it sits behind a feature no step turns on, or a test
target ends up with nothing to run. Both fail here: every feature that gates tests in a named crate
must be in its list below, every test target must run at least one test, and so must every crate.
"""
import pathlib
import re
import subprocess
import sys
import tomllib

# crate folder -> the features its tests need
CRATES = {
    "i18n": [], "ui": [], "nightly": [], "fonts-build": [], "cms": [],
    "gridwaraq-format": [], "deckwaraq-format": [], "infographics-pptx": [], "icons": [],
    "update": ["screen-testing"], "dialogs": ["screen-testing"], "print": ["screen-testing"],
    "menu": ["screen-testing"], "automation": ["screen-testing", "ui"], "control": ["agents"],
    "svg": ["tree", "tree-render"], "ai-panel": ["net", "keystore", "web"],
    "infographics": ["egui"], "text": ["screen-testing", "find", "spell", "font-picker"], "pages": ["screen-testing"],
    "ui-widgets": [], "ui-panels": [], "ui-patterns": [], "ui-shell": [],
}


def gates(crate):
    """The features that decide whether some test of the crate is compiled at all."""
    manifest = tomllib.loads((crate / "Cargo.toml").read_text(encoding="utf-8"))
    found = {f for target in manifest.get("test", []) for f in target.get("required-features", [])}
    for source in crate.rglob("*.rs"):
        text = source.read_text(encoding="utf-8", errors="replace")
        found |= set(re.findall(r'cfg\(all\(test,\s*feature\s*=\s*"([\w-]+)"\)\)', text))
        if "tests" in source.relative_to(crate).parts:
            found |= set(re.findall(r'(?m)^#!\[cfg\(feature\s*=\s*"([\w-]+)"\)\]', text))
    return found, manifest


def main():
    # test messages hold text in every script; the console's own encoding on Windows does not
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    problems = []
    for name, features in CRATES.items():
        crate = pathlib.Path("crates") / name
        if not (crate / "Cargo.toml").is_file():
            problems.append(f"{name}: named here but not in the workspace")
            continue
        needed, manifest = gates(crate)
        # a feature that another listed feature or a default turns on counts as listed
        table = manifest.get("features", {})
        on, queue = set(), list(features) + table.get("default", [])
        while queue:
            f = queue.pop()
            if f not in on:
                on.add(f)
                queue += [x for x in table.get(f, []) if x in table]
        if needed - on:
            problems.append(f"{name}: tests behind features that are not turned on: {sorted(needed - on)}")
        command = ["cargo", "test", "--locked", "--no-fail-fast", "-p", manifest["package"]["name"]]
        if features:
            command += ["--features", ",".join(features)]
        print("::group::" + " ".join(command), flush=True)
        run = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                               encoding="utf-8", errors="replace")
        target, total, empty = None, 0, []
        for line in run.stdout:
            print(line, end="", flush=True)
            plain = re.sub(r"\x1b\[[0-9;]*m", "", line)
            if m := re.match(r"\s*Running (?:unittests )?(\S+)", plain):
                target = m[1].replace("\\", "/")
            elif m := re.search(r"test result: \w+\. (\d+) passed; (\d+) failed", plain):
                ran = int(m[1]) + int(m[2])
                total += ran
                if target and target.startswith("tests/") and ran == 0:
                    empty.append(target)
                target = None
        code = run.wait()
        print("::endgroup::", flush=True)
        print(f"{name}: {total} tests ran, exit {code}", flush=True)
        if code:
            problems.append(f"{name}: cargo test failed")
        if total == 0:
            problems.append(f"{name}: no test ran")
        problems += [f"{name}: {t} ran no test" for t in empty]
    for p in problems:
        print("::error::" + p)
    sys.exit(1 if problems else 0)


main()
