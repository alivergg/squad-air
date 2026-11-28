#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KEYSTORE_DIR="$ROOT_DIR/android/keystore"
KEYSTORE_PATH="${ANDROID_KEYSTORE_PATH:-$KEYSTORE_DIR/release.keystore}"
ALIAS="${ANDROID_KEY_ALIAS:-squadair}"

mkdir -p "$(dirname "$KEYSTORE_PATH")"

if [[ -f "$KEYSTORE_PATH" ]]; then
    echo "Keystore already exists at: $KEYSTORE_PATH"
else
    read -r -s -p "Enter new keystore password (min 6 chars): " STORE_PASS
    echo
    read -r -s -p "Confirm keystore password: " STORE_PASS_CONFIRM
    echo
    if [[ -z "$STORE_PASS" || "$STORE_PASS" != "$STORE_PASS_CONFIRM" ]]; then
        echo "Error: passwords do not match or are empty." >&2
        exit 1
    fi
    if [[ ${#STORE_PASS} -lt 6 ]]; then
        echo "Error: password must be at least 6 characters." >&2
        exit 1
    fi

    keytool -genkeypair -v \
        -keystore "$KEYSTORE_PATH" \
        -storetype PKCS12 \
        -alias "$ALIAS" \
        -keyalg RSA \
        -keysize 2048 \
        -validity 10000 \
        -storepass "$STORE_PASS" \
        -keypass "$STORE_PASS" \
        -dname "CN=SquadAir, OU=Mobile, O=SquadAir, L=Internet, S=Net, C=US"

    echo
    echo "Generated release keystore at: $KEYSTORE_PATH"
    echo "Set the following GitHub Actions secrets (e.g. via gh secret set):"
    echo "  ANDROID_KEYSTORE_BASE64   = $(base64 < "$KEYSTORE_PATH" | tr -d '\n')"
    echo "  ANDROID_KEYSTORE_PASSWORD = <your password>"
    echo "  ANDROID_KEY_ALIAS         = $ALIAS"
    echo "  ANDROID_KEY_PASSWORD      = <your password>"
fi

echo
echo "Certificate fingerprints (use SHA256 for site/.well-known/assetlinks.json):"
keytool -list -v -keystore "$KEYSTORE_PATH" -alias "$ALIAS" | grep -E "SHA256:|SHA1:" || true
