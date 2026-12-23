#include "mitosis.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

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

int main(void) {
  size_t src_len = 0;
  char *src = read_file("../../testdata/components/counter.lite.tsx", &src_len);
  if (!src) {
    fprintf(stderr, "Testdaten nicht gefunden (counter.lite.tsx)\n");
    return 1;
  }
  char out[65536];
  char errbuf[4096];

  mitosis_ctx *ctx = mitosis_new();
  if (!ctx) {
    fprintf(stderr, "mitosis_new fehlgeschlagen\n");
    free(src);
    return 1;
  }

  /* 1) targets() -> 21 Ziele */
  if (mitosis_targets(ctx, out, sizeof(out)) != MITOSIS_OK) {
    fprintf(stderr, "targets fehlgeschlagen: %s\n", mitosis_last_error(ctx));
    return 1;
  }
  int ntargets = count_commas(out);
  printf("targets(%d): %s\n", ntargets, out);
  if (ntargets != 21) {
    fprintf(stderr, "erwartet 21 Ziele, bekam %d\n", ntargets);
    return 1;
  }

  /* 2) compile(counter.lite.tsx, "svelte") -> svelte-typisches Markup */
  if (mitosis_compile(ctx, src, "svelte", "counter.lite.tsx", out,
                      sizeof(out)) != MITOSIS_OK) {
    fprintf(stderr, "compile(svelte) fehlgeschlagen: %s\n",
            mitosis_last_error(ctx));
    return 1;
  }
  printf("--- svelte (erste Zeilen) ---\n");
  int lines = 0;
  for (char *p = out; *p && lines < 6; p++) {
    putchar(*p);
    if (*p == '\n') lines++;
  }
  if (strstr(out, "<script") == NULL && strstr(out, "<button") == NULL) {
    fprintf(stderr, "svelte-Ausgabe sieht nicht nach svelte aus\n");
    return 1;
  }
  if (out[0] == '\n' || out[0] == '\0') {
    fprintf(stderr, "svelte-Ausgabe leer\n");
    return 1;
  }

  /* 3) compile(src, "gibtsnicht") -> Fehlertext, kein Absturz */
  int rc = mitosis_compile(ctx, src, "gibtsnicht", "counter.lite.tsx", out,
                           sizeof(out));
  if (rc == MITOSIS_OK) {
    fprintf(stderr, "compile(gibtsnicht) haette fehlschlagen muessen\n");
    return 1;
  }
  snprintf(errbuf, sizeof(errbuf), "%s", mitosis_last_error(ctx));
  printf("--- fehler (rc=%d) ---\n%s\n", rc, errbuf);
  if (errbuf[0] == '\0') {
    fprintf(stderr, "kein Fehlertext fuer unbekanntes Ziel\n");
    return 1;
  }

  /* 4) compile(counter.lite.tsx, "react") -> enthaelt export default function */
  if (mitosis_compile(ctx, src, "react", "counter.lite.tsx", out,
                      sizeof(out)) != MITOSIS_OK) {
    fprintf(stderr, "compile(react) fehlgeschlagen: %s\n",
            mitosis_last_error(ctx));
    return 1;
  }
  printf("--- react (erste Zeilen) ---\n");
  lines = 0;
  for (char *p = out; *p && lines < 6; p++) {
    putchar(*p);
    if (*p == '\n') lines++;
  }
  /* Die Component/der React-Generator liefert `function Counter(...)` plus
   * `export default Counter;` (nicht die Einzeiler-Form `export default function`). */
  if (strstr(out, "export default") == NULL || strstr(out, "function ") == NULL) {
    fprintf(stderr, "react-Ausgabe enthaelt kein `export default`/`function`\n");
    return 1;
  }

  mitosis_free_ctx(ctx);
  free(src);
  printf("OK: alle Adapter-Tests bestanden\n");
  return 0;
}
