#!/bin/bash

set -euo pipefail

# Setup Node.js (Volta)
export VOLTA_HOME="$HOME/.volta"
export PATH="$VOLTA_HOME/bin:$PATH"
echo "node version: $(node -v)"
echo "npm version: $(npm -v)"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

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

infer_basepath_from_path() {
    local path="$1"

    case "$path" in
        */nginx/*)
            printf '%s\n' "${path%%/nginx/*}"
            return 0
            ;;
    esac

    return 1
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
        "$SCRIPT_DIR/docker/.env"
    do
        candidate="$(extract_basepath_from_file "$source_file" || true)"
        if [ -n "$candidate" ]; then
            BASEPATH="$candidate"
            BASEPATH_SOURCE="$source_file"
            export BASEPATH
            return 0
        fi
    done

    for source_file in "$SCRIPT_DIR" "$(pwd)"; do
        candidate="$(infer_basepath_from_path "$source_file" || true)"
        if [ -n "$candidate" ]; then
            BASEPATH="$candidate"
            BASEPATH_SOURCE="inferred from $source_file"
            export BASEPATH
            return 0
        fi
    done

    return 1
}

resolve_basepath || true

if [ -z "${BASEPATH:-}" ]; then
    echo "Error: BASEPATH is not set"
    echo "Checked environment, shell profile files, and $SCRIPT_DIR/docker/.env"
    exit 1
fi

if [ ! -d "$BASEPATH" ]; then
    echo "Error: BASEPATH does not exist: $BASEPATH"
    exit 1
fi

DEPLOY_DIR="$BASEPATH/nginx/html/ec-inventory"

echo "Starting build process for inventory-admin frontend..."
echo "BASEPATH: $BASEPATH"
echo "BASEPATH source: ${BASEPATH_SOURCE:-unknown}"
echo "Deploy dir: $DEPLOY_DIR"

cd "$SCRIPT_DIR/apps/inventory-admin"

echo "Installing dependencies..."
if [ -f package-lock.json ]; then
    HUSKY=0 npm ci --no-audit --no-fund
else
    echo "No package-lock.json found; removing existing node_modules for a clean npm install..."
    rm -rf node_modules
    HUSKY=0 npm install --no-audit --no-fund
fi

echo "Building the project..."
PUBLIC_PATH=/ec-inventory/ npm run build

if [ ! -d "dist" ]; then
    echo "Error: Build output directory 'dist' not found"
    exit 1
fi

echo "Creating target directory..."
rm -rf "${DEPLOY_DIR:?}"
mkdir -p "$DEPLOY_DIR"

echo "Copying built assets to $DEPLOY_DIR..."
cp -r dist/* "$DEPLOY_DIR/"

echo ""
echo "=== Frontend deployment completed! ==="
echo "  BASEPATH: $BASEPATH"
echo "  Dist:     $DEPLOY_DIR"
