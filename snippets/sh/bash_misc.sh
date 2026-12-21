#!/bin/bash
cmd |& tee log; cmd &>> log
printf '%s\n' $'tab\there'
coproc worker { cat; }
case $x in a) echo ;;& b) echo ;& c) ;; esac
select o in a b; do break; done
for ((i = 0; i < 3; i++)); do :; done
time { sleep 0; }
read -r <<< "here string"
function f { local -n ref=$1; }
