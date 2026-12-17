#!/bin/bash
# Run the engine for a while and report CPU, GPU and memory use. Usage: measure.sh [engine args]
cd "$(dirname "$0")"; ./target/release/emberwood-engine "$@" --seconds 24 2>/tmp/emberwood.$$ & p=$!
gpu(){ cat /proc/$p/fdinfo/* 2>/dev/null | awk '/^drm-client-id/{id=$2} /^drm-engine-render/{v[id]=$2} END{for(i in v)s+=v[i];printf "%.0f",s}'; }
cpu(){ awk '{print $14+$15}' /proc/$p/stat; }
sleep 6; g=$(gpu); c=$(cpu); t=$(date +%s%N); sleep 15
g2=$(gpu); c2=$(cpu); t2=$(date +%s%N)
awk -v g=$((g2-g)) -v c=$((c2-c)) -v t=$((t2-t)) -v hz=$(getconf CLK_TCK) 'BEGIN{printf "gpu render busy: %.1f%%\ncpu: %.2f%% of one core\n",100*g/t,100*c/hz/(t/1e9)}'
grep -E '^(Rss|Pss|Private_Dirty)' /proc/$p/smaps_rollup
cat /proc/$p/fdinfo/* 2>/dev/null | grep -E '^drm-(driver|resident|total)' | sort -u
[ -n "$INSPECT" ] && { xprop -root _NET_CLIENT_LIST_STACKING; xwininfo -name Emberwood | grep -E "Width|Height|Abs|Map"; xprop -name Emberwood _NET_WM_WINDOW_TYPE _NET_WM_STATE; xwininfo -root -tree | grep -vE "10x10|1x1" | head -30; }
wait $p; echo "exit $?"; cat /tmp/emberwood.$$; rm /tmp/emberwood.$$
