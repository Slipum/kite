#!/usr/bin/env bash
# Rewrites the "Supported platforms" badges in README.md (shields.io) from
# platform-*.txt lines made by scripts/package.sh.
# Line format: name|minimum version|architecture|color|logo|logo color
# Usage: scripts/update_readme_platforms.sh dist/platform-*.txt
set -euo pipefail

readme=README.md
repo=slipum/kite

# Same OS built for several architectures becomes one badge: "11+ · arm64, x86_64".
badges=$(cat "$@" | awk -F'|' -v repo="$repo" '
  function esc(text) {            # shields.io static badge escaping
    gsub(/_/, "__", text); gsub(/-/, "--", text); gsub(/ /, "%20", text)
    gsub(/\+/, "%2B", text); gsub(/,/, "%2C", text)
    return text
  }
  {
    name = $1
    if (!(name in seen)) { seen[name] = 1; order[++count] = name
      min[name] = $2; color[name] = $4; logo[name] = $5; logo_color[name] = $6 }
    if (archs[name] == "") archs[name] = $3; else archs[name] = archs[name] ", " $3
  }
  END {
    for (i = 1; i <= count; i++) {
      n = order[i]
      message = esc(min[n] " · " archs[n])
      gsub(/·/, "%C2%B7", message)
      printf "[![%s](https://img.shields.io/badge/%s-%s-%s?style=flat-square&labelColor=1D1F24&logo=%s&logoColor=%s)](https://github.com/%s/releases)\n",
        n, esc(n), message, color[n], logo[n], logo_color[n], repo
    }
  }')

BADGES="$badges" awk '
  /<!-- PLATFORMS:START -->/ { print; print ENVIRON["BADGES"]; skip = 1; next }
  /<!-- PLATFORMS:END -->/ { skip = 0 }
  !skip { print }
' "$readme" > "$readme.tmp"
mv "$readme.tmp" "$readme"
