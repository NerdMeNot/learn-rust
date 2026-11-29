#!/bin/bash
# A note sent over a slow connection: the first 10 bytes of the body now, the rest
# half a second later. Prints the status line the server answers with.
body='{"text":"sent from a slow train"}'
exec 3<>/dev/tcp/127.0.0.1/3000
printf 'POST /notes HTTP/1.1\r\nhost: localhost\r\ncontent-type: application/json\r\ncontent-length: %d\r\n\r\n%s' "${#body}" "${body:0:10}" >&3
sleep 0.5
printf '%s' "${body:10}" >&3
answer=$(timeout 5 head -1 <&3)
answer=${answer%$'\r'}
echo "answer: ${answer:-none, the connection was closed}"
