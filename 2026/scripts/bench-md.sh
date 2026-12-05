#!/bin/bash
#
# Run the divan benchmarks and print the results as a Markdown table.
# divan has no export format, so this parses its tree output.
#
# Usage: scripts/bench-md.sh [cargo bench args...]   e.g. --bench p03

cargo bench "${@:---benches}" -- --color never 2>/dev/null | awk -F '│' '
    function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }

    BEGIN {
        print "| Day | Bench | Fastest | Slowest | Median | Mean |"
        print "|:---|:---|---:|---:|---:|---:|"
    }

    # Group header, e.g. "p03       fastest       │ slowest ..."
    /fastest/ { split($1, h, " "); day = h[1]; next }

    # Bench row, e.g. "├─ part1  890.7 µs      │ 972.6 µs ..."
    /^[├╰]─/ {
        first = $1
        sub(/^[├╰]─ */, "", first)
        n = split(first, f, " ")
        name = f[1]
        fastest = f[n - 1] " " f[n]
        printf "| %s | %s | %s | %s | %s | %s |\n", day, name, fastest, trim($2), trim($3), trim($4)
    }
'
