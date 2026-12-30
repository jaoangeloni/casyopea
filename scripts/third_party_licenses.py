import json
import subprocess
import tarfile
import sys
from pathlib import Path

BINARY = "casyopea"
LICENSE_FILE_PREFIXES = ("license", "licence", "copying", "notice", "unlicense")


def metadata(target):
    subprocess.run(["cargo", "fetch", "--locked", "--quiet", "--target", target], check=True)
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target]
    return json.loads(subprocess.run(command, check=True, capture_output=True, encoding="utf-8").stdout)


def shipped_packages(data):
    packages = {package["id"]: package for package in data["packages"]}
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    workspace = set(data["workspace_members"])
    root = next(id for id in workspace if packages[id]["name"] == BINARY)
    seen, waiting = set(), [root]
    while waiting:
        id = waiting.pop()
        if id in seen:
            continue
        seen.add(id)
        for dependency in nodes[id]["deps"]:
            is_normal = any(kind["kind"] is None for kind in dependency["dep_kinds"])
            if is_normal:
                waiting.append(dependency["pkg"])
    shipped = [packages[id] for id in seen - workspace if not is_proc_macro(packages[id])]
    return sorted(shipped, key=lambda package: (package["name"], package["version"]))


def is_proc_macro(package):
    return any("proc-macro" in target["kind"] for target in package["targets"])


def is_license_file(name):
    return name.lower().startswith(LICENSE_FILE_PREFIXES)


def license_texts(package):
    folder = Path(package["manifest_path"]).parent
    if folder.is_dir():
        files = sorted(path for path in folder.iterdir() if path.is_file() and is_license_file(path.name))
        return [(path.name, path.read_text(encoding="utf-8", errors="replace").strip()) for path in files]
    return texts_in_crate_file(folder)


def texts_in_crate_file(folder):
    registry = folder.parent.parent.parent
    crate_file = registry / "cache" / folder.parent.name / f"{folder.name}.crate"
    with tarfile.open(crate_file) as archive:
        members = [
            member for member in archive.getmembers()
            if member.isfile() and member.name.count("/") == 1 and is_license_file(member.name.split("/")[1])
        ]
        members.sort(key=lambda member: member.name)
        return [
            (member.name.split("/")[1], archive.extractfile(member).read().decode("utf-8", "replace").strip())
            for member in members
        ]


def notice(package, first_seen):
    heading = f"{package['name']} {package['version']}"
    lines = [heading, "=" * len(heading), f"License: {package['license'] or 'see below'}"]
    if package.get("repository"):
        lines.append(f"Source: {package['repository']}")
    texts = license_texts(package)
    if not texts:
        lines.append("No license file is included in this package; its license is the one named above.")
    for name, text in texts:
        if text in first_seen:
            lines += ["", f"--- {name}: the same text as in {first_seen[text]} ---"]
        else:
            first_seen[text] = heading
            lines += ["", f"--- {name} ---", "", text]
    return "\n".join(lines)


def main():
    target, output = sys.argv[1], Path(sys.argv[2])
    packages = shipped_packages(metadata(target))
    intro = (
        f"Casyopea includes the following {len(packages)} packages. "
        "Each one is listed with its license and the license files it ships with."
    )
    first_seen = {}
    notices = [notice(package, first_seen) for package in packages]
    output.write_text("\n\n\n".join([intro, *notices]) + "\n", encoding="utf-8", newline="\n")
    print(f"{output}: {len(packages)} packages")


if __name__ == "__main__":
    main()
