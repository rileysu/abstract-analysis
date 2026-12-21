#!/bin/bash
[[ $x =~ ^([a-z]+)-([0-9]+)$ ]] && echo "${BASH_REMATCH[1]}"
[[ -n $x && ( $y == a* || $z != "b" ) ]]
