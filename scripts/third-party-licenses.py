#!/usr/bin/env python3
"""Writes THIRD-PARTY-LICENSES.md: every package a build of ferrotta contains, with its license.

Run it from the project's folder after dependencies changed:

    python3 scripts/third-party-licenses.py
"""
import json
import subprocess

metadata = json.loads(subprocess.run(
    ["cargo", "metadata", "--format-version", "1"], check=True, capture_output=True, text=True
).stdout)
nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
packages = {package["id"]: package for package in metadata["packages"]}
root = metadata["resolve"]["root"]

# What a build links: everything reached from the application, leaving out what only tests use.
linked, waiting = set(), [root]
while waiting:
    current = waiting.pop()
    if current in linked:
        continue
    linked.add(current)
    for dependency in nodes[current]["deps"]:
        if any(kind["kind"] in (None, "build") for kind in dependency["dep_kinds"]):
            waiting.append(dependency["pkg"])

crates = sorted(
    {(p["name"], p["version"], p["license"] or "see the package", p["repository"] or "")
     for p in (packages[i] for i in linked if i != root)}
)

lock = json.load(open("package-lock.json"))
modules = sorted(
    {(path.split("node_modules/")[-1], entry.get("version", ""), entry.get("license") or "see the package")
     for path, entry in lock["packages"].items()
     if path and not entry.get("dev") and not entry.get("devOptional")}
)

lines = [
    "# Third-party licenses",
    "",
    "ferrotta is built on open-source packages. Each of them stays under its own license, which",
    "applies to that package's part of ferrotta. The full license texts are part of each package's",
    "source, which the links lead to.",
    "",
    "This file is written by `scripts/third-party-licenses.py`. Don't edit it by hand.",
    "",
    f"## Rust packages ({len(crates)})",
    "",
    "| Package | Version | License | Source |",
    "| --- | --- | --- | --- |",
]
lines += [f"| {name} | {version} | {license} | {source} |" for name, version, license, source in crates]
lines += [
    "",
    f"## JavaScript packages ({len(modules)})",
    "",
    "| Package | Version | License | Source |",
    "| --- | --- | --- | --- |",
]
lines += [
    f"| {name} | {version} | {license} | https://www.npmjs.com/package/{name} |"
    for name, version, license in modules
]

open("THIRD-PARTY-LICENSES.md", "w").write("\n".join(lines) + "\n")
print(f"{len(crates)} Rust packages, {len(modules)} JavaScript packages")
