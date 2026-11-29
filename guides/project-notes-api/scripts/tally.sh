#!/bin/bash
# Reads lock.sh's lines and counts them: how many of each status, and how many
# were answered within 2 seconds.
awk '{ n[$1 " " $2]++; if ($3 < 2) fast[$1 " " $2]++ }
     END { for (k in n) printf "%-10s answered: %2d   within 2 s: %2d\n", k, n[k], fast[k] + 0 }' | sort
