#!/usr/bin/env bash
# Fifty `todo add` at the same moment, as fifty terminals (or cron jobs, or scripts) would.
mkdir -p errors
for i in $(seq 1 50); do
    target/debug/todo add "task $i" > /dev/null 2> errors/$i.txt &
done
wait
failed=$(find errors -type f -size +0 | wc -l)
echo "adds that said they worked: $((50 - failed))"
echo "adds that failed:           $failed"
echo "tasks in the list:          $(target/debug/todo list | grep -c '^\[')"
# The first line of each failure, counted.
head -q -n 1 errors/*.txt | sort | uniq -c
