#include "mitosis.h"

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wasmtime.h>
#include <wasi.h>

/* Von build.sh aus der Component-WASM erzeugt (ld -r -b binary). */
extern const unsigned char _binary_component_wasm_start[];
extern const unsigned char _binary_component_wasm_end[];

struct mitosis_ctx {
  wasm_engine_t *engine;
  wasmtime_store_t *store;
  wasmtime_context_t *context;
  wasmtime_component_t *component;
  wasmtime_component_linker_t *linker;
  wasmtime_component_instance_t instance;
  wasmtime_component_func_t func_compile;
  wasmtime_component_func_t func_targets;
  wasmtime_component_func_t func_emit_ir;
  wasmtime_component_func_t func_compile_project;
  char last_error[2048];
};

static void set_error(mitosis_ctx *ctx, const char *msg) {
  if (!ctx) return;
  if (!msg) msg = "";
  snprintf(ctx->last_error, sizeof(ctx->last_error), "%s", msg);
}

static void set_wasmtime_error(mitosis_ctx *ctx, const char *what,
                               wasmtime_error_t *err) {
  wasm_name_t msg;
  wasm_name_new_empty(&msg);
  if (err) {
    wasmtime_error_message(err, &msg);
    wasmtime_error_delete(err);
  }
  if (!ctx) {
    wasm_name_delete(&msg);
    return;
  }
  if (msg.size > 0) {
    snprintf(ctx->last_error, sizeof(ctx->last_error), "%s: %.*s", what,
             (int)msg.size, msg.data);
  } else {
    snprintf(ctx->last_error, sizeof(ctx->last_error), "%s", what);
  }
  wasm_name_delete(&msg);
}

static void val_delete_result(wasmtime_component_val_t *val) {
  wasmtime_component_val_delete(val);
}

static void val_make_string(wasmtime_component_val_t *val, const char *s) {
  memset(val, 0, sizeof(*val));
  val->kind = WASMTIME_COMPONENT_STRING;
  wasm_name_new_from_string(&val->of.string, s ? s : "");
}

static int copy_result_string(mitosis_ctx *ctx, const wasm_name_t *s,
                              char *out, size_t out_len) {
  if (!out) {
    set_error(ctx, "Ausgabepuffer ist NULL");
    return MITOSIS_ERR_INVALID;
  }
  if (s->size + 1 > out_len) {
    snprintf(ctx->last_error, sizeof(ctx->last_error),
             "Ausgabepuffer zu klein: benoetigt %zu Bytes, vorhanden %zu",
             s->size + 1, out_len);
    return MITOSIS_ERR_BUFFER_TOO_SMALL;
  }
  if (s->size > 0) memcpy(out, s->data, s->size);
  out[s->size] = '\0';
  return MITOSIS_OK;
}

static int handle_result_variant(mitosis_ctx *ctx,
                                 wasmtime_component_val_t *res,
                                 char *out, size_t out_len) {
  if (res->kind != WASMTIME_COMPONENT_RESULT) {
    set_error(ctx, "Component lieferte keinen result-Wert");
    return MITOSIS_ERR_WASMTIME;
  }
  wasmtime_component_val_t *payload = res->of.result.val;
  if (!payload) {
    set_error(ctx, "result-Wert ohne Payload");
    return MITOSIS_ERR_WASMTIME;
  }
  if (payload->kind != WASMTIME_COMPONENT_STRING) {
    set_error(ctx, "result-Wert ist kein String");
    return MITOSIS_ERR_WASMTIME;
  }
  if (res->of.result.is_ok) {
    return copy_result_string(ctx, &payload->of.string, out, out_len);
  }
  /* Err(string): Text in last_error, Code COMPILE. */
  int n = (int)payload->of.string.size;
  if (n < 0) n = 0;
  if ((size_t)n >= sizeof(ctx->last_error)) n = (int)sizeof(ctx->last_error) - 1;
  if (n > 0) memcpy(ctx->last_error, payload->of.string.data, (size_t)n);
  ctx->last_error[n] = '\0';
  return MITOSIS_ERR_COMPILE;
}

