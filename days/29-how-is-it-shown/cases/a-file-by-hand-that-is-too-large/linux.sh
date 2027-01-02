{ printf 'by-hand: 1\nrequirement: RQ-one-door\nhow: '; head -c 1048535 /dev/zero | tr '\0' x; printf '\n'; } > chips.byhand/RQ-one-door.txt
