#include "raw-signer.h"
#include <pthread.h>
#include <string.h>

/* nx_apdu uses process-global buffers, including across different sessions. */
static pthread_mutex_t sdk_lock = PTHREAD_MUTEX_INITIALIZER;

static int overlaps(const void *a, size_t a_len, const void *b, size_t b_len)
{
    if (!a || !b || !a_len || !b_len) return 0;
    uintptr_t left = (uintptr_t)a, right = (uintptr_t)b;
    return left <= right ? right - left < a_len : left - right < b_len;
}

ipi_nxp_sign_result ipi_nxp_sign_digest(ipi_nxp_raw_signer *signer,
    uint8_t slot, const uint8_t *digest, size_t digest_len,
    uint8_t *signature, size_t signature_len, smStatus_t *sdk_status)
{
    uint8_t input[32] = {0}, raw[64] = {0};
    size_t raw_len = sizeof(raw);
    ipi_nxp_sign_result result = IPI_NXP_SIGN_ARGUMENT;
    size_t clear_len = signature_len < 64 ? signature_len : 64;
    int status_overlaps = overlaps(sdk_status, sizeof(*sdk_status), signature, clear_len) ||
        overlaps(sdk_status, sizeof(*sdk_status), digest, digest_len == 32 ? 32 : 0);
    /* Preserve input before clearing output, including overlapping buffers. */
    if (digest && digest_len == sizeof(input)) memcpy(input, digest, sizeof(input));
    if (signature) memset(signature, 0, clear_len);
    if (status_overlaps) return IPI_NXP_SIGN_ARGUMENT;
    if (sdk_status) *sdk_status = SM_NOT_OK;
    if (!signer || !digest || digest_len != 32 || !signature ||
        signature_len != 64 || !sdk_status || slot > 4) return result;
    if (pthread_mutex_lock(&sdk_lock) != 0) return IPI_NXP_SIGN_SESSION;
    if (signer->unusable) {
        result = IPI_NXP_SIGN_UNUSABLE;
        goto done;
    }
    pSeSession_t session = signer->session;
    if (!session || session->authType != knx_AuthType_SIGMA_I_Verifier ||
        !session->ctx.pdynSigICtx || !session->fp_TXn ||
        session->userCryptoCommMode != Nx_CommMode_FULL ||
        (session->ctx.pdynSigICtx->selectedSecureTunnelType != knx_SecureSymmType_AES128_NTAG &&
         session->ctx.pdynSigICtx->selectedSecureTunnelType != knx_SecureSymmType_AES256_NTAG)) {
        result = IPI_NXP_SIGN_SESSION;
        goto done;
    }
    *sdk_status = nx_CryptoRequest_ECCSign_Digest_Oneshot(
        session, 0, slot, 0, input, sizeof(input), raw, &raw_len);
    if (*sdk_status != SM_OK) {
        signer->unusable = 1;
        result = IPI_NXP_SIGN_SDK;
        goto done;
    }
    if (raw_len != sizeof(raw)) {
        signer->unusable = 1;
        result = IPI_NXP_SIGN_RESPONSE;
        goto done;
    }
    memcpy(signature, raw, sizeof(raw));
    result = IPI_NXP_SIGN_OK;
done:
    /* Do not retain failed/partial signatures in this adapter's stack buffer. */
    for (size_t i = 0; i < sizeof(raw); i++) ((volatile uint8_t *)raw)[i] = 0;
    pthread_mutex_unlock(&sdk_lock);
    return result;
}
