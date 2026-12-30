#!/usr/bin/env bash
# 576's farms, one file an arm: bash arms.sh SHA FIRST COUNT OUTDIR "OPTION..." "TIER..." "ARM..." [timelines options]
#   OPTION  today | g=SHARE,m=LEVEL,c=CAP,k=CREDITS,e=ENERGY,s=SCIENCE (those left out stay as shipped)
#   ARM     never (trade=0) | always (trade=2) | own (promote_costs=1) | energy (own, command_energy=1) | ship (the shipped player) | any knobs
# e.g. all three together: g=0.02,m=1.25,c=1.25,k=2,e=1
set -u
sha=$1 first=$2 count=$3 dir=$4 options=$5 tiers=$6 arms=$7
shift 7
mkdir -p "$dir"
for o in $options; do
  set_args=()
  native=()
  if [ "$o" != today ]; then
    for kv in ${o//,/ }; do
      v=${kv#*=}
      case ${kv%%=*} in
        g) set_args+=(--set "demand.promote_gap_share=$v") ;;
        m) set_args+=(--set "demand.promote_level_max=$v") ;;
        c) set_args+=(--set "demand.max_demand=$v") ;;
        k) for x in he3 titanium circuits propellant; do set_args+=(--content-set "commands.promote_$x.costs.credits=$v"); done; native=(--native-only) ;;
        e) for x in he3 titanium circuits propellant; do set_args+=(--content-set "commands.promote_$x.costs.energy=$v"); done; native=(--native-only) ;;
        s) set_args+=(--content-set "research.trade_promotion.cost=$v"); native=(--native-only) ;;
      esac
    done
  fi
  for t in $tiers; do
    for a in $arms; do
      case $a in
        never) knobs=(--knobs trade=0) ;;
        always) knobs=(--knobs trade=2) ;;
        own) knobs=(--knobs promote_costs=1) ;;
        energy) knobs=(--knobs promote_costs=1,command_energy=1) ;;
        ship) knobs=() ;;
        *) knobs=(--knobs "$a") ;;
      esac
      f="$dir/$t.$o.$a.jsonl"
      [ -s "$f" ] && continue
      echo "$(date +%H:%M:%S) $f"
      farm-seeds "${native[@]}" --at "$sha" "$first" "$count" "$f" timelines --timelines "${T:-3}" --player "$t" \
        --ideology nationalist --json "${knobs[@]}" "${set_args[@]}" "$@" 2>&1 | tail -1
    done
  done
done
echo "$(date +%H:%M:%S) all done"
