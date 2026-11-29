#!/bin/bash
# Something else takes the database's write lock for 4 seconds (a backup, a migration,
# a person with the sqlite3 shell open), and traffic carries on meanwhile:
# 8 POSTs, then 10 health checks. Each request prints its status and how long it took.
{ echo 'BEGIN EXCLUSIVE;'; sleep 4; echo 'COMMIT;'; } | sqlite3 notes.db &
sleep 0.2
for i in $(seq 8); do
  curl -s -o /dev/null -w 'POST   %{http_code} %{time_total}\n' -X POST localhost:3000/notes \
    -H 'content-type: application/json' -d "{\"text\":\"note $i\"}" &
done
sleep 0.3
for i in $(seq 10); do
  curl -s -o /dev/null -w 'health %{http_code} %{time_total}\n' localhost:3000/health &
done
wait
