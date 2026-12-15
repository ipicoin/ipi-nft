/* Actual SDK serialization, synthetic post-session responses; no hardware. */
#include <assert.h>
#include <pthread.h>
#include <stdio.h>
#include <stdatomic.h>
#include <string.h>
#include <unistd.h>
#include "raw-signer.h"

static size_t response_bytes = 66;
static smStatus_t transport_status = SM_OK;
static uint16_t wire_status = 0x9100;
static unsigned calls;
static atomic_uint active;
static uint8_t expected_slot = 2;
static uint8_t expected_digest[32];

static smStatus_t exchange(SeSession_t *session, const tlvHeader_t *header,
    uint8_t *command_header, size_t command_header_len, uint8_t *data,
    size_t data_len, uint8_t *response, size_t *response_len,
    uint8_t has_le, uint8_t extended, void *options)
{
    (void)session; (void)command_header;
    assert(atomic_fetch_add(&active, 1) == 0);
    const uint8_t expected_header[] = {0x90, 0x4C, 0, 0};
    const uint8_t prefix[] = {3, 5, 0, expected_slot, 0};
    assert(sizeof(*header) == 4);
    assert(memcmp(header, expected_header, 4) == 0);
    assert(command_header_len == 0 && data_len == 37);
    assert(memcmp(data, prefix, 5) == 0);
    assert(memcmp(data + 5, expected_digest, 32) == 0);
    assert(has_le == 1 && extended == 0);
    assert(options && *(nx_ev2_comm_mode_t *)options == EV2_CommMode_FULL);
    calls++;
    /* An overlap would corrupt the SDK's shared request buffer. */
    usleep(1000);
    assert(memcmp(data, prefix, 5) == 0);
    assert(memcmp(data + 5, expected_digest, 32) == 0);
    assert(*response_len >= response_bytes);
    memset(response, 0x11, response_bytes);
    if (response_bytes >= 2) {
        response[response_bytes - 2] = wire_status >> 8;
        response[response_bytes - 1] = wire_status & 0xFF;
    }
    *response_len = response_bytes;
    assert(atomic_fetch_sub(&active, 1) == 1);
    return transport_status;
}

static void setup(ipi_nxp_raw_signer *signer, SeSession_t *session,
    nx_auth_sigma_dynamic_ctx_t *dynamic)
{
    memset(session, 0, sizeof(*session));
    memset(dynamic, 0, sizeof(*dynamic));
    dynamic->selectedSecureTunnelType = knx_SecureSymmType_AES256_NTAG;
    session->authType = knx_AuthType_SIGMA_I_Verifier;
    session->ctx.pdynSigICtx = dynamic;
    session->userCryptoCommMode = Nx_CommMode_FULL;
    session->fp_TXn = exchange;
    *signer = (ipi_nxp_raw_signer){.session = session};
    response_bytes = 66; transport_status = SM_OK; wire_status = 0x9100;
    calls = 0;
}

static void assert_zero(const uint8_t *bytes, size_t n)
{
    for (size_t i = 0; i < n; i++) assert(bytes[i] == 0);
}

static void *thread_sign(void *argument)
{
    ipi_nxp_raw_signer *signer = argument;
    uint8_t out[64]; smStatus_t status;
    assert(ipi_nxp_sign_digest(signer, 2, expected_digest, 32, out, 64, &status) == IPI_NXP_SIGN_OK);
    for (size_t i = 0; i < 64; i++) assert(out[i] == 0x11);
    return NULL;
}

