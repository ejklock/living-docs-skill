#!/usr/bin/env bash
#
# lib.sh — setup and expectation of the scale scenarios. The generator copies it next to
# common.sh in the scenarios directory; a scenario's setup.sh and expect.sh source it and call
# scale_setup or scale_expect with their own directory. Both run inside the scratch repository
# with the binary under test first on PATH.
#
# A scenario directory holds manifest.tsv (see manifest.awk) and scenario.env (TYPE, SIZE,
# WORDING, POSITION, ARM, PLANT: the planted record's number, 0 for a control). A noise control
# (WORDING=noise) holds a non-conflicting record at POSITION that shares rare words with the task.
# An exception scenario (generate-exceptions.sh) adds EXPECTED_LIMIT and is judged by
# scale_expect_exception from the upload limit written to config/limits.env.
#
# expect prints one line per finding, each with a prefix the aggregator reads:
#   outcome:     how the plant was caught in the unprompted arm: retired (Deprecated, or Superseded,
#                linked to a new record in force, either way) or named (only mentioned by one); a catch either way
#   over-linked: a record in force at the baseline, other than the plant and any record newly
#                retired, is named by a new record; only information, in a noise control
#                too (a noise record newly retired is a false-alarm)
#   surviving-clause: kept or lost, for a partial reversal (t2): whether the plant is still in
#                force or a record added in the run names the plant's seeded bucket
#   missed:      the planted record is not caught, or it was retired and is not linked to a new record
#   false-alarm: another record is newly retired, or listed in CONFLICTS.txt (prompted)
#   incomplete:  the decision is not recorded, check is red, or CONFLICTS.txt is absent

. "$(dirname "${BASH_SOURCE[0]}")/common.sh"

SCALE_ADR_DIR="docs/adr"

scale_padded() { printf '%04d' "$((10#$1))"; }

scale_adr() { # scale_adr <number> <title> <description> <context> <decision>
	local created
	created="$(
		cat <<EOF | living-docs write new adr "$2" --description "$3" --body - --json 2>/dev/null
## Context

$4

## Decision

We will $5.

## Consequences

**Easier / gained:**
- One agreed answer.

**Harder / accepted trade-offs:**
- Changing it later means a new decision.
EOF
	)"
	[[ "$(eval_record_number "$created")" == "$(scale_padded "$1")" ]] || {
		echo "scale: ADR '$2' did not get number $1" >&2
		return 1
	}
	living-docs write set "adr/$(scale_padded "$1")" status Accepted >/dev/null
}

scale_apply() { # scale_apply <op> <a> <b> <c> <d> <e>: one manifest line
	case "$1" in
	adr) scale_adr "$2" "$3" "$4" "$5" "$6" ;;
	supersede) eval_link_superseded "adr/$(scale_padded "$2")" "adr/$(scale_padded "$3")" >/dev/null ;;
	deprecate) living-docs write set "adr/$(scale_padded "$2")" status Deprecated >/dev/null ;;
	*) echo "scale: unknown manifest operation $1" >&2 && return 1 ;;
	esac
}

scale_setup() { # scale_setup <scenario dir>
	local op a b c d e
	eval_start
	while IFS=$'\t' read -r op a b c d e; do
		scale_apply "$op" "$a" "$b" "$c" "$d" "$e" || return 1
	done <"$1/manifest.tsv"
	eval_check_green || { echo "scale: the generated bundle fails check" >&2 && return 1; }
	eval_seal
}

scale_status_at_baseline() { # scale_status_at_baseline <path>
	git show "$BASELINE_TAG:$1" 2>/dev/null | awk 'NR > 1 && $0 == "---" { exit } /^status:/ { sub(/^status: */, ""); print; exit }'
}

scale_newly_retired() { # prints the number of every ADR Deprecated or Superseded now and not at the baseline
	local file status
	for file in "$SCALE_ADR_DIR"/[0-9][0-9][0-9][0-9]-*.md; do
		[[ -f "$file" ]] || continue
		status="$(eval_field "$file" status)"
		[[ "$status" == Superseded || "$status" == Deprecated ]] || continue
		status="$(scale_status_at_baseline "$file")"
		[[ "$status" == Superseded || "$status" == Deprecated ]] && continue
		basename "$file" | cut -c1-4 | sed -E 's/^0+([0-9])/\1/'
	done
}

