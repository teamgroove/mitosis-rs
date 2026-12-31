#define _POSIX_C_SOURCE 200809L

#include "mitosis_rs.h"

#include <errno.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

/*
 * Test-only symbol compiled into the library with --features test-hooks.
 * It is intentionally not declared in the public include/mitosis_rs.h header.
 * It enters the same catch_unwind guard as the public entry points and panics.
 */
extern char *mitosis_rs_test_panic(const char *source, const char *target);

static void fatal(const char *format, ...) {
    va_list args;
    va_start(args, format);
    fprintf(stderr, "capi harness: FAIL: ");
    vfprintf(stderr, format, args);
    fprintf(stderr, "\n");
    va_end(args);
    exit(1);
}

static void *xmalloc(size_t size) {
    void *ptr = malloc(size == 0 ? 1 : size);
    if (ptr == NULL) {
        fatal("out of memory");
    }
    return ptr;
}

static char *xstrdup(const char *text) {
    size_t len = strlen(text);
    char *copy = xmalloc(len + 1);
    memcpy(copy, text, len + 1);
    return copy;
}

static char *join_path(const char *left, const char *right) {
    size_t left_len = strlen(left);
    size_t right_len = strlen(right);
    size_t total = left_len + 1 + right_len + 1;
    char *path = xmalloc(total);
    snprintf(path, total, "%s/%s", left, right);
    return path;
}

static char *read_file(const char *path, size_t *out_len) {
    FILE *file = fopen(path, "rb");
    if (file == NULL) {
        fatal("cannot open %s: %s", path, strerror(errno));
    }
    if (fseek(file, 0, SEEK_END) != 0) {
        fatal("cannot seek %s", path);
    }
    long length = ftell(file);
    if (length < 0) {
        fatal("cannot tell %s", path);
    }
    rewind(file);
    size_t size = (size_t)length;
    char *data = xmalloc(size + 1);
    if (size > 0 && fread(data, 1, size, file) != size) {
        fatal("cannot read %s", path);
    }
    if (fclose(file) != 0) {
        fatal("cannot close %s", path);
    }
    data[size] = '\0';
    if (out_len != NULL) {
        *out_len = size;
    }
    return data;
}

static char *run_capture(const char *program, char *const argv[], size_t *out_len) {
    int fds[2];
    if (pipe(fds) != 0) {
        fatal("pipe failed: %s", strerror(errno));
    }
    pid_t pid = fork();
    if (pid < 0) {
        fatal("fork failed: %s", strerror(errno));
    }
    if (pid == 0) {
        close(fds[0]);
        if (dup2(fds[1], STDOUT_FILENO) < 0) {
            _exit(127);
        }
        close(fds[1]);
        execv(program, argv);
        _exit(127);
    }

    close(fds[1]);
    size_t capacity = 4096;
    size_t length = 0;
    char *buffer = xmalloc(capacity);
    for (;;) {
        if (length + 4096 + 1 > capacity) {
            capacity *= 2;
            buffer = realloc(buffer, capacity);
            if (buffer == NULL) {
                fatal("out of memory");
            }
        }
        ssize_t got = read(fds[0], buffer + length, capacity - length - 1);
        if (got < 0) {
            if (errno == EINTR) {
                continue;
            }
            fatal("read from child failed: %s", strerror(errno));
        }
        if (got == 0) {
            break;
        }
        length += (size_t)got;
    }
    close(fds[0]);

    int status = 0;
    while (waitpid(pid, &status, 0) < 0) {
        if (errno == EINTR) {
            continue;
        }
        fatal("waitpid failed: %s", strerror(errno));
    }
    if (!WIFEXITED(status) || WEXITSTATUS(status) != 0) {
        fatal("command %s failed (status %d)", program, status);
    }
    buffer[length] = '\0';
    if (out_len != NULL) {
        *out_len = length;
    }
    return buffer;
}

