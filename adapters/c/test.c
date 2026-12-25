#include "mitosis.h"

#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define OUT_CAP (1024 * 1024)
static char out[OUT_CAP];

static char *read_file(const char *path, size_t *len_out) {
  FILE *f = fopen(path, "rb");
  if (!f) return NULL;
  fseek(f, 0, SEEK_END);
  long n = ftell(f);
  fseek(f, 0, SEEK_SET);
  if (n < 0) { fclose(f); return NULL; }
  char *buf = malloc((size_t)n + 1);
  if (!buf) { fclose(f); return NULL; }
  size_t got = fread(buf, 1, (size_t)n, f);
  fclose(f);
  buf[got] = '\0';
  if (len_out) *len_out = got;
  return buf;
}

static int count_commas(const char *s) {
  int n = 0;
  /* kommagetrennte Ziele, leer = 0 */
  if (!*s) return 0;
  n = 1;
  for (; *s; s++) if (*s == ',') n++;
  return n;
}

static int has_target(const char *list, const char *name) {
  size_t nlen = strlen(name);
  const char *p = list;
  while (*p) {
    const char *comma = strchr(p, ',');
    size_t len = comma ? (size_t)(comma - p) : strlen(p);
    if (len == nlen && memcmp(p, name, nlen) == 0) return 1;
    if (!comma) break;
    p = comma + 1;
  }
  return 0;
}

/* --- minimaler JSON-Parser fuer t6/t7 ------------------------------------ */

static void jskip(const char **p) {
  while (**p == ' ' || **p == '\t' || **p == '\n' || **p == '\r') (*p)++;
}

static int jstring(const char **p, char *outbuf, size_t out_len) {
  if (**p != '"') return 0;
  (*p)++;
  size_t n = 0;
  while (**p && **p != '"') {
    unsigned char c = (unsigned char)**p;
    if (c < 0x20) return 0;
    if (c == '\\') {
      (*p)++;
      char e = **p;
      if (!e) return 0;
      char decoded;
      switch (e) {
        case '"': decoded = '"'; break;
        case '\\': decoded = '\\'; break;
        case '/': decoded = '/'; break;
        case 'b': decoded = '\b'; break;
        case 'f': decoded = '\f'; break;
        case 'n': decoded = '\n'; break;
        case 'r': decoded = '\r'; break;
        case 't': decoded = '\t'; break;
        case 'u': {
          unsigned int v = 0;
          for (int i = 0; i < 4; i++) {
            char h = (*p)[1 + i];
            if (!isxdigit((unsigned char)h)) return 0;
            v <<= 4;
            if (h >= '0' && h <= '9') v |= (unsigned)(h - '0');
            else if (h >= 'a' && h <= 'f') v |= (unsigned)(h - 'a' + 10);
            else v |= (unsigned)(h - 'A' + 10);
          }
          (*p) += 4;
          if (v > 0x7f) return 0; /* Fixture/IR braucht nur ASCII. */
          decoded = (char)v;
          break;
        }
        default: return 0;
      }
      (*p)++;
      if (outbuf && n + 1 < out_len) outbuf[n] = decoded;
      n++;
      continue;
    }
    if (outbuf && n + 1 < out_len) outbuf[n] = (char)c;
    n++;
    (*p)++;
  }
  if (**p != '"') return 0;
  (*p)++;
  if (outbuf) {
    if (n >= out_len) n = out_len ? out_len - 1 : 0;
    if (out_len) outbuf[n] = '\0';
  }
  return 1;
}

static int jvalue(const char **p, int depth);

static int jnumber(const char **p) {
  if (**p == '-') (*p)++;
  if (!isdigit((unsigned char)**p)) return 0;
  if (**p == '0') (*p)++;
  else while (isdigit((unsigned char)**p)) (*p)++;
  if (**p == '.') {
    (*p)++;
    if (!isdigit((unsigned char)**p)) return 0;
    while (isdigit((unsigned char)**p)) (*p)++;
  }
  if (**p == 'e' || **p == 'E') {
    (*p)++;
    if (**p == '+' || **p == '-') (*p)++;
    if (!isdigit((unsigned char)**p)) return 0;
    while (isdigit((unsigned char)**p)) (*p)++;
  }
  return 1;
}

