#!/usr/bin/env bash
# Builds real pinned middleware; never installs libraries or opens a device.
set -euo pipefail
umask 077
source_repo=${1:?usage: build-sdk.sh SOURCE_GIT_REPOSITORY NEW_OUTPUT_DIRECTORY}
output=${2:?usage: build-sdk.sh SOURCE_GIT_REPOSITORY NEW_OUTPUT_DIRECTORY}
recipe_dir=$(cd -- "$(dirname -- "$0")" && pwd)
revision=c167a961236e3d3056407723ef81b1f86b40b8cc
: "${IPI_NXP_CC:?absolute C compiler path required}"
: "${IPI_NXP_CXX:?absolute C++ compiler path required}"
: "${IPI_NXP_CMAKE:?absolute CMake path required}"
: "${IPI_NXP_MAKE:?absolute make path required}"
: "${IPI_NXP_OPENSSL_INCLUDE:?OpenSSL include directory required}"
: "${IPI_NXP_OPENSSL_CRYPTO:?absolute libcrypto path required}"
: "${IPI_NXP_OPENSSL_SSL:?absolute libssl path required}"
for tool in "$IPI_NXP_CC" "$IPI_NXP_CXX" "$IPI_NXP_CMAKE" "$IPI_NXP_MAKE"; do
    [[ "$tool" = /* && -x "$tool" ]] || { echo 'invalid absolute tool path' >&2; exit 1; }
done
for library in "$IPI_NXP_OPENSSL_CRYPTO" "$IPI_NXP_OPENSSL_SSL"; do
    [[ "$library" = /* && -f "$library" ]] || { echo 'invalid absolute library path' >&2; exit 1; }
done
[[ "$IPI_NXP_OPENSSL_INCLUDE" = /* && -f "$IPI_NXP_OPENSSL_INCLUDE/openssl/ssl.h" ]]
test "$(git -C "$source_repo" rev-parse HEAD)" = "$revision"
test -z "$(git -C "$source_repo" status --porcelain)"
# Reject existing output, including a dangling symlink; preserve failed runs.
[[ ! -e "$output" && ! -L "$output" ]]
mkdir -- "$output"
output=$(cd -- "$output" && pwd)
mkdir -- "$output/source" "$output/build" "$output/build/ipi-stage"
git -C "$source_repo" archive "$revision" | tar -x -C "$output/source"

# Upstream POST_BUILD copies to /usr/local/lib using sudo. Change only those
# five staging commands in the private source copy; cryptographic code is intact.
node --input-type=module - "$output/source" <<'JS'
import fs from 'node:fs';
import path from 'node:path';
const root=process.argv[2];
for (const file of ['lib/sss/CMakeLists.txt','lib/sss/ex/src/CMakeLists.txt',
 'lib/hostlib/smCom/CMakeLists.txt','lib/hostlib/nx_log/CMakeLists.txt',
 'lib/hostlib/nx_apdu/CMakeLists.txt']) {
 const p=path.join(root,file), s=fs.readFileSync(p,'utf8');
 const from='COMMAND sudo cp $<TARGET_FILE:${PROJECT_NAME}> /usr/local/lib/';
 if(s.split(from).length!==2) throw Error('unexpected staging source: '+file);
 fs.writeFileSync(p,s.replace(from,
 'COMMAND ${CMAKE_COMMAND} -E copy $<TARGET_FILE:${PROJECT_NAME}> "${CMAKE_BINARY_DIR}/ipi-stage/"')
 .replaceAll('to /usr/local/lib/','to private ipi-stage/'));
}
JS
{
    printf 'source_revision=%s\n' "$revision"
    printf 'source_tree=%s\n' "$(git -C "$source_repo" rev-parse HEAD^{tree})"
    printf 'recipe_sha256='; sha256sum "$recipe_dir/build-sdk.sh"
    printf 'host_check_sha256='; sha256sum "$recipe_dir/sdk-link-check.c"
    "$IPI_NXP_CC" --version
    "$IPI_NXP_CMAKE" --version
    "$IPI_NXP_MAKE" --version
    printf 'compiler=%s\ncpp_compiler=%s\ncmake=%s\nmake=%s\n' \
      "$IPI_NXP_CC" "$IPI_NXP_CXX" "$IPI_NXP_CMAKE" "$IPI_NXP_MAKE"
    printf 'openssl_include=%s\n' "$IPI_NXP_OPENSSL_INCLUDE"
    sha256sum "$IPI_NXP_OPENSSL_CRYPTO" "$IPI_NXP_OPENSSL_SSL" "$output/source/LICENSE.txt"
    printf 'upstream_sbom_present='; test -f "$output/source/SBOM.spdx" && echo yes || echo no
} > "$output/provenance.txt"
"$IPI_NXP_CMAKE" -S "$output/source" -B "$output/build" \
  -DCMAKE_C_COMPILER="$IPI_NXP_CC" -DCMAKE_CXX_COMPILER="$IPI_NXP_CXX" \
  -DCMAKE_MAKE_PROGRAM="$IPI_NXP_MAKE" -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_EXPORT_COMPILE_COMMANDS=ON \
  -DNXMW_Host=PCLinux64 -DNXMW_NX_Type=NX_R_DA -DNXMW_SMCOM=VCOM \
  -DNXMW_HostCrypto=OPENSSL -DNXMW_OpenSSL=3_0 \
  -DNXMW_Auth=SIGMA_I_Verifier -DNXMW_Secure_Tunneling=NTAG_AES128_AES256_EV2 \
  -DNXMW_Auth_Asymm_Host_Curve=NIST_P -DNXMW_Log=Silent \
  -DOPENSSL_INCLUDE_DIR="$IPI_NXP_OPENSSL_INCLUDE" \
  -DOPENSSL_CRYPTO_LIBRARY="$IPI_NXP_OPENSSL_CRYPTO" \
  -DOPENSSL_SSL_LIBRARY="$IPI_NXP_OPENSSL_SSL" > "$output/configure.log" 2>&1
"$IPI_NXP_CMAKE" --build "$output/build" --target SSS_APIs --parallel 2 > "$output/build.log" 2>&1
includes=(-I"$output/build" -I"$IPI_NXP_OPENSSL_INCLUDE")
for directory in lib/hostlib/nx_apdu/inc lib/hostlib/inc lib/sss/inc \
  lib/sss/ex/inc lib/sss/port/default lib/hostlib/smCom \
  lib/hostlib/nx_utils lib/hostlib/nx_log; do
    includes+=(-I"$output/source/$directory")
done
"$IPI_NXP_CC" -DSSS_USE_FTR_FILE -DFLOW_SILENT "${includes[@]}" \
  "$recipe_dir/sdk-link-check.c" -Wl,--start-group \
  "$output/build/lib/sss/libSSS_APIs.a" \
  "$output/build/lib/hostlib/nx_apdu/libnx_apdu.a" \
  "$output/build/lib/hostlib/nx_utils/libnx_utils.a" \
  "$output/build/lib/hostlib/smCom/libsmCom.a" \
  "$output/build/lib/hostlib/nx_log/libmwlog.a" -Wl,--end-group \
  "$IPI_NXP_OPENSSL_CRYPTO" "$IPI_NXP_OPENSSL_SSL" -lpthread -lrt \
  -o "$output/sdk-link-check" > "$output/link.log" 2>&1
"$output/sdk-link-check" > "$output/link-check.log" 2>&1
sha256sum "$output/sdk-link-check" "$output/build/lib/sss/libSSS_APIs.a" \
  "$output/build/lib/hostlib/nx_apdu/libnx_apdu.a" \
  "$output/build/lib/hostlib/nx_utils/libnx_utils.a" \
  "$output/build/lib/hostlib/smCom/libsmCom.a" \
  "$output/build/lib/hostlib/nx_log/libmwlog.a" >> "$output/provenance.txt"
printf 'sdk_build_and_host_link_check_passed output=%s\n' "$output"