int main(void)
{
    ipi_nxp_raw_signer signer;
    SeSession_t session;
    nx_auth_sigma_dynamic_ctx_t dynamic;
    uint8_t output[64]; smStatus_t status;
    for (size_t i = 0; i < 32; i++) expected_digest[i] = (uint8_t)i;
    setup(&signer, &session, &dynamic);
    /* Fails if forwarding uses data-signing, double hashing, wrong fields,
     * permissive output length, or a stub instead of the actual SDK. */
    assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32, output, 64, &status) == IPI_NXP_SIGN_OK);
    assert(status == SM_OK && calls == 1 && !signer.unusable);
    for (size_t i = 0; i < 64; i++) assert(output[i] == 0x11);

    for (size_t n = 0; n <= 33; n++) {
        if (n == 32) continue;
        setup(&signer, &session, &dynamic); memset(output, 0xA5, 64);
        assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, n, output, 64, &status) == IPI_NXP_SIGN_ARGUMENT);
        assert(calls == 0); assert_zero(output, 64);
    }
    setup(&signer, &session, &dynamic);
    assert(ipi_nxp_sign_digest(&signer, 5, expected_digest, 32, output, 64, &status) == IPI_NXP_SIGN_ARGUMENT);
    assert(calls == 0); assert_zero(output, 64);

    for (unsigned bad = 0; bad < 10; bad++) {
        setup(&signer, &session, &dynamic); memset(output, 0xA5, 64);
        if (bad == 0) session.authType = knx_AuthType_None;
        if (bad == 1) session.ctx.pdynSigICtx = NULL;
        if (bad == 2) session.userCryptoCommMode = Nx_CommMode_Plain;
        if (bad == 3) session.fp_TXn = NULL;
        if (bad == 4) dynamic.selectedSecureTunnelType = knx_SecureSymmType_None;
        if (bad == 5) session.userCryptoCommMode = Nx_CommMode_MAC;
        if (bad == 6) session.userCryptoCommMode = Nx_CommMode_NA;
        if (bad == 7) session.authType = knx_AuthType_SIGMA_I_Prover;
        if (bad == 8) session.authType = knx_AuthType_SYMM_AUTH;
        if (bad == 9) signer.session = NULL;
        assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32, output, 64, &status) == IPI_NXP_SIGN_SESSION);
        assert(calls == 0); assert_zero(output, 64);
    }
    const size_t lengths[] = {0, 1, 2, 65, 67};
    for (size_t i = 0; i < sizeof(lengths)/sizeof(lengths[0]); i++) {
        setup(&signer, &session, &dynamic); response_bytes = lengths[i];
        memset(output, 0xA5, 64);
        assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32, output, 64, &status) != IPI_NXP_SIGN_OK);
        assert(signer.unusable && calls == 1); assert_zero(output, 64);
        response_bytes = 66;
        assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32, output, 64, &status) == IPI_NXP_SIGN_UNUSABLE);
        assert(calls == 1);
    }
    for (unsigned fault = 0; fault < 2; fault++) {
        setup(&signer, &session, &dynamic);
        if (fault == 0) wire_status = 0x91AE;
        else transport_status = SM_NOT_OK;
        assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32, output, 64, &status) == IPI_NXP_SIGN_SDK);
        assert(status == (fault == 0 ? 0x91AE : SM_NOT_OK));
        assert(signer.unusable && calls == 1); assert_zero(output, 64);
    }
    setup(&signer, &session, &dynamic);
    memcpy(output, expected_digest, 32);
    assert(ipi_nxp_sign_digest(&signer, 2, output, 32, output, 64, &status) == IPI_NXP_SIGN_OK);
    for (size_t i = 0; i < 64; i++) assert(output[i] == 0x11);

    setup(&signer, &session, &dynamic);
    memset(output, 0xA5, 64);
    assert(ipi_nxp_sign_digest(NULL, 2, expected_digest, 32, output, 64, &status) == IPI_NXP_SIGN_ARGUMENT);
    assert_zero(output, 64);
    assert(ipi_nxp_sign_digest(&signer, 2, NULL, 32, output, 64, &status) == IPI_NXP_SIGN_ARGUMENT);
    assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32, NULL, 64, &status) == IPI_NXP_SIGN_ARGUMENT);
    assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32, output, 64, NULL) == IPI_NXP_SIGN_ARGUMENT);
    uint8_t guarded[66]; memset(guarded, 0xA5, sizeof(guarded));
    assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32, guarded + 1, 63, &status) == IPI_NXP_SIGN_ARGUMENT);
    assert(guarded[0] == 0xA5 && guarded[64] == 0xA5 && guarded[65] == 0xA5);
    assert_zero(guarded + 1, 63);
    assert(calls == 0);
    /* A status output inside signature storage must not corrupt either the
     * failure zeroing or the successful signature/result interpretation. */
    for (unsigned fault = 0; fault < 2; fault++) {
        setup(&signer, &session, &dynamic);
        if (fault) transport_status = SM_NOT_OK;
        union { smStatus_t align; uint8_t bytes[64]; } alias;
        memset(alias.bytes, 0xA5, sizeof(alias.bytes));
        assert(ipi_nxp_sign_digest(&signer, 2, expected_digest, 32,
            alias.bytes, 64, (smStatus_t *)(void *)(alias.bytes + 4)) == IPI_NXP_SIGN_ARGUMENT);
        assert(calls == 0); assert_zero(alias.bytes, 64);
    }
    setup(&signer, &session, &dynamic);
    union { smStatus_t align; uint8_t bytes[32]; } digest_alias;
    memcpy(digest_alias.bytes, expected_digest, 32);
    memset(output, 0xA5, 64);
    assert(ipi_nxp_sign_digest(&signer, 2, digest_alias.bytes, 32, output, 64,
        &digest_alias.align) == IPI_NXP_SIGN_ARGUMENT);
    assert(calls == 0 && memcmp(digest_alias.bytes, expected_digest, 32) == 0);
    assert_zero(output, 64);
    for (uint8_t slot = 0; slot <= 4; slot++) {
        setup(&signer, &session, &dynamic); expected_slot = slot;
        /* Upstream normalizes both success statuses, not arbitrary 90xx/91xx. */
        wire_status = slot % 2 ? 0x9000 : 0x9100;
        dynamic.selectedSecureTunnelType = slot % 2 ? knx_SecureSymmType_AES128_NTAG : knx_SecureSymmType_AES256_NTAG;
        assert(ipi_nxp_sign_digest(&signer, slot, expected_digest, 32, output, 64, &status) == IPI_NXP_SIGN_OK);
        assert(calls == 1 && status == SM_OK);
    }
    expected_slot = 2;
    /* Separate sessions must share the same global SDK exclusion boundary. */
    ipi_nxp_raw_signer parallel[8];
    SeSession_t sessions[8]; nx_auth_sigma_dynamic_ctx_t contexts[8];
    for (size_t i = 0; i < 8; i++) setup(&parallel[i], &sessions[i], &contexts[i]);
    pthread_t threads[8];
    for (size_t i = 0; i < 8; i++) assert(pthread_create(&threads[i], NULL, thread_sign, &parallel[i]) == 0);
    for (size_t i = 0; i < 8; i++) assert(pthread_join(threads[i], NULL) == 0);
    assert(calls == 8);
    puts("raw_signer_real_sdk_synthetic_transport_boundaries_passed");
    return 0;
}
