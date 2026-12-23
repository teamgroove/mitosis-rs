/* compile.c — compile a .lite.tsx component with the mitosis-rs C adapter.
 *
 * Usage: ./compile <file.lite.tsx> [target]
 *
 * Links against ../../../adapters/c/mitosis.c (unmodified) through the
 * embedded wasm32-wasip2 component. Prints the generated code to stdout.
 */
#include "mitosis.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char *read_file(const char *path, size_t *out_len) {
  FILE *fp = fopen(path, "rb");
  if (!fp) return NULL;
  if (fseek(fp, 0, SEEK_END) != 0) {
    fclose(fp);
    return NULL;
  }
  long size = ftell(fp);
  if (size < 0) {
    fclose(fp);
    return NULL;
  }
  rewind(fp);
  char *buf = malloc((size_t)size + 1);
  if (!buf) {
    fclose(fp);
    return NULL;
  }
  size_t got = fread(buf, 1, (size_t)size, fp);
  fclose(fp);
  if (got != (size_t)size) {
    free(buf);
    return NULL;
  }
  buf[got] = '\0';
  *out_len = got;
  return buf;
}

int main(int argc, char **argv) {
  if (argc < 2 || argc > 3) {
    fprintf(stderr, "usage: %s <file.lite.tsx> [target]\n", argv[0]);
    return 64;
  }
  const char *file = argv[1];
  const char *target = argc == 3 ? argv[2] : "svelte";

  size_t source_len = 0;
  char *source = read_file(file, &source_len);
  if (!source) {
    fprintf(stderr, "cannot read %s\n", file);
    return 66;
  }

  mitosis_ctx *ctx = mitosis_new();
  if (!ctx) {
    fprintf(stderr, "failed to load the mitosis wasm component\n");
    free(source);
    return 70;
  }

  size_t out_len = 64 * 1024;
  char *out = malloc(out_len);
  if (!out) {
    fprintf(stderr, "out of memory\n");
    mitosis_free_ctx(ctx);
    free(source);
    return 71;
  }

  int rc;
  for (;;) {
    rc = mitosis_compile(ctx, source, target, file, out, out_len);
    if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL && out_len < 16 * 1024 * 1024) {
      out_len *= 2;
      char *grown = realloc(out, out_len);
      if (!grown) break;
      out = grown;
      continue;
    }
    break;
  }

  int status = 0;
  if (rc == MITOSIS_OK) {
    fputs(out, stdout);
    if (out_len > 0 && out[strlen(out) - 1] != '\n') fputc('\n', stdout);
  } else {
    fprintf(stderr, "compile failed (%d): %s\n", rc, mitosis_last_error(ctx));
    status = 1;
  }

  free(out);
  mitosis_free_ctx(ctx);
  free(source);
  return status;
}