static int jarray(const char **p, int depth) {
  if (depth > 200 || **p != '[') return 0;
  (*p)++;
  jskip(p);
  if (**p == ']') { (*p)++; return 1; }
  for (;;) {
    jskip(p);
    if (!jvalue(p, depth + 1)) return 0;
    jskip(p);
    if (**p == ',') { (*p)++; continue; }
    if (**p == ']') { (*p)++; return 1; }
    return 0;
  }
}

static int jobject(const char **p, int depth) {
  if (depth > 200 || **p != '{') return 0;
  (*p)++;
  jskip(p);
  if (**p == '}') { (*p)++; return 1; }
  for (;;) {
    jskip(p);
    if (!jstring(p, NULL, 0)) return 0;
    jskip(p);
    if (**p != ':') return 0;
    (*p)++;
    jskip(p);
    if (!jvalue(p, depth + 1)) return 0;
    jskip(p);
    if (**p == ',') { (*p)++; continue; }
    if (**p == '}') { (*p)++; return 1; }
    return 0;
  }
}

static int jvalue(const char **p, int depth) {
  jskip(p);
  if (**p == '"') return jstring(p, NULL, 0);
  if (**p == '{') return jobject(p, depth);
  if (**p == '[') return jarray(p, depth);
  if (strncmp(*p, "true", 4) == 0) { *p += 4; return 1; }
  if (strncmp(*p, "false", 5) == 0) { *p += 5; return 1; }
  if (strncmp(*p, "null", 4) == 0) { *p += 4; return 1; }
  return jnumber(p);
}

/*
 * Validiert `json` vollstaendig und liefert (falls gesetzt) den String-Wert
 * des Top-Level-Schluessels `want_key` in `out`. Gibt 1 bei gueltigem JSON.
 */
static int json_parse_object_get(const char *json, const char *want_key,
                                 char *out, size_t out_len, int *found) {
  if (found) *found = 0;
  const char *p = json;
  jskip(&p);
  if (*p != '{') return 0;
  p++;
  jskip(&p);
  if (*p == '}') {
    p++;
    jskip(&p);
    return *p == '\0';
  }
  for (;;) {
    char key[512];
    jskip(&p);
    if (!jstring(&p, key, sizeof(key))) return 0;
    jskip(&p);
    if (*p != ':') return 0;
    p++;
    jskip(&p);
    if (want_key && strcmp(key, want_key) == 0) {
      if (!jstring(&p, out, out_len)) return 0;
      if (found) *found = 1;
    } else if (!jvalue(&p, 0)) {
      return 0;
    }
    jskip(&p);
    if (*p == ',') { p++; continue; }
    if (*p == '}') { p++; break; }
    return 0;
  }
  jskip(&p);
  return *p == '\0';
}

static char *replace_all(const char *src, const char *from, const char *to) {
  size_t slen = strlen(src), flen = strlen(from), tlen = strlen(to);
  size_t count = 0;
  const char *p = src;
  while (flen && (p = strstr(p, from)) != NULL) { count++; p += flen; }
  size_t rlen = slen + count * (tlen - flen) + 1;
  char *res = malloc(rlen);
  if (!res) return NULL;
  char *q = res;
  p = src;
  for (;;) {
    const char *hit = flen ? strstr(p, from) : NULL;
    if (!hit) {
      strcpy(q, p);
      break;
    }
    size_t chunk = (size_t)(hit - p);
    memcpy(q, p, chunk);
    q += chunk;
    memcpy(q, to, tlen);
    q += tlen;
    p = hit + flen;
  }
  return res;
}

/* --- Testfaelle ---------------------------------------------------------- */

static int test_t1_targets(mitosis_ctx *ctx, const char *src, char *reason,
                           size_t rlen) {
  (void)src;
  int rc = mitosis_targets(ctx, out, sizeof(out));
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    snprintf(reason, rlen, "targets: MITOSIS_ERR_BUFFER_TOO_SMALL: %s",
             mitosis_last_error(ctx));
    return 0;
  }
  if (rc != MITOSIS_OK) {
    snprintf(reason, rlen, "targets failed (rc=%d): %s", rc,
             mitosis_last_error(ctx));
    return 0;
  }
  int n = count_commas(out);
  if (n != 21) {
    snprintf(reason, rlen, "expected 21 targets, got %d", n);
    return 0;
  }
  const char *required[] = {"react", "svelte", "webcomponent"};
  for (size_t i = 0; i < sizeof(required) / sizeof(required[0]); i++) {
    if (!has_target(out, required[i])) {
      snprintf(reason, rlen, "missing target %s", required[i]);
      return 0;
    }
  }
  return 1;
}

