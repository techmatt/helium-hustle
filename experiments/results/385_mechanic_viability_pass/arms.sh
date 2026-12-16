#!/bin/sh
# 385: farm arms one at a time. Each line of ARMS_FILE: NAME|AT|FIRST|COUNT|EXTRA
# (AT a commit or HEAD; EXTRA the read's options after the shared ones). Skips an arm whose
# output exists. Usage: sh arms.sh ARMS_FILE
O=out/385_mechanic_viability_pass
while IFS='|' read -r name at first count extra; do
  case "$name" in ''|'#'*) continue ;; esac
  if [ -s "$O/$name.jsonl" ]; then echo "skip $name"; continue; fi
  echo "start $name $(date +%H:%M)"
  farm-seeds --at "$at" "$first" "$count" "$O/$name.jsonl" timelines --timelines 8 --json --player strong $extra 2>> "$O/$name.err" < /dev/null
  rc=$?
  echo "end $name $(date +%H:%M) rc $rc"
done < "$1"
echo ALLDONE
