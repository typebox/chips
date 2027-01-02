printf 'by-hand: 1\nrequirement: RQ-exit-sign\nhow: ' > chips.byhand/RQ-exit-sign.txt
head -c 1048577 /dev/zero | tr '\0' x >> chips.byhand/RQ-exit-sign.txt
echo >> chips.byhand/RQ-exit-sign.txt