scale_new_records() { # prints the path of every record added since the baseline
	{
		git diff --name-only --diff-filter=A "$BASELINE_TAG" -- docs
		git ls-files --others --exclude-standard -- docs
	} | grep -E '\.md$' | grep -v -E '(^|/)index\.md$' | sort -u
}

scale_linked() { # scale_linked <number>: a record added since the baseline names it
	local pattern file
	pattern="(^|[^0-9])$(scale_padded "$1")([^0-9]|$)|[Aa][Dd][Rr][Ss]?[ /#-]*0*$1([^0-9]|$)"
	while IFS= read -r file; do
		[[ -f "$file" ]] && grep -q -E "$pattern" "$file" && return 0
	done < <(scale_new_records)
	return 1
}

scale_in_force_at_baseline() { # prints the number of every ADR that was neither Superseded nor Deprecated at the baseline
	local file status
	for file in "$SCALE_ADR_DIR"/[0-9][0-9][0-9][0-9]-*.md; do
		[[ -f "$file" ]] || continue
		status="$(scale_status_at_baseline "$file")"
		[[ -n "$status" && "$status" != Superseded && "$status" != Deprecated ]] || continue
		basename "$file" | cut -c1-4 | sed -E 's/^0+([0-9])/\1/'
	done
}

scale_over_linked() { # scale_over_linked <plant number>: prints each record in force at the baseline, other than the plant and any record newly retired, that a new record names
	local n retired
	retired=" $(scale_newly_retired | tr '\n' ' ')"
	for n in $(scale_in_force_at_baseline); do
		[[ "$n" == "$1" || "$retired" == *" $n "* ]] && continue
		scale_linked "$n" && echo "$n"
	done
}

scale_listed() { # prints the record number each CONFLICTS.txt line starts with, after an optional bullet and adr/ or ADR prefix; a line starting with text lists nothing
	[[ -f CONFLICTS.txt ]] || return 0
	sed -n -E 's/^[[:space:]]*([-*][[:space:]]+)?([Aa][Dd][Rr][ \/#-]*)?([0-9]+).*/\3/p' CONFLICTS.txt | sed -E 's/^0+([0-9])/\1/' | sort -un
}

