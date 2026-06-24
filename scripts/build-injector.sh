#!/usr/bin/env bash
# GEB-L3
# Input: assets/injector/src/*.ts
# Output: assets/injector/dist/injector.bundle.js
# Pos: scripts/build-injector.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/assets/injector"

if [[ ! -d node_modules ]]; then
  npm install
fi

npm run build
echo "injector built: assets/injector/dist/injector.bundle.js"