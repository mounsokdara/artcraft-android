#!/usr/bin/env bash
# Sign and verify an APK with Google's apksigner (v2 + v3 schemes).
# Usage: ks_file=key.jks ks_pass=... key_alias=... key_pass=... tool/sign-apk.sh <in.apk> <out.apk>
# Fails if a scheme is missing or the certificate does not match the keystore.
set -euo pipefail
in_apk="${1:?input apk}"; out_apk="${2:?output apk}"
: "${ks_file:?}" "${ks_pass:?}" "${key_alias:?}" "${key_pass:?}"

sdk_root="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
apksigner_bin="$(ls "$sdk_root"/build-tools/*/apksigner | sort -V | tail -1)"
echo "Using $apksigner_bin"

"$apksigner_bin" sign \
  --ks "$ks_file" --ks-key-alias "$key_alias" \
  --ks-pass env:ks_pass --key-pass env:key_pass \
  --v1-signing-enabled true --v2-signing-enabled true --v3-signing-enabled true \
  --out "$out_apk" "$in_apk"

report="$("$apksigner_bin" verify --verbose --print-certs "$out_apk")"
echo "$report" | grep -E "^Verifies|Verified using|Number of signers|certificate SHA-256"
for scheme in "v2 scheme (APK Signature Scheme v2)" "v3 scheme (APK Signature Scheme v3)"; do
  echo "$report" | grep -qF "Verified using $scheme: true" || { echo "::error::missing signature: $scheme%0A${report//$'\n'/%0A}"; exit 1; }
done

got_digest="$(echo "$report" | grep -m1 'certificate SHA-256 digest' | awk '{print $NF}')"
want_digest="$(keytool -list -v -keystore "$ks_file" -storepass "$ks_pass" | grep -m1 'SHA256:' | awk '{print $NF}' | tr -d ':' | tr 'A-F' 'a-f')"
[ -n "$got_digest" ] && [ "$got_digest" = "$want_digest" ] || { echo "::error::certificate mismatch ($got_digest != $want_digest)"; exit 1; }
echo "OK: signed with the expected key ($got_digest)"
