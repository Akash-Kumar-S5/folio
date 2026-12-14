#!/bin/zsh
# usage: shot.sh <binary> <out.png> [secs] [args...]
S=$(cd "$(dirname "$0")" && pwd)
bin=$1; out=$2; secs=${3:-4}; shift 3 2>/dev/null
$bin "$@" > /tmp/folio-shot.log 2>&1 & P=$!
sleep $secs
W=$(swift $S/mainwin.swift $P 2>/dev/null | awk '!($2==500 && $3==500){print $1; exit}')
screencapture -x -o -l $W $out
kill $P 2>/dev/null
sips -Z 1400 $out >/dev/null 2>&1; echo "win=$W"