static size_t json_escaped_len(const unsigned char *s, size_t n) {
  size_t len = 0;
  for (size_t i = 0; i < n; i++) {
    unsigned char c = s[i];
    switch (c) {
      case '"':
      case '\\':
      case '\b':
      case '\f':
      case '\n':
      case '\r':
      case '\t':
        len += 2;
        break;
      default:
        len += (c < 0x20) ? 6 : 1;
        break;
    }
  }
  return len;
}

static void json_write_escaped(char **p, const unsigned char *s, size_t n) {
  static const char hex[] = "0123456789abcdef";
  for (size_t i = 0; i < n; i++) {
    unsigned char c = s[i];
    switch (c) {
      case '"':
        *(*p)++ = '\\';
        *(*p)++ = '"';
        break;
      case '\\':
        *(*p)++ = '\\';
        *(*p)++ = '\\';
        break;
      case '\b':
        *(*p)++ = '\\';
        *(*p)++ = 'b';
        break;
      case '\f':
        *(*p)++ = '\\';
        *(*p)++ = 'f';
        break;
      case '\n':
        *(*p)++ = '\\';
        *(*p)++ = 'n';
        break;
      case '\r':
        *(*p)++ = '\\';
        *(*p)++ = 'r';
        break;
      case '\t':
        *(*p)++ = '\\';
        *(*p)++ = 't';
        break;
      default:
        if (c < 0x20) {
          *(*p)++ = '\\';
          *(*p)++ = 'u';
          *(*p)++ = '0';
          *(*p)++ = '0';
          *(*p)++ = hex[(c >> 4) & 0xf];
          *(*p)++ = hex[c & 0xf];
        } else {
          *(*p)++ = (char)c;
        }
        break;
    }
  }
}

static int handle_project_result(mitosis_ctx *ctx,
                                 wasmtime_component_val_t *res, char *out,
                                 size_t out_len) {
  if (res->kind != WASMTIME_COMPONENT_RESULT) {
    set_error(ctx, "Component lieferte keinen result-Wert");
    return MITOSIS_ERR_WASMTIME;
  }
  wasmtime_component_val_t *payload = res->of.result.val;
  if (!payload) {
    set_error(ctx, "result-Wert ohne Payload");
    return MITOSIS_ERR_WASMTIME;
  }
  if (!res->of.result.is_ok) {
    if (payload->kind != WASMTIME_COMPONENT_STRING) {
      set_error(ctx, "Err-Payload ist kein String");
      return MITOSIS_ERR_WASMTIME;
    }
    int n = (int)payload->of.string.size;
    if (n < 0) n = 0;
    if ((size_t)n >= sizeof(ctx->last_error))
      n = (int)sizeof(ctx->last_error) - 1;
    if (n > 0) memcpy(ctx->last_error, payload->of.string.data, (size_t)n);
    ctx->last_error[n] = '\0';
    return MITOSIS_ERR_COMPILE;
  }
  if (!out) {
    set_error(ctx, "Ausgabepuffer ist NULL");
    return MITOSIS_ERR_INVALID;
  }
  if (payload->kind != WASMTIME_COMPONENT_LIST) {
    set_error(ctx, "compile-project lieferte keine Liste");
    return MITOSIS_ERR_WASMTIME;
  }
  size_t needed = 3; /* '{' + '}' + NUL */
  for (size_t i = 0; i < payload->of.list.size; i++) {
    wasmtime_component_val_t *item = &payload->of.list.data[i];
    if (item->kind != WASMTIME_COMPONENT_TUPLE || item->of.tuple.size != 2 ||
        item->of.tuple.data[0].kind != WASMTIME_COMPONENT_STRING ||
        item->of.tuple.data[1].kind != WASMTIME_COMPONENT_STRING) {
      set_error(ctx, "compile-project-Eintrag ist kein tuple<string,string>");
      return MITOSIS_ERR_WASMTIME;
    }
    if (i) needed += 1; /* ',' */
    needed += 2 + json_escaped_len(
                       (const unsigned char *)item->of.tuple.data[0].of.string.data,
                       item->of.tuple.data[0].of.string.size);
    needed += 1 + 2 + json_escaped_len(
                       (const unsigned char *)item->of.tuple.data[1].of.string.data,
                       item->of.tuple.data[1].of.string.size);
  }
  if (needed > out_len) {
    snprintf(ctx->last_error, sizeof(ctx->last_error),
             "Ausgabepuffer zu klein: benoetigt %zu Bytes, vorhanden %zu",
             needed, out_len);
    return MITOSIS_ERR_BUFFER_TOO_SMALL;
  }
  char *p = out;
  *p++ = '{';
  for (size_t i = 0; i < payload->of.list.size; i++) {
    wasmtime_component_val_t *item = &payload->of.list.data[i];
    if (i) *p++ = ',';
    *p++ = '"';
    json_write_escaped(&p,
                       (const unsigned char *)item->of.tuple.data[0].of.string.data,
                       item->of.tuple.data[0].of.string.size);
    *p++ = '"';
    *p++ = ':';
    *p++ = '"';
    json_write_escaped(&p,
                       (const unsigned char *)item->of.tuple.data[1].of.string.data,
                       item->of.tuple.data[1].of.string.size);
    *p++ = '"';
  }
  *p++ = '}';
  *p = '\0';
  return MITOSIS_OK;
}

