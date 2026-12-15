#!/usr/bin/env bash
set -euo pipefail
umask 077
sdk=${1:?usage: test-raw-signer.sh SDK_BUILD_ROOT NEW_TEST_OUTPUT}
output=${2:?usage: test-raw-signer.sh SDK_BUILD_ROOT NEW_TEST_OUTPUT}
recipe=$(cd -- "$(dirname -- "$0")" && pwd)
: "${IPI_NXP_CC:?compiler required}"
: "${IPI_NXP_OPENSSL_INCLUDE:?OpenSSL headers required}"
: "${IPI_NXP_OPENSSL_CRYPTO:?OpenSSL crypto library required}"
: "${IPI_NXP_OPENSSL_SSL:?OpenSSL ssl library required}"
[[ ! -e "$output" && ! -L "$output" ]]
mkdir -- "$output"
includes=(-I"$sdk/build" -I"$IPI_NXP_OPENSSL_INCLUDE" -I"$recipe")
for directory in lib/hostlib/nx_apdu/inc lib/hostlib/inc lib/sss/inc \
  lib/sss/ex/inc lib/sss/port/default lib/hostlib/smCom \
  lib/hostlib/nx_utils lib/hostlib/nx_log; do
    includes+=(-I"$sdk/source/$directory")
done
"$IPI_NXP_CC" -std=c11 -D_DEFAULT_SOURCE -DSSS_USE_FTR_FILE -DFLOW_SILENT \
  -Wall -Wextra -Werror -g -fsanitize=address,undefined \
  "${includes[@]}" "$recipe/raw-signer.c" "$recipe/raw-signer-test.c" \
  -Wl,--start-group "$sdk/build/lib/sss/libSSS_APIs.a" \
  "$sdk/build/lib/hostlib/nx_apdu/libnx_apdu.a" \
  "$sdk/build/lib/hostlib/nx_utils/libnx_utils.a" \
  "$sdk/build/lib/hostlib/smCom/libsmCom.a" \
  "$sdk/build/lib/hostlib/nx_log/libmwlog.a" -Wl,--end-group \
  "$IPI_NXP_OPENSSL_CRYPTO" "$IPI_NXP_OPENSSL_SSL" -lpthread -lrt \
  -o "$output/raw-signer-test" > "$output/compile.log" 2>&1
"$output/raw-signer-test" > "$output/test.log" 2>&1
sha256sum "$recipe/raw-signer.c" "$recipe/raw-signer.h" \
  "$recipe/raw-signer-test.c" "$recipe/test-raw-signer.sh" \
  "$output/raw-signer-test" > "$output/provenance.txt"
{
    printf 'sdk_root=%s\ncompiler=%s\nopenssl_include=%s\n' "$sdk" "$IPI_NXP_CC" "$IPI_NXP_OPENSSL_INCLUDE"
    "$IPI_NXP_CC" --version
    sha256sum "$sdk/provenance.txt" "$sdk/build/fsl_sss_ftr.h" \
      "$sdk/build/lib/sss/libSSS_APIs.a" \
      "$sdk/build/lib/hostlib/nx_apdu/libnx_apdu.a" \
      "$sdk/build/lib/hostlib/nx_utils/libnx_utils.a" \
      "$sdk/build/lib/hostlib/smCom/libsmCom.a" \
      "$sdk/build/lib/hostlib/nx_log/libmwlog.a" \
      "$IPI_NXP_OPENSSL_CRYPTO" "$IPI_NXP_OPENSSL_SSL"
} >> "$output/provenance.txt"
