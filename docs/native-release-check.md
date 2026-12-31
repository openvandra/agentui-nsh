# Native macOS release acceptance

Daily Actions use GitHub-hosted Linux only. Linux Rust, gallery headless and
Darwin ARM64 test-executable cross-build checks are not native acceptance.
Before release, run the preserved native checks separately on a real Apple
Silicon Mac (macOS 15 or later) in an unlocked, logged-in graphical desktop.
Install Xcode Command Line Tools and a current Rust toolchain with Cargo, plus
Node.js 26. Allow any OS permissions requested by the native test harness and
avoid other applications or test sessions stealing keyboard focus/clipboard.
Network access to the pinned NSH release and Cargo dependencies is required.

From the repository root, in bash:

```bash
set -euo pipefail
export RUNNER_TEMP="$(mktemp -d)"
export GITHUB_PATH="$RUNNER_TEMP/github-path"
bash scripts/ci-nsh-install.sh # verifies the macOS ARM64 NSH 0.8.1 digest
export PATH="$RUNNER_TEMP/nsh/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target"
# Keep the default machine-wide native lock; do not run parallel native checks.
bash scripts/ci-macos.sh
```

Keep the exit status and complete output with the release evidence; failures
block native acceptance. The script runs all nine original suites sequentially:
composer-live-caret, composer-hold-mouse, folder-delayed, sidebar-row-actions,
native-overlay-gaps, status-paint, code-auto, scroller-feel and scroller-dock.
It then runs both native wrappers, test-selection.ts and test-composer-drop.ts.
The latter stages two distinct real files and verifies both drop and paste read
access (size and bytes), so a drop grant cannot satisfy the paste assertion.

Headless executes the discoverable suites too, but does not prove AppKit window
painting, focus/hover, keyboard-to-clipboard copying, live caret restoration,
the native folder path Backspace caret, native List gesture/prepend compensation,
or real window/dock geometry. Selection's five native contracts (toolbar
activation/clearing and quote text, TooLong, OutsideRegion, 200 stable regions,
and Escape/reselection/Tab/arrow activation) are outside headless discovery:
headless selectAll does not emit native selection events. Real file drop/paste
authorization is also outside headless discovery. Native mouse-hold uses a drag
path rather than headless custom hold timing. The two already-skipped overlay
Right/Enter and Sheet Escape cases remain skipped, not passed. Record any skips
separately; neither this command nor Linux green claims those assertions passed.
No test source, wrapper or assertion is removed by the scheduling change.
