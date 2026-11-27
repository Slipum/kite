#!/usr/bin/env bash
# Fails if any Rust file has more than MAX_LINES lines (limit from docs/SPEC.md).
set -euo pipefail

MAX_LINES=200
status=0

while IFS= read -r file; do
    lines=$(wc -l < "$file")
    if [ "$lines" -gt "$MAX_LINES" ]; then
        echo "ERROR: $file has $lines lines (max $MAX_LINES)"
        status=1
    fi
done < <(find crates -name '*.rs' -not -path '*/target/*')

exit $status
