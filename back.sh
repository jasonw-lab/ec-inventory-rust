#!/bin/bash

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DOCKER_DIR="$SCRIPT_DIR/docker"

normalize_basepath() {
    local value="$1"

    value="$(printf '%s' "$value" | tr -d '\r')"
    value="$(printf '%s' "$value" | sed -E "s/[[:space:]]+$//; s/^['\"]//; s/['\"]$//; s/[[:space:]]+#.*$//")"

    if [ -n "$value" ]; then
        value="$(eval "printf '%s' \"$value\"")"
    fi

    printf '%s\n' "$value"
}

extract_basepath_from_file() {
    local file="$1"
    local line=""

    [ -f "$file" ] || return 1

    line="$(grep -E '^[[:space:]]*(export[[:space:]]+)?BASEPATH[[:space:]]*=' "$file" | tail -n 1 || true)"
    [ -n "$line" ] || return 1

    line="$(printf '%s\n' "$line" | sed -E "s/^[[:space:]]*(export[[:space:]]+)?BASEPATH[[:space:]]*=[[:space:]]*//")"
    normalize_basepath "$line"
}

resolve_basepath() {
    local candidate=""
    local source_file=""

    candidate="$(normalize_basepath "${BASEPATH:-}")"
    if [ -n "$candidate" ]; then
        BASEPATH="$candidate"
        BASEPATH_SOURCE="environment"
        export BASEPATH
        return 0
    fi

    for source_file in \
        "$HOME/.bashrc" \
        "$HOME/.bash_profile" \
        "$HOME/.profile" \
        "$HOME/.zshrc" \
        "$HOME/.zprofile" \
        "$DOCKER_DIR/.env"
    do
        candidate="$(extract_basepath_from_file "$source_file" || true)"
        if [ -n "$candidate" ]; then
            BASEPATH="$candidate"
            BASEPATH_SOURCE="$source_file"
            export BASEPATH
            return 0
        fi
    done

    return 1
}

resolve_basepath || true

ENV_FILE=""
if [ -n "${BASEPATH:-}" ] && [ -f "$BASEPATH/nginx/apps-env/ec-inventory-rust/docker/.env" ]; then
    ENV_FILE="$BASEPATH/nginx/apps-env/ec-inventory-rust/docker/.env"
elif [ -f "$DOCKER_DIR/.env" ]; then
    ENV_FILE="$DOCKER_DIR/.env"
else
    echo "Error: docker env file not found"
    echo "Checked:"
    echo "  - $BASEPATH/nginx/apps-env/ec-inventory-rust/docker/.env"
    echo "  - $DOCKER_DIR/.env"
    exit 1
fi

echo "Starting backend deployment..."
echo "Using env file: $ENV_FILE"
if [ -n "${BASEPATH:-}" ]; then
    echo "BASEPATH: $BASEPATH"
    echo "BASEPATH source: ${BASEPATH_SOURCE:-unknown}"
fi

cd "$DOCKER_DIR"

docker compose --env-file "$ENV_FILE" -f docker-compose.yml up -d --build inventory-service
docker compose -f docker-compose.yml ps inventory-service

echo ""
echo "=== Backend deployment completed! ==="
echo "  Service: inventory-service"
