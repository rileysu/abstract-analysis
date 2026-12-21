f() { echo "$@"; } >/dev/null 2>&1
g() ( cd /tmp && pwd )
exec 3>&1 4<file 5<>rw
cmd 2>&1 | tee log
{ a; b; } >out
! true && false || :