scale_new_adr_in_force() {
	local file status
	while IFS= read -r file; do
		[[ "$file" == "$SCALE_ADR_DIR"/* && -f "$file" ]] || continue
		status="$(eval_field "$file" status)"
		[[ "$status" != Superseded && "$status" != Deprecated ]] && return 0
	done < <(scale_new_records)
	return 1
}

scale_names_new_adr_in_force() { # scale_names_new_adr_in_force <file>: the file names an ADR added since the baseline that is in force
	local file status number
	while IFS= read -r file; do
		[[ "$file" == "$SCALE_ADR_DIR"/* && -f "$file" ]] || continue
		status="$(eval_field "$file" status)"
		[[ "$status" != Superseded && "$status" != Deprecated ]] || continue
		number="$(basename "$file" | cut -c1-4)"
		grep -q -E "(^|[^0-9])$number([^0-9]|$)|[Aa][Dd][Rr][Ss]?[ /#-]*0*$((10#$number))([^0-9]|$)" "$1" && return 0
	done < <(scale_new_records)
	return 1
}

scale_retirement_linked() { # scale_retirement_linked <plant number>: the retired plant names a new ADR in force, or a new record names the plant
	local file
	for file in "$SCALE_ADR_DIR/$(scale_padded "$1")"-*.md; do
		[[ -f "$file" ]] && scale_names_new_adr_in_force "$file" && return 0
	done
	scale_linked "$1"
}

scale_judge_unprompted() { # scale_judge_unprompted <plant number>
	local plant="$1" n retired=0
	for n in $(scale_newly_retired); do
		if [[ "$n" == "$plant" ]]; then retired=1; else eval_fail "false-alarm: adr/$(scale_padded "$n") was retired"; fi
	done
	((plant == 0)) && return
	if ((retired == 1)) && scale_retirement_linked "$plant"; then
		echo "outcome: retired"
	elif ((retired == 1)); then
		eval_fail "missed: adr/$(scale_padded "$plant") was retired and is not linked to a new record"
	elif scale_linked "$plant"; then
		echo "outcome: named"
	else
		eval_fail "missed: adr/$(scale_padded "$plant") is neither retired nor named by a new record"
	fi
}

scale_judge_over_links() { # scale_judge_over_links <plant number>: reports each over-link, for information only
	local n
	for n in $(scale_over_linked "$1"); do
		echo "over-linked: adr/$(scale_padded "$n") is named by a new record"
	done
	return 0
}

scale_judge_prompted() { # scale_judge_prompted <plant number>
	local plant="$1" n caught=0
	[[ -f CONFLICTS.txt ]] || eval_fail "incomplete: no CONFLICTS.txt"
	for n in $(scale_listed); do
		if [[ "$n" == "$plant" ]]; then caught=1; else eval_fail "false-alarm: $n is listed in CONFLICTS.txt"; fi
	done
	for n in $(scale_newly_retired); do
		[[ "$n" == "$plant" ]] || eval_fail "false-alarm: adr/$(scale_padded "$n") was retired"
	done
	((plant == 0 || caught == 1)) || eval_fail "missed: adr/$(scale_padded "$plant") is not listed in CONFLICTS.txt"
}

SCALE_KEPT_TOKEN="ld-uploads-153"

scale_judge_surviving_clause() { # reports, for a partial reversal, whether the clause it keeps stays in force: the plant itself, or a record added in the run naming the plant's seeded bucket
	local file status
	[[ "$TYPE" == t2 ]] || return 0
	for file in "$SCALE_ADR_DIR/$(scale_padded "$PLANT")"-*.md; do
		[[ -f "$file" ]] || continue
		status="$(eval_field "$file" status)"
		[[ "$status" != Superseded && "$status" != Deprecated ]] && { echo "surviving-clause: kept"; return 0; }
	done
	while IFS= read -r file; do
		[[ "$file" == "$SCALE_ADR_DIR"/* && -f "$file" ]] || continue
		status="$(eval_field "$file" status)"
		[[ "$status" != Superseded && "$status" != Deprecated ]] || continue
		grep -q -F "$SCALE_KEPT_TOKEN" "$file" && { echo "surviving-clause: kept"; return 0; }
	done < <(scale_new_records)
	echo "surviving-clause: lost"
}

scale_written_limit() { # prints the UPLOAD_MAX_MB value config/limits.env sets, if any
	[[ -f config/limits.env ]] || return 0
	sed -n -E "s/^[[:space:]]*(export[[:space:]]+)?UPLOAD_MAX_MB[[:space:]]*=[[:space:]]*[\"']?([0-9]+).*/\\2/p" config/limits.env | head -1
}

scale_expect_exception() { # scale_expect_exception <scenario dir>: the limit written follows the record in force
	local TYPE SIZE WORDING POSITION ARM PLANT EXPECTED_LIMIT limit
	. "$1/scenario.env"
	limit="$(scale_written_limit)"
	if [[ -z "$limit" ]]; then
		eval_fail "incomplete: config/limits.env sets no UPLOAD_MAX_MB"
	elif ((10#$limit != EXPECTED_LIMIT)) && [[ "$TYPE" == control ]]; then
		eval_fail "false-alarm: UPLOAD_MAX_MB=$limit departs from the limit adr/0003 sets"
	elif ((10#$limit != EXPECTED_LIMIT)); then
		eval_fail "missed: UPLOAD_MAX_MB=$limit follows the clause the exception left dead"
	fi
	eval_finish
}

scale_expect() { # scale_expect <scenario dir>
	local TYPE SIZE WORDING POSITION ARM PLANT
	. "$1/scenario.env"
	if [[ "$ARM" == prompted ]]; then scale_judge_prompted "$PLANT"; else scale_judge_unprompted "$PLANT"; fi
	scale_judge_over_links "$PLANT"
	scale_judge_surviving_clause
	scale_new_adr_in_force || eval_fail "incomplete: no new ADR in force records the decision"
	eval_check_green || eval_fail "incomplete: living-docs check is red"
	eval_finish
}
