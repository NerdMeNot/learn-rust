#!/bin/bash
# A client that stops halfway: it promises a 30-byte body, sends 8 bytes of it,
# then waits up to 10 seconds for the server to answer.
exec 3<>/dev/tcp/127.0.0.1/3000
printf 'POST /notes HTTP/1.1\r\nhost: localhost\r\ncontent-type: application/json\r\ncontent-length: 30\r\n\r\n{"text":' >&3
answer=$(timeout 10 head -1 <&3)
status=$?
answer=${answer%$'\r'}
echo "answer: ${answer:-none}"
echo "exit status: $status"
