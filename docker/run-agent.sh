#!/bin/sh

# Start script for an agent inside a linux docker container.
#
# The script expects the environment variables `AGENT_SECRET_KEY` and
# `LOCATION` (or `AGENT_GATEWAY_HOST`) to be set, optionally
# `AGENT_ALLOWED_ADDRESSES`, and renders a proper TOML configuration file
# inside the container before starting the agent.

set -e

if [ -z "$AGENT_SECRET_KEY" ]; then
  echo "AGENT_SECRET_KEY must be set"
  exit 1
fi

if [ -n "$LOCATION" ]; then
  if [ "$LOCATION" = "eu" ]; then
    AGENT_GATEWAY_HOST="gateway.eu.cluvio.com"
  elif [ "$LOCATION" = "us" ]; then
    AGENT_GATEWAY_HOST="gateway.us.cluvio.com"
  else
    echo "Invalid location: $LOCATION"
    exit 1
  fi
fi

if [ -z "$AGENT_GATEWAY_HOST" ]; then
  echo "LOCATION or AGENT_GATEWAY_HOST must be set"
  exit 1
fi

# Optional: comma-separated IP networks (CIDR), DNS names or DNS patterns. Each entry is
# written into the TOML file between double quotes, so it is limited to the characters
# those can contain.
ALLOWED_LINE=""
if [ -n "$AGENT_ALLOWED_ADDRESSES" ]; then
  LIST=""
  OLD_IFS="$IFS"
  IFS=','
  # Split on commas without expanding wildcards, which would turn `*` into the file names here.
  set -f
  for entry in $AGENT_ALLOWED_ADDRESSES; do
    entry=$(printf '%s' "$entry" | tr -d ' \t')
    if [ -z "$entry" ]; then
      continue
    fi
    case "$entry" in
      *[!A-Za-z0-9.:/*_-]*)
        echo "Invalid entry in AGENT_ALLOWED_ADDRESSES: $entry"
        exit 1
        ;;
    esac
    LIST="${LIST:+$LIST, }\"$entry\""
  done
  set +f
  IFS="$OLD_IFS"
  if [ -z "$LIST" ]; then
    echo "AGENT_ALLOWED_ADDRESSES is set but lists no address"
    exit 1
  fi
  ALLOWED_LINE="allowed-addresses = [$LIST]"
fi

# allowed-addresses must precede [server], or TOML places it inside that table.
cat << EOF > /opt/cluvio/cluvio-agent.toml
secret-key = "$AGENT_SECRET_KEY"
$ALLOWED_LINE

[server]
host = "$AGENT_GATEWAY_HOST"
EOF

# To ensure process signals (e.g. as sent by ctrl+c) are forwarded to the agent,
# we spawn a background process that we explicitly wait on.
/opt/cluvio/cluvio-agent --config /opt/cluvio/cluvio-agent.toml &
wait