mitosis_ctx *mitosis_new(void) {
  mitosis_ctx *ctx = calloc(1, sizeof(*ctx));
  if (!ctx) return NULL;
  set_error(ctx, "");
  const size_t wasm_len =
      (size_t)(_binary_component_wasm_end - _binary_component_wasm_start);

  ctx->engine = wasm_engine_new();
  if (!ctx->engine) {
    set_error(ctx, "wasm_engine_new fehlgeschlagen");
    goto fail;
  }
  wasmtime_error_t *err = wasmtime_component_new(
      ctx->engine, _binary_component_wasm_start, wasm_len, &ctx->component);
  if (err) {
    set_wasmtime_error(ctx, "Component konnte nicht geladen werden", err);
    goto fail;
  }
  ctx->store = wasmtime_store_new(ctx->engine, NULL, NULL);
  if (!ctx->store) {
    set_error(ctx, "wasmtime_store_new fehlgeschlagen");
    goto fail;
  }
  ctx->context = wasmtime_store_context(ctx->store);
  wasi_config_t *wasi = wasi_config_new();
  if (!wasi) {
    set_error(ctx, "wasi_config_new fehlgeschlagen");
    goto fail;
  }
  err = wasmtime_context_set_wasi(ctx->context, wasi);
  if (err) {
    set_wasmtime_error(ctx, "WASI-Konfiguration fehlgeschlagen", err);
    goto fail;
  }
  ctx->linker = wasmtime_component_linker_new(ctx->engine);
  if (!ctx->linker) {
    set_error(ctx, "wasmtime_component_linker_new fehlgeschlagen");
    goto fail;
  }
  err = wasmtime_component_linker_add_wasip2(ctx->linker);
  if (err) {
    set_wasmtime_error(ctx, "WASI-p2-Linker fehlgeschlagen", err);
    goto fail;
  }
  err = wasmtime_component_linker_instantiate(ctx->linker, ctx->context,
                                              ctx->component, &ctx->instance);
  if (err) {
    set_wasmtime_error(ctx, "Component-Instanziierung fehlgeschlagen", err);
    goto fail;
  }

  /* Export-Struktur: Instanz `mitosis:compiler/compile` mit den Funktionen. */
  const char *iface = "mitosis:compiler/compile";
  wasmtime_component_export_index_t *iidx =
      wasmtime_component_get_export_index(ctx->component, NULL, iface,
                                          strlen(iface));
  if (!iidx) {
    set_error(ctx, "Export `mitosis:compiler/compile` nicht gefunden");
    goto fail;
  }
  struct {
    const char *name;
    wasmtime_component_func_t *slot;
  } funcs[] = {
      {"compile", &ctx->func_compile},
      {"targets", &ctx->func_targets},
      {"emit-ir", &ctx->func_emit_ir},
      {"compile-project", &ctx->func_compile_project},
  };
  for (size_t i = 0; i < sizeof(funcs) / sizeof(funcs[0]); i++) {
    wasmtime_component_export_index_t *fidx =
        wasmtime_component_instance_get_export_index(
            &ctx->instance, ctx->context, iidx, funcs[i].name,
            strlen(funcs[i].name));
    if (!fidx) {
      char msg[256];
      snprintf(msg, sizeof(msg), "Export `%s` nicht gefunden", funcs[i].name);
      set_error(ctx, msg);
      wasmtime_component_export_index_delete(iidx);
      goto fail;
    }
    bool found = wasmtime_component_instance_get_func(
        &ctx->instance, ctx->context, fidx, funcs[i].slot);
    wasmtime_component_export_index_delete(fidx);
    if (!found) {
      char msg[256];
      snprintf(msg, sizeof(msg), "Export `%s` ist keine Funktion",
               funcs[i].name);
      set_error(ctx, msg);
      wasmtime_component_export_index_delete(iidx);
      goto fail;
    }
  }
  wasmtime_component_export_index_delete(iidx);
  return ctx;

fail:
  mitosis_free_ctx(ctx);
  return NULL;
}