static char *run_cli_target(const char *cli, const char *target, const char *fixture,
                            size_t *out_len) {
    char *argv[5];
    argv[0] = xstrdup("mitosis-rs");
    argv[1] = xstrdup("-t");
    argv[2] = xstrdup(target);
    argv[3] = xstrdup(fixture);
    argv[4] = NULL;
    char *output = run_capture(cli, argv, out_len);
    for (size_t i = 0; i < 4; i++) {
        free(argv[i]);
    }
    return output;
}

static char *run_cli_emit_ir(const char *cli, const char *fixture, size_t *out_len) {
    char *argv[4];
    argv[0] = xstrdup("mitosis-rs");
    argv[1] = xstrdup("--emit-ir");
    argv[2] = xstrdup(fixture);
    argv[3] = NULL;
    char *output = run_capture(cli, argv, out_len);
    for (size_t i = 0; i < 3; i++) {
        free(argv[i]);
    }
    return output;
}

static void expect_bytes_equal(const char *label, const char *got, size_t got_len,
                               const char *want, size_t want_len) {
    if (got_len == want_len && memcmp(got, want, want_len) == 0) {
        return;
    }
    size_t offset = 0;
    while (offset < got_len && offset < want_len && got[offset] == want[offset]) {
        offset++;
    }
    fatal("%s: byte mismatch at offset %zu (capi=%zu bytes, cli=%zu bytes)", label, offset,
          got_len, want_len);
}

static void expect_error(const char *label, const char *context) {
    char *error = mitosis_rs_last_error();
    if (error == NULL) {
        fatal("%s: last_error is NULL", label);
    }
    if (error[0] == '\0') {
        fatal("%s: last_error is empty", label);
    }
    if (context != NULL && strstr(error, context) == NULL) {
        fatal("%s: last_error does not mention %s: %s", label, context, error);
    }
    mitosis_rs_free(error);
}

static void expect_no_error(const char *label) {
    char *error = mitosis_rs_last_error();
    if (error != NULL) {
        fatal("%s: expected no last_error, got: %s", label, error);
    }
}

