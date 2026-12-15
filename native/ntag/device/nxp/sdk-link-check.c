/* Host-only linkage/error-boundary check. Never opens a reader or device. */
#include <stdio.h>
#include <string.h>
#include "nx_apdu.h"

int main(void)
{
    uint8_t digest[32] = {0}, signature[64];
    size_t signature_len = sizeof(signature);
    memset(signature, 0xA5, sizeof(signature));
    smStatus_t status = nx_CryptoRequest_ECCSign_Digest_Oneshot(
        NULL, 0, 2, 0, digest, sizeof(digest), signature, &signature_len);
    if (status != SM_NOT_OK || signature_len != sizeof(signature)) return 1;
    for (size_t i = 0; i < sizeof(signature); i++) {
        if (signature[i] != 0xA5) return 2;
    }
    printf("real_sdk_null_session_rejected status=%04x output_unchanged=1\n", status);
    return 0;
}
