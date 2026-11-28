#!/usr/bin/env bash
# Rewrites the "Supported platforms" table in README.md from platform-*.txt rows.
# Usage: scripts/update_readme_platforms.sh dist/platform-*.txt
set -euo pipefail

readme=README.md
rows=$(cat "$@" | sort)
table=$(printf '%s\n%s\n%s' \
  "| Platform | Architecture | Built on | Packages |" \
  "|---|---|---|---|" \
  "$rows")

TABLE="$table" awk '
  /<!-- PLATFORMS:START -->/ { print; print ENVIRON["TABLE"]; skip = 1; next }
  /<!-- PLATFORMS:END -->/ { skip = 0 }
  !skip { print }
' "$readme" > "$readme.tmp"
mv "$readme.tmp" "$readme"
