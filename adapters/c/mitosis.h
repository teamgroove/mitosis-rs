/*
 * mitosis.h — C-Adapter fuer die WebAssembly-Component
 * `mitosis:compiler/compile` (wasm32-wasip2).
 *
 * Alle Funktionen sind pro Kontext single-threaded. Ein Kontext haelt Engine,
 * Store, Instanz und die beiden exportierten Funktionen der eingebetteten
 * Component. Strings sind UTF-8 und nul-terminiert.
 */
#ifndef MITOSIS_H
#define MITOSIS_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct mitosis_ctx mitosis_ctx;

/* Rueckgabecodes */
#define MITOSIS_OK                    0
#define MITOSIS_ERR_BUFFER_TOO_SMALL  1
#define MITOSIS_ERR_COMPILE           2  /* Component lieferte Err(string) */
#define MITOSIS_ERR_WASMTIME          3  /* Laufzeit-/Trap-Fehler */
#define MITOSIS_ERR_INVALID           4  /* NULL-Argument o. ae. */

/* Laedt die eingebettete Component und instanziiert sie. NULL bei Fehler. */
mitosis_ctx *mitosis_new(void);

/* Gibt Kontext und alle Wasmtime-Ressourcen frei. */
void mitosis_free_ctx(mitosis_ctx *ctx);

/*
 * Kompiliert `source` fuer `target` (z. B. "svelte", "react").
 * `path` ist der logische Dateiname (z. B. "counter.lite.tsx").
 * Schreibt den erzeugten Code nul-terminiert nach `out`.
 * Rueckgabe: 0 = ok, sonst Fehlercode; Details via mitosis_last_error().
 */
int mitosis_compile(mitosis_ctx *ctx, const char *source, const char *target,
                    const char *path, char *out, size_t out_len);

/* Schreibt die unterstuetzten Ziele kommagetrennt nach `out`. */
int mitosis_targets(mitosis_ctx *ctx, char *out, size_t out_len);

/* Wie mitosis_compile, aber liefert die IR als JSON. */
int mitosis_emit_ir(mitosis_ctx *ctx, const char *source, char *out,
                    size_t out_len);

/*
 * Kompiliert ein Projekt aus `count` Dateien fuer `target`.
 * `paths[i]` ist der logische Dateiname (z. B. "App.lite.tsx"), `sources[i]`
 * der zugehoerige Quelltext; `entry` muss in `paths` enthalten sein.
 * Schreibt die Ausgabedateien als JSON-Objekt nach `out`:
 *   {"<ausgabepfad>": "<quelltext>", ...}
 * also eine Abbildung von Ausgabedateiname (z. B. "App.jsx") auf den
 * erzeugten Code; alle Zeichenketten sind JSON-escaped und nul-terminiert.
 * Rueckgabe: 0 = ok, sonst Fehlercode; Details via mitosis_last_error().
 */
int mitosis_compile_project(mitosis_ctx *ctx, const char **paths,
                            const char **sources, size_t count,
                            const char *entry, const char *target, char *out,
                            size_t out_len);

/* Letzter Fehlertext des Kontexts (immer nul-terminiert, nie NULL). */
const char *mitosis_last_error(mitosis_ctx *ctx);

#ifdef __cplusplus
}
#endif

#endif /* MITOSIS_H */
