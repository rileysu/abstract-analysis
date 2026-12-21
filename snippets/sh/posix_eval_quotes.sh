eval "x=\${$name}"
set -- "$@" 'it'"'"'s' "a\"b"
IFS=: read -r a b <<EOF
1:2
EOF
