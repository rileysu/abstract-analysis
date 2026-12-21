#!/bin/bash
a=(1 2 "three four"); a+=(5)
declare -A m=([k]=v [k2]="v 2")
echo "${a[@]}" "${#a[@]}" "${!m[@]}" "${a[@]:1:2}"
mapfile -t lines < <(ls)