int main(int argc, char **argv) {
    if (argc != 3) {
        fatal("usage: capi_harness <repo-root> <mitosis-rs-cli>");
    }
    const char *root = argv[1];
    const char *cli = argv[2];

    const char *version = mitosis_rs_version();
    if (version == NULL || version[0] == '\0') {
        fatal("mitosis_rs_version returned empty/null");
    }
    printf("capi harness: version %s (static, not freed)\n", version);

    char *targets_json = mitosis_rs_targets();
    if (targets_json == NULL) {
        fatal("mitosis_rs_targets returned NULL");
    }
    size_t targets_len = strlen(targets_json);
    if (targets_len < 2 || targets_json[0] != '[' || targets_json[targets_len - 1] != ']') {
        fatal("mitosis_rs_targets is not a JSON array: %s", targets_json);
    }
    size_t quote_count = 0;
    for (size_t i = 0; i < targets_len; i++) {
        if (targets_json[i] == '"') {
            quote_count++;
        }
    }
    if (quote_count != 42) {
        fatal("mitosis_rs_targets must list 21 targets (saw %zu quotes)", quote_count);
    }
    if (strstr(targets_json, "\"react\"") == NULL ||
        strstr(targets_json, "\"vue\"") == NULL ||
        strstr(targets_json, "\"svelte\"") == NULL) {
        fatal("mitosis_rs_targets is missing a core target: %s", targets_json);
    }
    mitosis_rs_free(targets_json);
    printf("capi harness: targets JSON lists 21 entries\n");

    const char *fixtures[2] = {"testdata/components/counter.lite.tsx",
                               "testdata/components/button.lite.tsx"};
    const char *targets[3] = {"react", "vue", "svelte"};
    int lite_comparisons = 0;
    for (size_t f = 0; f < 2; f++) {
        char *fixture_path = join_path(root, fixtures[f]);
        size_t source_len = 0;
        char *source = read_file(fixture_path, &source_len);
        (void)source_len;
        for (size_t t = 0; t < 3; t++) {
            char *got = mitosis_rs_compile_lite(source, targets[t]);
            if (got == NULL) {
                char *error = mitosis_rs_last_error();
                fatal("compile_lite %s -> %s failed: %s", fixtures[f], targets[t],
                      error != NULL ? error : "(no error)");
            }
            size_t want_len = 0;
            char *want = run_cli_target(cli, targets[t], fixture_path, &want_len);
            char label[256];
            snprintf(label, sizeof(label), "compile_lite %s -> %s", fixtures[f], targets[t]);
            expect_bytes_equal(label, got, strlen(got), want, want_len);
            mitosis_rs_free(got);
            free(want);
            expect_no_error(label);
            lite_comparisons++;
        }
        free(source);
        free(fixture_path);
    }
    printf("capi harness: Lite byte comparisons passed (%d/6)\n", lite_comparisons);

    char *counter_path = join_path(root, "testdata/components/counter.lite.tsx");
    size_t ir_len = 0;
    char *ir_json = run_cli_emit_ir(cli, counter_path, &ir_len);
    int ir_comparisons = 0;
    for (size_t t = 0; t < 3; t++) {
        char *got = mitosis_rs_compile_ir(ir_json, targets[t]);
        if (got == NULL) {
            char *error = mitosis_rs_last_error();
            fatal("compile_ir counter -> %s failed: %s", targets[t],
                  error != NULL ? error : "(no error)");
        }
        size_t want_len = 0;
        char *want = run_cli_target(cli, targets[t], counter_path, &want_len);
        char label[256];
        snprintf(label, sizeof(label), "compile_ir counter -> %s", targets[t]);
        expect_bytes_equal(label, got, strlen(got), want, want_len);
        mitosis_rs_free(got);
        free(want);
        expect_no_error(label);
        ir_comparisons++;
    }
    free(ir_json);
    free(counter_path);
    printf("capi harness: IR byte comparisons passed (%d/3)\n", ir_comparisons);

    size_t source_len = 0;
    char *counter_path_2 = join_path(root, "testdata/components/counter.lite.tsx");
    char *source = read_file(counter_path_2, &source_len);
    (void)source_len;

    if (mitosis_rs_compile_lite(source, "no-such-target") != NULL) {
        fatal("bad target unexpectedly succeeded");
    }
    expect_error("bad target", "no-such-target");

    char *ok = mitosis_rs_compile_lite(source, "react");
    if (ok == NULL) {
        fatal("compile after bad target failed");
    }
    mitosis_rs_free(ok);
    expect_no_error("success clears last_error");

    if (mitosis_rs_compile_ir("{ this is not valid json", "react") != NULL) {
        fatal("bad IR JSON unexpectedly succeeded");
    }
    expect_error("bad IR JSON", "invalid IR");

    if (mitosis_rs_compile_ir("{}", "react") != NULL) {
        fatal("incomplete IR unexpectedly succeeded");
    }
    expect_error("incomplete IR", "invalid IR");

    if (mitosis_rs_compile_lite(NULL, "react") != NULL) {
        fatal("NULL source unexpectedly succeeded");
    }
    expect_error("NULL source", "null");

    if (mitosis_rs_test_panic("ignored", "react") != NULL) {
        fatal("panic hook unexpectedly returned a value");
    }
    expect_error("panic hook", "panic");

    char *after_panic = mitosis_rs_compile_lite(source, "react");
    if (after_panic == NULL) {
        fatal("process did not survive the panic path");
    }
    mitosis_rs_free(after_panic);
    expect_no_error("success after panic");
    mitosis_rs_free(NULL);
    free(source);
    free(counter_path_2);
    printf("capi harness: error paths (bad target, bad IR, null, panic) returned NULL with readable last_error\n");
    printf("capi harness: OK\n");
    return 0;
}
