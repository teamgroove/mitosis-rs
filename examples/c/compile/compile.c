/* compile.c — compile a .lite.tsx component with the mitosis-rs C adapter.
 *
 * Usage: ./compile <input> -t <target> [-o <outdir>]
 *
 * Links against ../../../adapters/c/mitosis.c (unmodified) through the
 * embedded wasm32-wasip2 component. Without -o the generated code is printed
 * to stdout; with -o it is written to <outdir>/<stem><extension>.
 */
#include "mitosis.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>

static void print_usage(FILE *fp, const char *prog) {
  fprintf(fp, "usage: %s <input> -t <target> [-o <outdir>]\n", prog);
}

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

static const char *target_extension(const char *target) {
  if (strcmp(target, "react") == 0 || strcmp(target, "solid") == 0) {
    return ".jsx";
  }
  if (strcmp(target, "svelte") == 0) return ".svelte";
  if (strcmp(target, "vue") == 0) return ".vue";
  if (strcmp(target, "html") == 0) return ".html";
  return ".js";
}

static void output_stem(const char *path, char *buf, size_t buf_len) {
  const char *base = strrchr(path, '/');
  base = base ? base + 1 : path;
  size_t len = strlen(base);
  static const char *const suffixes[] = {
      ".lite.tsx", ".lite.ts", ".tsx", ".jsx", ".ts", ".js", NULL};
  for (size_t i = 0; suffixes[i]; i++) {
    size_t suffix_len = strlen(suffixes[i]);
    if (len > suffix_len &&
        strcmp(base + len - suffix_len, suffixes[i]) == 0) {
      len -= suffix_len;
      break;
    }
  }
  if (len >= buf_len) len = buf_len - 1;
  memcpy(buf, base, len);
  buf[len] = '\0';
}

static int mkdir_p(const char *path) {
  char *tmp = malloc(strlen(path) + 1);
  if (!tmp) return -1;
  strcpy(tmp, path);
  size_t len = strlen(tmp);
  while (len > 1 && tmp[len - 1] == '/') tmp[--len] = '\0';
  for (char *p = tmp + 1; *p; p++) {
    if (*p == '/') {
      *p = '\0';
      if (mkdir(tmp, 0777) != 0 && errno != EEXIST) {
        free(tmp);
        return -1;
      }
      *p = '/';
    }
  }
  if (mkdir(tmp, 0777) != 0 && errno != EEXIST) {
    free(tmp);
    return -1;
  }
  free(tmp);
  return 0;
}

int main(int argc, char **argv) {
  const char *file = NULL;
  const char *target = NULL;
  const char *out_dir = NULL;
  int positional_only = 0;

  for (int i = 1; i < argc; i++) {
    const char *arg = argv[i];
    if (positional_only) {
      if (file) {
        fprintf(stderr, "unexpected argument: %s\n", arg);
        print_usage(stderr, argv[0]);
        return 64;
      }
      file = arg;
      continue;
    }
    if (strcmp(arg, "--") == 0) {
      positional_only = 1;
    } else if (strcmp(arg, "-h") == 0 || strcmp(arg, "--help") == 0) {
      print_usage(stdout, argv[0]);
      return 0;
    } else if (strcmp(arg, "-t") == 0 || strcmp(arg, "--target") == 0 ||
               strcmp(arg, "--to") == 0) {
      if (i + 1 >= argc) {
        fprintf(stderr, "missing value for %s\n", arg);
        print_usage(stderr, argv[0]);
        return 64;
      }
      target = argv[++i];
    } else if (strncmp(arg, "--target=", 9) == 0) {
      target = arg + 9;
    } else if (strncmp(arg, "--to=", 5) == 0) {
      target = arg + 5;
    } else if (strncmp(arg, "-t=", 3) == 0) {
      target = arg + 3;
    } else if (strcmp(arg, "-o") == 0 || strcmp(arg, "--out-dir") == 0) {
      if (i + 1 >= argc) {
        fprintf(stderr, "missing value for %s\n", arg);
        print_usage(stderr, argv[0]);
        return 64;
      }
      out_dir = argv[++i];
    } else if (strncmp(arg, "--out-dir=", 10) == 0) {
      out_dir = arg + 10;
    } else if (strncmp(arg, "-o=", 3) == 0) {
      out_dir = arg + 3;
    } else if (arg[0] == '-' && arg[1] != '\0') {
      fprintf(stderr, "unknown option: %s\n", arg);
      print_usage(stderr, argv[0]);
      return 64;
    } else {
      if (file) {
        fprintf(stderr, "unexpected argument: %s\n", arg);
        print_usage(stderr, argv[0]);
        return 64;
      }
      file = arg;
    }
  }

  if (!file || !target || !*target || (out_dir && !*out_dir)) {
    if (out_dir && !*out_dir) fprintf(stderr, "empty outdir\n");
    else if (!file) fprintf(stderr, "missing input file\n");
    else if (!target || !*target) fprintf(stderr, "missing target\n");
    print_usage(stderr, argv[0]);
    return 64;
  }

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
    size_t code_len = strlen(out);
    if (out_dir) {
      char stem[512];
      output_stem(file, stem, sizeof(stem));
      const char *ext = target_extension(target);
      size_t path_len = strlen(out_dir) + strlen(stem) + strlen(ext) + 2;
      char *out_path = malloc(path_len);
      if (!out_path) {
        fprintf(stderr, "out of memory\n");
        status = 71;
      } else {
        snprintf(out_path, path_len, "%s/%s%s", out_dir, stem, ext);
        if (mkdir_p(out_dir) != 0) {
          fprintf(stderr, "cannot create %s: %s\n", out_dir, strerror(errno));
          status = 1;
        } else {
          FILE *fp = fopen(out_path, "wb");
          if (!fp) {
            fprintf(stderr, "cannot write %s: %s\n", out_path, strerror(errno));
            status = 1;
          } else {
            int ok = fwrite(out, 1, code_len, fp) == code_len;
            if (fclose(fp) != 0) ok = 0;
            if (!ok) {
              fprintf(stderr, "cannot write %s\n", out_path);
              status = 1;
            }
          }
        }
        free(out_path);
      }
    } else {
      fputs(out, stdout);
      if (code_len > 0 && out[code_len - 1] != '\n') fputc('\n', stdout);
    }
  } else {
    fprintf(stderr, "compile failed (%d): %s\n", rc, mitosis_last_error(ctx));
    status = 1;
  }

  free(out);
  mitosis_free_ctx(ctx);
  free(source);
  return status;
}