void mitosis_free_ctx(mitosis_ctx *ctx) {
  if (!ctx) return;
  if (ctx->linker) wasmtime_component_linker_delete(ctx->linker);
  if (ctx->store) wasmtime_store_delete(ctx->store);
  if (ctx->component) wasmtime_component_delete(ctx->component);
  if (ctx->engine) wasm_engine_delete(ctx->engine);
  free(ctx);
}

const char *mitosis_last_error(mitosis_ctx *ctx) {
  return ctx ? ctx->last_error : "kein Kontext";
}

int mitosis_compile(mitosis_ctx *ctx, const char *source, const char *target,
                    const char *path, char *out, size_t out_len) {
  if (!ctx) return MITOSIS_ERR_INVALID;
  if (!source || !target || !path) {
    set_error(ctx, "source/target/path darf nicht NULL sein");
    return MITOSIS_ERR_INVALID;
  }
  set_error(ctx, "");
  /* WIT-Signatur: compile(source: string, path: string, target: string) */
  wasmtime_component_val_t args[3];
  wasmtime_component_val_t res;
  memset(&res, 0, sizeof(res));
  res.kind = WASMTIME_COMPONENT_BOOL;
  val_make_string(&args[0], source);
  val_make_string(&args[1], path);
  val_make_string(&args[2], target);
  wasmtime_error_t *err = wasmtime_component_func_call(
      &ctx->func_compile, ctx->context, args, 3, &res, 1);
  for (int i = 0; i < 3; i++) val_delete_result(&args[i]);
  if (err) {
    set_wasmtime_error(ctx, "compile-Aufruf fehlgeschlagen", err);
    return MITOSIS_ERR_WASMTIME;
  }
  int rc = handle_result_variant(ctx, &res, out, out_len);
  val_delete_result(&res);
  return rc;
}

int mitosis_emit_ir(mitosis_ctx *ctx, const char *source, char *out,
                    size_t out_len) {
  if (!ctx) return MITOSIS_ERR_INVALID;
  if (!source) {
    set_error(ctx, "source darf nicht NULL sein");
    return MITOSIS_ERR_INVALID;
  }
  set_error(ctx, "");
  wasmtime_component_val_t arg;
  wasmtime_component_val_t res;
  memset(&res, 0, sizeof(res));
  res.kind = WASMTIME_COMPONENT_BOOL;
  val_make_string(&arg, source);
  wasmtime_error_t *err = wasmtime_component_func_call(
      &ctx->func_emit_ir, ctx->context, &arg, 1, &res, 1);
  val_delete_result(&arg);
  if (err) {
    set_wasmtime_error(ctx, "emit-ir-Aufruf fehlgeschlagen", err);
    return MITOSIS_ERR_WASMTIME;
  }
  int rc = handle_result_variant(ctx, &res, out, out_len);
  val_delete_result(&res);
  return rc;
}

