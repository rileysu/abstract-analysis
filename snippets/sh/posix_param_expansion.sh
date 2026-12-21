a=${x#*/} b=${x##*/} c=${x%.*} d=${x%%.*}
e=${x:-default} f=${x:=assign} g=${x:+alt} h=${x:?err}
i=${#x} j="${x:-$(cmd "$y")}"
