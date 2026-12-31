#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../gallery"
export NSH_TEST_TARGET=linux
failed=0
for file in composer-live-caret composer-hold-mouse folder-delayed sidebar-row-actions \
            native-overlay-gaps status-paint code-auto scroller-feel scroller-dock; do
  echo "Testing GTK $file"
  ../scripts/native.sh nsh test --target linux "tests/$file.test.tsx" || failed=1
done
node ../scripts/test-selection.ts || failed=1
node ../scripts/test-composer-drop.ts || failed=1
exit "$failed"
