#!/usr/bin/env bash
# Measures Dropify's memory (P4) as PSS, summed over the main process and all its descendants.
# Usage: scripts/measure-memory.sh <label>
# Appends "<ISO date> <label> <total MB> (<n> processes)" to docs/memory-log.md.
# Exit codes: 0 ok, 1 Dropify is not running, 2 a smaps_rollup could not be read, 64 usage.
set -u
export LC_ALL=C

readonly LOG_FILE="$(dirname "$0")/../docs/memory-log.md"
readonly LOG_HEADER=$'# Memory log\n\nPSS of Dropify and its child processes (P4). One line per measurement.\n'

# Prints the pid of the Dropify process whose parent is not Dropify.
find_main_pid() {
  local pid parent_comm
  for pid in $(pgrep -o -x dropify; pgrep -x dropify); do
    parent_comm=$(ps -o comm= -p "$(ps -o ppid= -p "$pid" | tr -d ' ')" 2>/dev/null)
    if [ "$parent_comm" != "dropify" ]; then
      echo "$pid"
      return 0
    fi
  done
  return 1
}

# Prints the pid and all its descendants, one per line.
process_tree() {
  local pid=$1 child
  echo "$pid"
  for child in $(pgrep -P "$pid"); do
    process_tree "$child"
  done
}

# Prints the PSS of a pid in kB; returns 2 when unreadable.
pss_kb() {
  local value
  value=$(awk '/^Pss:/ {print $2; found=1} END {exit !found}' "/proc/$1/smaps_rollup" 2>/dev/null) || return 2
  echo "$value"
}

append_log() {
  [ -f "$LOG_FILE" ] || printf '%s\n' "$LOG_HEADER" >"$LOG_FILE"
  echo "$1" >>"$LOG_FILE"
}

main() {
  local label=${1:-}
  if [ -z "$label" ]; then
    echo "Usage: $0 <label>" >&2
    return 64
  fi

  local main_pid
  if ! main_pid=$(find_main_pid); then
    echo "Dropify is not running" >&2
    return 1
  fi

  local total_kb=0 count=0 pid kb name
  for pid in $(process_tree "$main_pid"); do
    if ! kb=$(pss_kb "$pid"); then
      # A child may exit between listing and reading: skip it, fail only if it still exists.
      [ -d "/proc/$pid" ] || continue
      echo "Cannot read /proc/$pid/smaps_rollup" >&2
      return 2
    fi
    name=$(ps -o comm= -p "$pid" || echo "?")
    printf '%8s  %-24s %8.1f MB\n' "$pid" "$name" "$(awk -v k="$kb" 'BEGIN {print k/1024}')"
    total_kb=$((total_kb + kb))
    count=$((count + 1))
  done

  local total_mb
  total_mb=$(awk -v k="$total_kb" 'BEGIN {printf "%.1f", k/1024}')
  echo "Total: $total_mb MB PSS ($count processes)"
  append_log "$(date -I) $label $total_mb MB ($count processes)"
}

main "$@"
