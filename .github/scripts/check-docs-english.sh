#!/usr/bin/env bash
set -euo pipefail

matches="$(git grep -nIP "[éèêàçùûôîïÉÈ]|\b(le|la|les|des|pour|avec|sur|une|dans|est)\b" -- '*.md' '*.MD' ':!**/third_party/**' || true)"
if [ -n "$matches" ]; then
    printf '%s\n' "$matches"
    echo "French text found in documentation; docs must be in English." >&2
    exit 1
fi