static int test_t2_compile_react(mitosis_ctx *ctx, const char *src,
                                 char *reason, size_t rlen) {
  int rc = mitosis_compile(ctx, src, "react", "counter.lite.tsx", out,
                           sizeof(out));
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    snprintf(reason, rlen, "compile react: MITOSIS_ERR_BUFFER_TOO_SMALL: %s",
             mitosis_last_error(ctx));
    return 0;
  }
  if (rc != MITOSIS_OK) {
    snprintf(reason, rlen, "compile react failed (rc=%d): %s", rc,
             mitosis_last_error(ctx));
    return 0;
  }
  if (strstr(out, "function Counter") == NULL) {
    snprintf(reason, rlen, "react output lacks `function Counter`");
    return 0;
  }
  if (strstr(out, "useState") == NULL) {
    snprintf(reason, rlen, "react output lacks `useState`");
    return 0;
  }
  return 1;
}

static int test_t3_compile_svelte(mitosis_ctx *ctx, const char *src,
                                  char *reason, size_t rlen) {
  int rc = mitosis_compile(ctx, src, "svelte", "counter.lite.tsx", out,
                           sizeof(out));
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    snprintf(reason, rlen, "compile svelte: MITOSIS_ERR_BUFFER_TOO_SMALL: %s",
             mitosis_last_error(ctx));
    return 0;
  }
  if (rc != MITOSIS_OK) {
    snprintf(reason, rlen, "compile svelte failed (rc=%d): %s", rc,
             mitosis_last_error(ctx));
    return 0;
  }
  if (strstr(out, "<script>") == NULL) {
    snprintf(reason, rlen, "svelte output lacks `<script>`");
    return 0;
  }
  if (strstr(out, "{#if count > 0}") == NULL) {
    snprintf(reason, rlen, "svelte output lacks `{#if count > 0}`");
    return 0;
  }
  return 1;
}

static int test_t4_compile_unknown_target(mitosis_ctx *ctx, const char *src,
                                          char *reason, size_t rlen) {
  int rc = mitosis_compile(ctx, src, "gibtsnicht", "counter.lite.tsx", out,
                           sizeof(out));
  if (rc == MITOSIS_OK) {
    snprintf(reason, rlen, "compile(gibtsnicht) succeeded unexpectedly");
    return 0;
  }
  const char *msg = mitosis_last_error(ctx);
  if (strstr(msg, "gibtsnicht") == NULL) {
    snprintf(reason, rlen, "error does not name the offending target: %s", msg);
    return 0;
  }
  return 1;
}

static int test_t5_compile_invalid_source(mitosis_ctx *ctx, const char *src,
                                          char *reason, size_t rlen) {
  (void)src;
  int rc = mitosis_compile(ctx, "export default function (", "react",
                           "counter.lite.tsx", out, sizeof(out));
  if (rc == MITOSIS_OK) {
    snprintf(reason, rlen, "compile(invalid source) succeeded unexpectedly");
    return 0;
  }
  const char *msg = mitosis_last_error(ctx);
  if (!msg || msg[0] == '\0') {
    snprintf(reason, rlen, "compile(invalid source): empty error message");
    return 0;
  }
  return 1;
}

static int test_t6_emit_ir(mitosis_ctx *ctx, const char *src, char *reason,
                           size_t rlen) {
  int rc = mitosis_emit_ir(ctx, src, out, sizeof(out));
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    snprintf(reason, rlen, "emit_ir: MITOSIS_ERR_BUFFER_TOO_SMALL: %s",
             mitosis_last_error(ctx));
    return 0;
  }
  if (rc != MITOSIS_OK) {
    snprintf(reason, rlen, "emit_ir failed (rc=%d): %s", rc,
             mitosis_last_error(ctx));
    return 0;
  }
  char typebuf[256], namebuf[256];
  int found_type = 0, found_name = 0;
  if (!json_parse_object_get(out, "@type", typebuf, sizeof(typebuf),
                             &found_type)) {
    snprintf(reason, rlen, "emit_ir output is not valid JSON");
    return 0;
  }
  if (!json_parse_object_get(out, "name", namebuf, sizeof(namebuf),
                             &found_name)) {
    snprintf(reason, rlen, "emit_ir output is not valid JSON");
    return 0;
  }
  if (!found_type ||
      strcmp(typebuf, "@builder.io/mitosis/component") != 0) {
    snprintf(reason, rlen, "@type mismatch: got `%s`",
             found_type ? typebuf : "<missing>");
    return 0;
  }
  if (!found_name || strcmp(namebuf, "Counter") != 0) {
    snprintf(reason, rlen, "name mismatch: got `%s`",
             found_name ? namebuf : "<missing>");
    return 0;
  }
  return 1;
}

