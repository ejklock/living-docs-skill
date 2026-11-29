#!/usr/bin/env bash
#
# link-superseded.sh — the end state of retiring a decision for the scripted stand-ins: the old
# record Superseded by the new one, written by hand, since no CLI verb sets Superseded any more.
# Usage: link-superseded.sh <TYPE/NNNN old> <TYPE/NNNN new>, run inside the scenario's repository.

set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../scenarios/common.sh"
eval_link_superseded "$@"
