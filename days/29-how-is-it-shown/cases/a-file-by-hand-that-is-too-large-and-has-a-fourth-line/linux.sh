{ printf 'by-hand: 1\nrequirement: RQ-one-door\nhow: '; head -c 1048534 /dev/zero | tr '\0' x; printf '\nx'; } > chips.byhand/RQ-one-door.txt
