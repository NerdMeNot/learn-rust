#!/usr/bin/env bash
# Start `todo add` on a big list and kill -9 it in the middle of its save.
# Usage: bash kill-mid-save.sh FILE, where FILE is the file the save writes.
todo=target/debug/todo
watch=$1
size() { stat -c %s "$1" 2>/dev/null || echo 0; }
before=$(size todo.json)
$todo add "one more thing" > /dev/null &
pid=$!
# The save has begun once FILE holds part of a list: more than nothing, less than the old file.
until s=$(size "$watch"); [ "$s" -gt 0 ] && [ "$s" -lt "$before" ]; do
    if ! kill -0 $pid 2>/dev/null; then
        echo "too late: the save finished first"
        exit 1
    fi
done
kill -9 $pid
wait $pid 2>/dev/null
echo "todo: exit status $? (killed with kill -9 while writing $watch)"