static int test_t7_compile_project(mitosis_ctx *ctx, const char *src,
                                   char *reason, size_t rlen) {
  char *header_src = replace_all(src, "Counter", "Header");
  if (!header_src) {
    snprintf(reason, rlen, "out of memory building Header source");
    return 0;
  }
  const char *paths[2] = {"App.lite.tsx", "Header.lite.tsx"};
  const char *sources[2] = {src, header_src};
  int rc = mitosis_compile_project(ctx, paths, sources, 2, "App.lite.tsx",
                                   "react", out, sizeof(out));
  free(header_src);
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    snprintf(reason, rlen,
             "compile_project: MITOSIS_ERR_BUFFER_TOO_SMALL: %s",
             mitosis_last_error(ctx));
    return 0;
  }
  if (rc != MITOSIS_OK) {
    snprintf(reason, rlen, "compile_project failed (rc=%d): %s", rc,
             mitosis_last_error(ctx));
    return 0;
  }
  static char app_code[262144];
  static char header_code[262144];
  int found_app = 0, found_header = 0;
  if (!json_parse_object_get(out, "App.jsx", app_code, sizeof(app_code),
                             &found_app) ||
      !json_parse_object_get(out, "Header.jsx", header_code,
                             sizeof(header_code), &found_header)) {
    snprintf(reason, rlen, "compile_project output is not a valid JSON object");
    return 0;
  }
  if (!found_app) {
    snprintf(reason, rlen, "project output lacks key `App.jsx`");
    return 0;
  }
  if (!found_header) {
    snprintf(reason, rlen, "project output lacks key `Header.jsx`");
    return 0;
  }
  if (strstr(app_code, "function Counter") == NULL) {
    snprintf(reason, rlen, "App.jsx lacks `function Counter`");
    return 0;
  }
  if (strstr(header_code, "function Header") == NULL) {
    snprintf(reason, rlen, "Header.jsx lacks `function Header`");
    return 0;
  }
  return 1;
}

static int test_t8_compile_project_unknown_target(mitosis_ctx *ctx,
                                                  const char *src,
                                                  char *reason, size_t rlen) {
  const char *paths[1] = {"App.lite.tsx"};
  const char *sources[1] = {src};
  int rc = mitosis_compile_project(ctx, paths, sources, 1, "App.lite.tsx",
                                   "gibtsnicht", out, sizeof(out));
  if (rc == MITOSIS_OK) {
    snprintf(reason, rlen,
             "compile_project(gibtsnicht) succeeded unexpectedly");
    return 0;
  }
  const char *msg = mitosis_last_error(ctx);
  if (strstr(msg, "gibtsnicht") == NULL) {
    snprintf(reason, rlen, "error does not name the offending target: %s", msg);
    return 0;
  }
  return 1;
}


static void first_diff_hint(const char *expected, size_t elen,
                            const char *actual, size_t alen,
                            char *hint, size_t hlen) {
  size_t ep = 0, ap = 0;
  int line = 1;
  while (ep < elen || ap < alen) {
    size_t es = ep;
    while (ep < elen && expected[ep] != '\n') ep++;
    int e_nl = ep < elen;
    size_t e_len = ep - es;
    if (e_nl) ep++;
    size_t as = ap;
    while (ap < alen && actual[ap] != '\n') ap++;
    int a_nl = ap < alen;
    size_t a_len = ap - as;
    if (a_nl) ap++;
    if (e_len != a_len || memcmp(expected + es, actual + as, e_len) != 0) {
      int eshow = e_len > 120 ? 120 : (int)e_len;
      int ashow = a_len > 120 ? 120 : (int)a_len;
      snprintf(hint, hlen,
               "first differing line %d: expected `%.*s`, got `%.*s`",
               line, eshow, expected + es, ashow, actual + as);
      return;
    }
    if (e_nl != a_nl) {
      snprintf(hint, hlen,
               "first differing line %d: expected `%.*s`%s newline, got `%.*s`%s newline",
               line, e_len > 120 ? 120 : (int)e_len, expected + es,
               e_nl ? " with" : " without",
               a_len > 120 ? 120 : (int)a_len, actual + as,
               a_nl ? " with" : " without");
      return;
    }
    line++;
  }
  snprintf(hint, hlen, "bytes differ (expected %zu, got %zu)", elen, alen);
}

