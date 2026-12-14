#!/usr/bin/env bash
# Run in the release package directory. The private key is passed on stdin.
set -euo pipefail
umask 077
version="${1:?release tag required}"
[[ $version =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]
public="$(cd "$(dirname "$0")/.." && pwd)/assets/update-public.der"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat > "$work/key.pem"
{ printf '%s\n' "$version"; cat SHA256SUMS.txt; } > "$work/message"
openssl pkeyutl -sign -rawin -inkey "$work/key.pem" -in "$work/message" -out "$work/update.sig"
openssl pkeyutl -verify -rawin -pubin -keyform DER -inkey "$public" -in "$work/message" -sigfile "$work/update.sig"
cp "$work/update.sig" update.sig
