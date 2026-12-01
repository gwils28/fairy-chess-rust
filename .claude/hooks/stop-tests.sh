#!/usr/bin/env bash
# Stop hook: "nothing is done without proof". If Rust or front-end sources
# changed since the last commit, run the matching test suite; while a test
# fails, Claude cannot stop.
input=$(cat)
[[ $(jq -r '.stop_hook_active // false' <<<"$input") == "true" ]] && exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
changed=$(git status --porcelain 2>/dev/null | awk '{print $NF}')
failures=""
if grep -qE '^(crates/|Cargo\.)' <<<"$changed"; then
  out=$(cargo test --workspace --quiet 2>&1) || failures+=$'\n### cargo test\n'"$(tail -n 30 <<<"$out")"
fi
if grep -qE '^web/(src|tests)/' <<<"$changed" && [[ -d web/node_modules ]]; then
  out=$(cd web && npx vitest run 2>&1) || failures+=$'\n### vitest\n'"$(tail -n 30 <<<"$out")"
fi
[[ -n "$failures" ]] && jq -n --arg r "Tests are failing: fix them before finishing.$failures" '{decision: "block", reason: $r}'
exit 0