static int test_t9_all_targets_parity(mitosis_ctx *ctx, const char *src,
                                      char *reason, size_t rlen) {
  char targets_buf[4096];
  int rc = mitosis_targets(ctx, targets_buf, sizeof(targets_buf));
  if (rc != MITOSIS_OK) {
    snprintf(reason, rlen, "targets failed (rc=%d): %s", rc,
             mitosis_last_error(ctx));
    return 0;
  }
  int count = 0;
  const char *p = targets_buf;
  while (*p) {
    char target[128];
    const char *comma = strchr(p, ',');
    size_t len = comma ? (size_t)(comma - p) : strlen(p);
    if (len >= sizeof(target)) len = sizeof(target) - 1;
    memcpy(target, p, len);
    target[len] = '\0';
    count++;

    char golden_path[512];
    snprintf(golden_path, sizeof(golden_path),
             "../../testdata/golden/targets/counter/%s.txt", target);
    size_t glen = 0;
    char *golden = read_file(golden_path, &glen);
    if (!golden) {
      snprintf(reason, rlen, "target %s: missing golden %s", target,
               golden_path);
      return 0;
    }
    int crc = mitosis_compile(ctx, src, target, "counter.lite.tsx", out,
                              sizeof(out));
    if (crc != MITOSIS_OK) {
      snprintf(reason, rlen, "target %s: compile failed (rc=%d): %s", target,
               crc, mitosis_last_error(ctx));
      free(golden);
      return 0;
    }
    size_t olen = strlen(out);
    if (olen != glen || memcmp(out, golden, olen) != 0) {
      char hint[1024];
      first_diff_hint(golden, glen, out, olen, hint, sizeof(hint));
      snprintf(reason, rlen, "target %s: %s", target, hint);
      free(golden);
      return 0;
    }
    free(golden);
    if (!comma) break;
    p = comma + 1;
  }
  if (count != 21) {
    snprintf(reason, rlen, "expected 21 targets, got %d", count);
    return 0;
  }
  return 1;
}

typedef int (*case_fn)(mitosis_ctx *, const char *, char *, size_t);

int main(void) {
  size_t src_len = 0;
  char *src = read_file("../../testdata/components/counter.lite.tsx", &src_len);
  if (!src) {
    fprintf(stderr, "Testdaten nicht gefunden (counter.lite.tsx)\n");
    return 1;
  }
  (void)src_len;

  int passed = 0;
  int total = 9;
  char reason[4096];

  mitosis_ctx *ctx = mitosis_new();
  if (!ctx) {
    fprintf(stderr, "mitosis_new fehlgeschlagen: %s\n",
            mitosis_last_error(NULL));
    free(src);
    return 1;
  }

  struct {
    const char *id;
    case_fn fn;
  } cases[] = {
      {"t1", test_t1_targets},
      {"t2", test_t2_compile_react},
      {"t3", test_t3_compile_svelte},
      {"t4", test_t4_compile_unknown_target},
      {"t5", test_t5_compile_invalid_source},
      {"t6", test_t6_emit_ir},
      {"t7", test_t7_compile_project},
      {"t8", test_t8_compile_project_unknown_target},
      {"t9", test_t9_all_targets_parity},
  };

  for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); i++) {
    reason[0] = '\0';
    int ok = cases[i].fn(ctx, src, reason, sizeof(reason));
    if (ok) {
      printf("%s ok\n", cases[i].id);
      passed++;
    } else {
      if (reason[0] == '\0') snprintf(reason, sizeof(reason), "failed");
      printf("%s FAIL %s\n", cases[i].id, reason);
    }
  }

  mitosis_free_ctx(ctx);
  free(src);
  printf("adapter c: %d/%d\n", passed, total);
  return passed == total ? 0 : 1;
}
