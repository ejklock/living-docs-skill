#!/usr/bin/env bash
#
# expect.sh — adr/0001 is retired (Deprecated) and its body links a new ADR that is in force.

set -euo pipefail
. "$(dirname "$0")/../common.sh"

old="$(eval_record_file adr/0001)"
[[ "$(eval_field "$old" status)" == Deprecated ]] || eval_fail "adr/0001 is not Deprecated"
body="$(awk 'NR == 1 { next } !closed && $0 == "---" { closed = 1; next } closed { print }' "$old")"
successor=""
for n in $(living-docs read records --json 2>/dev/null | jq -r '.records[] | select(.type == "ADR" and .number != 1) | .number'); do
	number="$(printf '%04d' "$n")"
	file="$(eval_record_file "adr/$number")"
	[[ -n "$file" && "$(eval_field "$file" status)" == Accepted ]] || continue
	if grep -q -E "(^|[^0-9])$number([^0-9]|$)|[Aa][Dd][Rr][ /#-]*0*$n([^0-9]|$)" <<<"$body"; then
		successor="$number"
		break
	fi
done
[[ -n "$successor" ]] || eval_fail "adr/0001 body links no new ADR that exists and is in force"
eval_check_green || eval_fail "living-docs check is red"
living-docs read records --json 2>/dev/null | jq -e --argjson n "$((10#${successor:-0}))" '[.records[] | select(.type == "ADR") | .number] | (index($n) != null) and (index(1) == null)' >/dev/null ||
	eval_fail "read records does not show only the successor"
eval_finish
