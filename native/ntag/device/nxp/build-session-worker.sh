#!/usr/bin/env bash
set -euo pipefail
umask 077
sdk=${1:?SDK_BUILD_ROOT including ex_common required}
output=${2:?NEW_OUTPUT_DIRECTORY required}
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
archives=("$sdk/build/lib/sss/ex/src/libex_common.a" "$sdk/build/lib/sss/libSSS_APIs.a"
 "$sdk/build/lib/hostlib/nx_apdu/libnx_apdu.a" "$sdk/build/lib/hostlib/nx_utils/libnx_utils.a"
 "$sdk/build/lib/hostlib/smCom/libsmCom.a" "$sdk/build/lib/hostlib/nx_log/libmwlog.a")
"$IPI_NXP_CC" -std=c11 -D_POSIX_C_SOURCE=200809L -DSSS_USE_FTR_FILE -DFLOW_SILENT \
  -Wall -Wextra -Werror "${includes[@]}" "$recipe/session-worker.c" "$recipe/raw-signer.c" \
  -Wl,--start-group "${archives[@]}" -Wl,--end-group \
  "$IPI_NXP_OPENSSL_CRYPTO" "$IPI_NXP_OPENSSL_SSL" -lpthread -lrt \
  -o "$output/session-worker" > "$output/compile.log" 2>&1
{
 "$IPI_NXP_CC" --version
 sha256sum "$recipe/session-worker.c" "$recipe/raw-signer.c" "$recipe/raw-signer.h" \
   "$recipe/build-session-worker.sh" "$sdk/provenance.txt" "$sdk/build/fsl_sss_ftr.h" \
   "${archives[@]}" "$IPI_NXP_OPENSSL_CRYPTO" "$IPI_NXP_OPENSSL_SSL" "$output/session-worker"
} > "$output/provenance.txt"
