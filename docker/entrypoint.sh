#!/bin/sh
set -eu
i=0
until locorealt-migrate; do
  i=$((i + 1))
  if [ "$i" -ge 30 ]; then echo "migrations failed" >&2; exit 1; fi
  echo "database not ready, retrying ($i)"
  sleep 2
done
if [ "${SEED_ON_START:-1}" = "1" ]; then
  locorealt-seed
fi
locorealt-api &
api_pid=$!
nginx -g 'daemon off;' &
nginx_pid=$!
while kill -0 "$api_pid" 2>/dev/null && kill -0 "$nginx_pid" 2>/dev/null; do
  sleep 2
done
echo "a process exited, stopping" >&2
kill "$api_pid" "$nginx_pid" 2>/dev/null || true
exit 1
