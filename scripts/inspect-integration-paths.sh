#!/usr/bin/env bash
set -euo pipefail

# shellcheck disable=SC1091
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/wsl-env.sh"

cd "$ROOT_DIR/programs/token_release"

echo "pwd: $(pwd)"
echo "manifest target path: $(python3 - <<'PY'
from pathlib import Path
print((Path.cwd() / "../../target/deploy").resolve())
PY
)"

ls -ld ../../target ../../target/deploy
ls -l ../../target/deploy/token_release.so ../../target/deploy/token_release-keypair.json