int mitosis_compile_project(mitosis_ctx *ctx, const char **paths,
                            const char **sources, size_t count,
                            const char *entry, const char *target, char *out,
                            size_t out_len) {
  if (!ctx) return MITOSIS_ERR_INVALID;
  if (!paths || !sources || !entry || !target) {
    set_error(ctx, "paths/sources/entry/target darf nicht NULL sein");
    return MITOSIS_ERR_INVALID;
  }
  if (!out) {
    set_error(ctx, "Ausgabepuffer ist NULL");
    return MITOSIS_ERR_INVALID;
  }
  for (size_t i = 0; i < count; i++) {
    if (!paths[i] || !sources[i]) {
      set_error(ctx, "paths[i]/sources[i] darf nicht NULL sein");
      return MITOSIS_ERR_INVALID;
    }
  }
  set_error(ctx, "");
  /* WIT-Signatur:
   * compile-project(files: list<tuple<string,string>>, entry: string,
   *                 target: string) -> result<list<tuple<string,string>>, string>
   */
  wasmtime_component_val_t args[3];
  memset(args, 0, sizeof(args));
  args[0].kind = WASMTIME_COMPONENT_LIST;
  wasmtime_component_vallist_new_uninit(&args[0].of.list, count);
  for (size_t i = 0; i < count; i++) {
    wasmtime_component_val_t *item = &args[0].of.list.data[i];
    memset(item, 0, sizeof(*item));
    item->kind = WASMTIME_COMPONENT_TUPLE;
    wasmtime_component_valtuple_new_uninit(&item->of.tuple, 2);
    val_make_string(&item->of.tuple.data[0], paths[i]);
    val_make_string(&item->of.tuple.data[1], sources[i]);
  }
  val_make_string(&args[1], entry);
  val_make_string(&args[2], target);

  wasmtime_component_val_t res;
  memset(&res, 0, sizeof(res));
  res.kind = WASMTIME_COMPONENT_BOOL;
  wasmtime_error_t *err = wasmtime_component_func_call(
      &ctx->func_compile_project, ctx->context, args, 3, &res, 1);
  for (int i = 0; i < 3; i++) val_delete_result(&args[i]);
  if (err) {
    set_wasmtime_error(ctx, "compile-project-Aufruf fehlgeschlagen", err);
    return MITOSIS_ERR_WASMTIME;
  }
  int rc = handle_project_result(ctx, &res, out, out_len);
  val_delete_result(&res);
  return rc;
}

int mitosis_targets(mitosis_ctx *ctx, char *out, size_t out_len) {
  if (!ctx) return MITOSIS_ERR_INVALID;
  if (!out) {
    set_error(ctx, "Ausgabepuffer ist NULL");
    return MITOSIS_ERR_INVALID;
  }
  set_error(ctx, "");
  wasmtime_component_val_t res;
  memset(&res, 0, sizeof(res));
  res.kind = WASMTIME_COMPONENT_BOOL;
  wasmtime_error_t *err = wasmtime_component_func_call(
      &ctx->func_targets, ctx->context, NULL, 0, &res, 1);
  if (err) {
    set_wasmtime_error(ctx, "targets-Aufruf fehlgeschlagen", err);
    return MITOSIS_ERR_WASMTIME;
  }
  if (res.kind != WASMTIME_COMPONENT_LIST) {
    set_error(ctx, "targets lieferte keine Liste");
    val_delete_result(&res);
    return MITOSIS_ERR_WASMTIME;
  }
  size_t total = 0;
  for (size_t i = 0; i < res.of.list.size; i++) {
    wasmtime_component_val_t *it = &res.of.list.data[i];
    if (it->kind != WASMTIME_COMPONENT_STRING) {
      set_error(ctx, "targets-Liste enthaelt keinen String");
      val_delete_result(&res);
      return MITOSIS_ERR_WASMTIME;
    }
    total += it->of.string.size + (i ? 1 : 0);
  }
  if (total + 1 > out_len) {
    snprintf(ctx->last_error, sizeof(ctx->last_error),
             "Ausgabepuffer zu klein: benoetigt %zu Bytes, vorhanden %zu",
             total + 1, out_len);
    val_delete_result(&res);
    return MITOSIS_ERR_BUFFER_TOO_SMALL;
  }
  size_t pos = 0;
  for (size_t i = 0; i < res.of.list.size; i++) {
    wasmtime_component_val_t *it = &res.of.list.data[i];
    if (i) out[pos++] = ',';
    if (it->of.string.size > 0) {
      memcpy(out + pos, it->of.string.data, it->of.string.size);
      pos += it->of.string.size;
    }
  }
  out[pos] = '\0';
  val_delete_result(&res);
  return MITOSIS_OK;
}
