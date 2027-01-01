{ printf '{"a":"'; head -c 16777216 /dev/zero | tr '\0' a; printf '"}'; } > large
