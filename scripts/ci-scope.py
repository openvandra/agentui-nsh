"""Skip heavy jobs only for plain documentation on both sides of a merge."""

import os
import subprocess


def git(*args):
    return subprocess.check_output(["git", *args])


def docs_only():
    base, tip = os.environ["BASE"], os.environ["TIP"]
    if not base or base == "0" * 40:
        return False
    if os.environ["GITHUB_EVENT_NAME"] == "pull_request":
        if git("show", "-s", "--format=%P", "HEAD").decode().split() != [base, tip]:
            return False
        common = git("merge-base", "--all", base, tip).split()
        if len(common) != 1:
            return False
        pairs = [(common[0].decode(), tip), (base, "HEAD")]
    elif os.environ["GITHUB_EVENT_NAME"] == "push" and git("rev-parse", "HEAD").decode().strip() == tip:
        pairs = [(base, tip)]
    else:
        return False
    for pair in pairs:
        raw = git("diff", "--no-renames", "--raw", "-z", "--ignore-submodules=none", *pair, "--")
        parts = raw.split(b"\0")
        if not raw or parts.pop() or len(parts) % 2:
            return False
        for record, path in zip(parts[::2], parts[1::2]):
            old, new, _, _, status = record.removeprefix(b":").split()
            if {old, new} - {b"100644", b"000000"} or status not in (b"M", b"D", b"A"):
                return False
            if not path.endswith(b".md") or (b"/" in path and not path.startswith(b"docs/")):
                return False
    return True


def classify():
    try:
        return "docs" if docs_only() else "full"
    except (KeyError, ValueError, OSError, subprocess.CalledProcessError):
        return "full"


if __name__ == "__main__":
    print("scope=" + classify())
