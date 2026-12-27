"""Exercise scope fallbacks and the public privacy rules with synthetic inputs."""

import os
from pathlib import Path
import runpy
import subprocess
import unittest
from unittest.mock import patch

classify = runpy.run_path("scripts/ci-scope.py")["classify"]
issues = runpy.run_path("scripts/ci-privacy.py")["issues"]


def delta(path):
    return b":100644 100644 a b M\0" + path + b"\0"


class Checks(unittest.TestCase):
    def scope(self, *responses, event="pull_request", base="base"):
        with patch.dict(os.environ, GITHUB_EVENT_NAME=event, BASE=base, TIP="tip"), \
                patch.object(subprocess, "check_output", side_effect=responses):
            return classify()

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


if __name__ == "__main__":
    unittest.main()
