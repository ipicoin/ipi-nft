/* One-shot supplied-VCOM evaluation worker; never a chain execution service. */
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <unistd.h>
#include "ex_sss_boot.h"
#include "fsl_sss_nx_types.h"
#include "raw-signer.h"

_Static_assert(SSS_HAVE_LOG_SILENT && SSS_HAVE_AUTH_SIGMA_I_VERIFIER &&
    SSS_HAVE_HOSTCRYPTO_OPENSSL && SSS_HAVE_SMCOM_VCOM &&
    SSS_HAVE_NX_TYPE_NX_R_DA && SSS_HAVE_SECURE_TUNNELING_NTAG_AES128_AES256_EV2,
    "worker requires the pinned silent authenticated application evaluation build");

static int read_request(uint8_t request[37])
{
    size_t n = 0;
    while (n < 37) {
        ssize_t got = read(STDIN_FILENO, request + n, 37 - n);
        if (got <= 0) return 0;
        n += (size_t)got;
    }
    uint8_t extra;
    if (read(STDIN_FILENO, &extra, 1) != 0) return 0;
    const uint8_t prefix[5] = {0, 0, 0, 33, 1};
    return memcmp(request, prefix, sizeof(prefix)) == 0;
}

static int private_file(const char *root, const char *name, off_t maximum)
{
    char path[256];
    int n = snprintf(path, sizeof(path), "%s/cert_and_key/nist_p/%s", root, name);
    struct stat st;
    return n > 0 && (size_t)n < sizeof(path) && lstat(path, &st) == 0 &&
        S_ISREG(st.st_mode) && st.st_uid == geteuid() &&
        (st.st_mode & 0777) == 0600 && st.st_size > 0 && st.st_size <= maximum;
}

static int credential_files(const char *root)
{
    struct stat st;
    return lstat(root, &st) == 0 && S_ISDIR(st.st_mode) &&
        st.st_uid == geteuid() && (st.st_mode & 0777) == 0700 &&
        private_file(root, "host_leaf_keypair.der", 200) &&
        private_file(root, "host_leaf_certificate.der", 1024) &&
        private_file(root, "device_root_certificate.der", 1024);
}

static int explicit_tty(const char *path)
{
    size_t n = strlen(path);
    if (n <= 8 || n >= 128 || strncmp(path, "/dev/tty", 8) != 0) return 0;
    for (size_t i = 8; i < n; i++) {
        char c = path[i];
        if (!((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
              (c >= '0' && c <= '9') || c == '_' || c == '-' || c == '.')) return 0;
    }
    return 1;
}

int main(int argc, char **argv)
{
    if (argc != 5 || strcmp(argv[1], "--evaluation-v1") != 0 ||
        argv[2][0] != '/' || strlen(argv[2]) >= 150 || !explicit_tty(argv[3]) ||
        strlen(argv[4]) != 1 || argv[4][0] < '0' || argv[4][0] > '4') return 2;
    struct sigaction action = {0};
    action.sa_handler = SIG_DFL;
    if (sigemptyset(&action.sa_mask) != 0 || sigaction(SIGALRM, &action, NULL) != 0) return 2;
    sigset_t unblocked;
    if (sigemptyset(&unblocked) != 0 || sigaddset(&unblocked, SIGALRM) != 0 ||
        sigprocmask(SIG_UNBLOCK, &unblocked, NULL) != 0) return 2;
    alarm(10);
    uint8_t request[37];
    if (!read_request(request)) return 3;
    if (!credential_files(argv[2]) || setenv("NX_AUTH_CERT_DIR", argv[2], 1) != 0) return 4;

    struct stat original, opened;
    if (lstat(argv[3], &original) != 0 || !S_ISCHR(original.st_mode)) return 5;
    int lease = open(argv[3], O_RDWR | O_NOCTTY | O_NONBLOCK | O_NOFOLLOW | O_CLOEXEC);
    if (lease < 0) return 5;
    if (fstat(lease, &opened) != 0 || !S_ISCHR(opened.st_mode) ||
        original.st_dev != opened.st_dev || original.st_ino != opened.st_ino ||
        original.st_rdev != opened.st_rdev) { close(lease); return 5; }
    if (flock(lease, LOCK_EX | LOCK_NB) != 0) { close(lease); return 9; }

    int result = 6;
    ex_sss_boot_ctx_t context = {0};
    uint8_t signature[64] = {0};
    if (ex_sss_boot_open(&context, argv[3]) != kStatus_SSS_Success) goto done;
    if (context.session.subsystem != kType_SSS_SE_NX) goto done;
    pSeSession_t session = &((sss_nx_session_t *)&context.session)->s_ctx;
    if (session->authType != knx_AuthType_SIGMA_I_Verifier || !session->ctx.pdynSigICtx) goto done;
    nx_ev2_comm_mode_t mode = EV2_CommMode_NA;
    if (nx_get_comm_mode(session, Nx_CommMode_NA, NX_INS_CRYPTO_REQ, &mode, NULL) != SM_OK ||
        mode != EV2_CommMode_FULL || session->userCryptoCommMode != Nx_CommMode_FULL) goto done;
    ipi_nxp_raw_signer signer = {.session = session};
    smStatus_t sdk_status = SM_NOT_OK;
    result = ipi_nxp_sign_digest(&signer, (uint8_t)(argv[4][0] - '0'), request + 5, 32,
        signature, sizeof(signature), &sdk_status) == IPI_NXP_SIGN_OK ? 0 : 7;
done:
    ex_sss_session_close(&context);
    if (close(lease) != 0 && result == 0) result = 5;
    if (result != 0) return result;
    uint8_t response[69] = {0, 0, 0, 65, 1};
    memcpy(response + 5, signature, sizeof(signature));
    if (fwrite(response, 1, sizeof(response), stdout) != sizeof(response) || fflush(stdout) != 0) return 8;
    return 0;
}
