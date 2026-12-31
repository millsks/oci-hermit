"""Get a release ready: set the version everywhere it is written, and make sure CHANGELOG.md has its section.

The Tag a release workflow (.github/workflows/tag-release.yml) runs

    pixi run -e package python -I packaging/prepare_release.py [X.Y.Z]

then commits what changed and pushes the commit with the tag vX.Y.Z, which starts release.yml. With no version it
takes the workspace's version if no release has it yet, and otherwise raises the last number of the newest tag.

The version goes into the workspace's Cargo.toml (the workspace version and the pins on hermit-proto and
hermit-win), the workspace crates in Cargo.lock, and the `oci-hermit X.Y.Z (control protocol A.B)` lines the docs
show. A CHANGELOG.md section for the version that is already there (written by hand in a pull request) is kept as it
is; otherwise git-cliff writes one from the Conventional Commits since the last release. Running it again for a
version already prepared changes nothing, so a release prepared in a pull request is tagged as it was merged.
"""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CARGO = ROOT / "Cargo.toml"
LOCK = ROOT / "Cargo.lock"
CHANGELOG = ROOT / "CHANGELOG.md"
PROTO = ROOT / "crates" / "hermit-proto" / "src" / "lib.rs"
# The workspace's own crates, all at the workspace version.
CRATES = ("oci-hermit", "hermit-agent", "hermit-proto", "hermit-win")
# Files that show `oci-hermit X.Y.Z (control protocol A.B)`, as `oci-hermit version` prints it.
VERSION_LINES = (
    ROOT / "crates" / "oci-hermit" / "src" / "main.rs",
    ROOT / "docs" / "cli.md",
    ROOT / "docs" / "configuration.md",
    ROOT / "docs" / "getting-started.md",
)
SEMVER = re.compile(r"\d+\.\d+\.\d+")


def git(*arguments: str) -> str:
    return subprocess.run(["git", *arguments], cwd=ROOT, check=True, capture_output=True, text=True).stdout.strip()


def parse(version: str) -> tuple[int, int, int]:
    major, minor, patch = (int(part) for part in version.split("."))
    return major, minor, patch


def workspace_version() -> str:
    found = re.search(r'(?ms)^\[workspace\.package\].*?^version = "([^"]*)"', CARGO.read_text(encoding="utf-8"))
    if not found:
        sys.exit("Cargo.toml has no [workspace.package] version.")
    return found[1]


def choose(wanted: str) -> str:
    """The version to release: `wanted`; else the workspace's version if no release has it yet (it was prepared in a
    pull request); else the newest release's with its last number raised."""
    if wanted and not SEMVER.fullmatch(wanted):
        sys.exit(f"{wanted} isn't a version such as 0.4.0.")
    current = workspace_version()
    tags = [tag for tag in git("tag", "--list", "v*").splitlines() if SEMVER.fullmatch(tag[1:])]
    if not tags:
        return wanted or current
    newest = max(tags, key=lambda tag: parse(tag[1:]))
    if wanted:
        version = wanted
    elif parse(current) > parse(newest[1:]):
        version = current
    else:
        major, minor, patch = parse(newest[1:])
        version = f"{major}.{minor}.{patch + 1}"
    if parse(version) <= parse(newest[1:]):
        sys.exit(f"{version} isn't newer than {newest[1:]}, the last release.")
    if parse(version) < parse(current):
        sys.exit(f"{version} is older than the workspace's version, {current}.")
    if not git("diff", "--name-only", newest, "HEAD"):
        sys.exit(f"Nothing has changed since {newest}.")
    return version


def set_versions(version: str) -> None:
    """Writes `version` into Cargo.toml, Cargo.lock and the docs' version lines."""
    text = CARGO.read_text(encoding="utf-8")
    text, count = re.subn(
        r'(?ms)^(\[workspace\.package\].*?^version = )"[^"]*"', rf'\1"{version}"', text, count=1
    )
    if count != 1:
        sys.exit("Cargo.toml has no [workspace.package] version.")
    text = re.sub(r'(path = "crates/hermit-[a-z]+", version = )"[^"]*"', rf'\1"{version}"', text)
    CARGO.write_text(text, encoding="utf-8")

    lock = LOCK.read_text(encoding="utf-8")
    for crate in CRATES:
        lock, count = re.subn(
            rf'(?m)^(name = "{re.escape(crate)}"\nversion = )"[^"]*"', rf'\1"{version}"', lock, count=1
        )
        if count != 1:
            sys.exit(f"Cargo.lock has no {crate}.")
    LOCK.write_text(lock, encoding="utf-8")

    found = re.search(r"PROTOCOL_VERSION: \(u16, u16\) = \((\d+), (\d+)\)", PROTO.read_text(encoding="utf-8"))
    if not found:
        sys.exit(f"{PROTO.relative_to(ROOT)} has no PROTOCOL_VERSION.")
    line = f"oci-hermit {version} (control protocol {found[1]}.{found[2]})"
    for path in VERSION_LINES:
        old = path.read_text(encoding="utf-8")
        new = re.sub(r"oci-hermit \d+\.\d+\.\d+ \(control protocol \d+\.\d+\)", line, old)
        path.write_text(new, encoding="utf-8")


def changelog(version: str) -> None:
    """Adds a git-cliff section for `version` above the newest one, unless CHANGELOG.md has one already."""
    text = CHANGELOG.read_text(encoding="utf-8")
    if re.search(rf"(?m)^## {re.escape(version)} \(", text):
        print(f"CHANGELOG.md already has {version}; keeping it")
        return
    section = subprocess.run(
        ["git-cliff", "--unreleased", "--tag", f"v{version}", "--strip", "header"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    if not section.startswith("## ") or "\n### " not in section:
        sys.exit("No commit since the last release belongs in the changelog; write its section by hand.")
    first = re.search(r"(?m)^## ", text)
    at = first.start() if first else len(text)
    CHANGELOG.write_text(text[:at] + section + "\n\n" + text[at:], encoding="utf-8")


def main() -> None:
    wanted = sys.argv[1].removeprefix("v") if len(sys.argv) > 1 else ""
    version = choose(wanted)
    set_versions(version)
    changelog(version)
    if output := os.environ.get("GITHUB_OUTPUT"):
        with open(output, "a", encoding="utf-8") as file:
            file.write(f"version={version}\n")
    print(f"Ready to release {version}")


if __name__ == "__main__":
    main()
