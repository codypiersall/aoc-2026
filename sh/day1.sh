#!/usr/bin/env bash

cat ../day1/input.txt | sort | uniq -c | sort | tail -3 | awk 'BEGIN {x=1} {x *= $2} END {print x}'
