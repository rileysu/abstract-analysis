cat <<EOF
value: $x $(date) `id`
EOF
cat <<'EOF'
literal $x
EOF
cat <<-EOF
	tab stripped
	EOF
cat <<EOF1; cat <<EOF2
one
EOF1
two
EOF2
