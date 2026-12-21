case $1 in
  (a|b) echo ab ;;
  c*) echo c ;;
  *) ;;
esac
x=$(case $y in (1) echo one;; esac)
