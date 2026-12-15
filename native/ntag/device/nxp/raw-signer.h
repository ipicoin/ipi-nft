#ifndef IPI_NXP_RAW_SIGNER_H
#define IPI_NXP_RAW_SIGNER_H
#include "nx_apdu.h"
#define IPI_NXP_RAW_SIGNER_API_VERSION 1u

/* Caller owns the successfully opened, authenticated SDK session. Its fields
 * and key/profile binding must stay stable until the signer is retired. */
typedef struct {
    pSeSession_t session;
    int unusable;
} ipi_nxp_raw_signer;

typedef enum {
    IPI_NXP_SIGN_OK = 0,
    IPI_NXP_SIGN_ARGUMENT,
    IPI_NXP_SIGN_SESSION,
    IPI_NXP_SIGN_SDK,
    IPI_NXP_SIGN_RESPONSE,
    IPI_NXP_SIGN_UNUSABLE
} ipi_nxp_sign_result;

/* SDK status is normalized by upstream, not the original wire status.
 * No retries, normalization or cryptographic verification happen here.
 * Status must be disjoint from digest/output; overlap returns ARGUMENT without
 * writing status (valid output capacity is still cleared). Signer/session/
 * context storage must be disjoint from all caller buffers. Buffers and session
 * fields must not be mutated concurrently by the caller.
 * Do not use another SDK API concurrently: its global buffers are shared. */
ipi_nxp_sign_result ipi_nxp_sign_digest(ipi_nxp_raw_signer *signer,
    uint8_t slot, const uint8_t *digest, size_t digest_len,
    uint8_t *signature, size_t signature_len, smStatus_t *sdk_status);
#endif
