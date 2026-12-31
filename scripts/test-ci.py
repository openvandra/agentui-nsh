"""Exercise scope fallbacks and the public privacy rules with synthetic inputs."""

import os
import itertools
from pathlib import Path
import runpy
import subprocess
import unittest
from unittest.mock import patch

classify = runpy.run_path("scripts/ci-scope.py")["classify"]
privacy = runpy.run_path("scripts/ci-privacy.py")
issues = privacy["issues"]


def delta(path):
    return b":100644 100644 a b M\0" + path + b"\0"


class Checks(unittest.TestCase):
    def scope(self, *responses, event="pull_request", base="base"):
        with patch.dict(os.environ, GITHUB_EVENT_NAME=event, BASE=base, TIP="tip"), \
                patch.object(subprocess, "check_output", side_effect=responses):
            return classify()

    def test_linux_only_gate(self):
        workflow = Path(".github/workflows/ci.yml").read_text()
        for path in Path(".github/workflows").glob("*.y*ml"):
            self.assertNotRegex(path.read_text(), r"(?i)macos-|self-hosted")
        self.assertIn("needs: [policy, linux, darwin-build]", workflow)
        self.assertIn("if: always()", workflow)
        gate = workflow.split("  required:\n", 1)[1]
        script = gate.split("        run: |\n", 1)[1]
        script = "\n".join(line[10:] for line in script.splitlines())
        states = ("success", "skipped", "failure", "cancelled")
        for scope, policy, linux, darwin in itertools.product(
                ("full", "docs", "invalid"), states, states, states):
            result = subprocess.run(["bash", "-e", "-c", script],
                                    env={**os.environ, "POLICY": policy, "SCOPE": scope,
                                         "LINUX": linux, "DARWIN_BUILD": darwin},
                                    capture_output=True)
            expected = "success" if scope == "full" else "skipped"
            passes = scope != "invalid" and policy == "success" and linux == darwin == expected
            self.assertEqual(result.returncode == 0, passes,
                             (scope, policy, linux, darwin))

    def test_docs(self):
        doc = delta(b"README.md") + delta(b"docs/usage.md")
        self.assertEqual(self.scope(b"base tip", b"common", doc, doc), "docs")
        self.assertEqual(self.scope(b"tip", doc, event="push"), "docs")
        for data in (delta(b"gallery/fixture.md"), delta(b"src/lib.rs") + doc,
                     delta(b".github/workflows/ci.yml"), doc.replace(b"100644", b"120000")):
            self.assertEqual(self.scope(b"base tip", b"common", doc, data), "full")
            self.assertEqual(self.scope(b"base tip", b"common", data), "full")

    def test_unknown(self):
        self.assertEqual(self.scope(event="push", base="0" * 40), "full")
        for inputs in [(b"wrong",), (b"base tip", b"a b"), (b"base tip", b"base", b""),
                       (subprocess.CalledProcessError(1, "git"),)]:
            self.assertEqual(self.scope(*inputs), "full")

    def test_privacy(self):
        for value in [b"/" + b"Users" + b"/sample", b"192." + b"168.1.2",
                      b"https://" + b"sample.lan", b"person@" + b"sample.invalid"]:
            self.assertTrue(list(issues(Path("file"), value)))
        self.assertTrue(list(issues(Path(".env"), b"")))
        self.assertFalse(list(issues(Path("file"), b"sam@example.com")))
        self.assertFalse(list(issues(Path("file"), b"Contact sam@example.com.")))
        self.assertTrue(list(issues(Path("file"), b"sam@example.com" + b".invalid")))

    def test_privacy_covers_each_commit(self):
        private = b"/" + b"Users" + b"/sample"
        trailer = b"\n\nCo-authored-by: Lee <lee@" + b"sample.invalid>"

        def found(*responses):
            with patch.object(subprocess, "check_output", side_effect=responses):
                return [rule for text in privacy["commits"]("base", "tip") for rule in issues(Path("commit"), text)]

        self.assertEqual(found(b"one", b"Edit" + trailer, b"+++ b/file\n+text\n-" + private), [])
        added = b"+++ b/file\n+" + private
        removed = b"+++ b/file\n-" + private
        self.assertEqual(found(b"two one", b"Remove", removed, b"Add", added), ["home directory"])
        for message in (b"From " + private, b"Edit" + trailer + b" " + private, b"Signed-off-by: " + private):
            self.assertIn("home directory", found(b"one", message, b""))
        windows = b"C:" + b"\\Users" + b"\\sample"
        self.assertIn("home directory", found(b"one", b"Signed-off-by: Lee <" + windows + b">", b""))
        self.assertEqual(found(b"one", b"Signed-off-by: Lee 192." + b"168.1.2 <lee@" + b"sample.invalid>", b""), ["private IPv4"])
        with self.assertRaises(subprocess.CalledProcessError):
            found(subprocess.CalledProcessError(1, "git"))
        with patch.object(subprocess, "check_output", return_value=b"") as git:
            self.assertEqual(list(privacy["commits"]("0" * 40, "tip")), [])
            git.assert_called_once_with(("git", "rev-list", "tip"))


if __name__ == "__main__":
    unittest.main()
