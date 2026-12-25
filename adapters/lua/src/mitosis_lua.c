/*
 * mitosis_lua.c — Lua 5.4 binding for the mitosis C adapter.
 *
 * Lua 5.4 has no FFI, so this is a small C module exposing a `mitosis`
 * table with `mitosis.new()` returning a userdata context. All heavy
 * lifting (Wasm component hosting) lives in ../c/libmitosis.a.
 */
#define LUA_LIB
#include <lua.h>
#include <lauxlib.h>

#include "mitosis.h"

#include <stdlib.h>
#include <string.h>

#define MITOSIS_MT "mitosis.ctx"
#define BUF_START (256u * 1024u)

typedef struct {
  mitosis_ctx *ctx;
} lua_mitosis;

static lua_mitosis *check_ctx(lua_State *L, int idx) {
  lua_mitosis *ud = (lua_mitosis *)luaL_checkudata(L, idx, MITOSIS_MT);
  if (!ud->ctx) luaL_error(L, "mitosis context has been freed");
  return ud;
}

static char *xstrdup(const char *s) {
  size_t n = strlen(s) + 1;
  char *p = (char *)malloc(n);
  if (p) memcpy(p, s, n);
  return p;
}

static int l_gc(lua_State *L) {
  lua_mitosis *ud = (lua_mitosis *)luaL_checkudata(L, 1, MITOSIS_MT);
  if (ud->ctx) {
    mitosis_free_ctx(ud->ctx);
    ud->ctx = NULL;
  }
  return 0;
}

/* Push the result buffer as an explicit-length Lua string. */
static int push_result(lua_State *L, char *buf) {
  size_t len = strlen(buf);
  lua_pushlstring(L, buf, len);
  free(buf);
  return 1;
}

static int fail(lua_State *L, mitosis_ctx *ctx, char *buf) {
  free(buf);
  const char *msg = mitosis_last_error(ctx);
  if (!msg || msg[0] == '\0') msg = "mitosis: operation failed";
  return luaL_error(L, "%s", msg);
}

static int l_targets(lua_State *L) {
  lua_mitosis *ud = check_ctx(L, 1);
  size_t cap = BUF_START;
  char *buf = (char *)malloc(cap);
  if (!buf) return luaL_error(L, "out of memory");
  int rc = mitosis_targets(ud->ctx, buf, cap);
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    free(buf);
    cap *= 2;
    buf = (char *)malloc(cap);
    if (!buf) return luaL_error(L, "out of memory");
    rc = mitosis_targets(ud->ctx, buf, cap);
  }
  if (rc != MITOSIS_OK) return fail(L, ud->ctx, buf);
  return push_result(L, buf);
}

static int l_compile(lua_State *L) {
  lua_mitosis *ud = check_ctx(L, 1);
  const char *source = luaL_checkstring(L, 2);
  const char *target = luaL_checkstring(L, 3);
  const char *path = luaL_optstring(L, 4, "component.lite.tsx");
  size_t cap = BUF_START;
  char *buf = (char *)malloc(cap);
  if (!buf) return luaL_error(L, "out of memory");
  int rc = mitosis_compile(ud->ctx, source, target, path, buf, cap);
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    free(buf);
    cap *= 2;
    buf = (char *)malloc(cap);
    if (!buf) return luaL_error(L, "out of memory");
    rc = mitosis_compile(ud->ctx, source, target, path, buf, cap);
  }
  if (rc != MITOSIS_OK) return fail(L, ud->ctx, buf);
  return push_result(L, buf);
}

static int l_emit_ir(lua_State *L) {
  lua_mitosis *ud = check_ctx(L, 1);
  const char *source = luaL_checkstring(L, 2);
  size_t cap = BUF_START;
  char *buf = (char *)malloc(cap);
  if (!buf) return luaL_error(L, "out of memory");
  int rc = mitosis_emit_ir(ud->ctx, source, buf, cap);
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    free(buf);
    cap *= 2;
    buf = (char *)malloc(cap);
    if (!buf) return luaL_error(L, "out of memory");
    rc = mitosis_emit_ir(ud->ctx, source, buf, cap);
  }
  if (rc != MITOSIS_OK) return fail(L, ud->ctx, buf);
  return push_result(L, buf);
}

static int l_compile_project(lua_State *L) {
  lua_mitosis *ud = check_ctx(L, 1);
  luaL_checktype(L, 2, LUA_TTABLE);
  const char *entry = luaL_checkstring(L, 3);
  const char *target = luaL_checkstring(L, 4);

  const char **paths = NULL;
  const char **sources = NULL;
  size_t count = 0, cap = 0;

  lua_pushnil(L);
  while (lua_next(L, 2) != 0) {
    /* key at -2, value at -1 */
    const char *path = NULL;
    const char *source = NULL;
    if (lua_type(L, -2) == LUA_TSTRING && lua_type(L, -1) == LUA_TSTRING) {
      path = lua_tostring(L, -2);
      source = lua_tostring(L, -1);
    } else if (lua_istable(L, -1)) {
      lua_getfield(L, -1, "path");
      if (!lua_isstring(L, -1)) lua_getfield(L, -1, "name");
      path = lua_tostring(L, -1);
      lua_pop(L, 1);
      lua_getfield(L, -1, "source");
      if (!lua_isstring(L, -1)) lua_getfield(L, -1, "content");
      source = lua_tostring(L, -1);
      lua_pop(L, 1);
    }
    if (!path || !source) {
      for (size_t i = 0; i < count; i++) {
        free((void *)paths[i]);
        free((void *)sources[i]);
      }
      free(paths);
      free(sources);
      return luaL_error(L, "compile_project: files table must map path to source");
    }
    if (count == cap) {
      size_t ncap = cap ? cap * 2 : 8;
      const char **np = (const char **)realloc(paths, ncap * sizeof(*np));
      if (!np) {
        for (size_t i = 0; i < count; i++) {
          free((void *)paths[i]);
          free((void *)sources[i]);
        }
        free(paths);
        free(sources);
        return luaL_error(L, "out of memory");
      }
      paths = np;
      const char **ns = (const char **)realloc(sources, ncap * sizeof(*ns));
      if (!ns) {
        for (size_t i = 0; i < count; i++) {
          free((void *)paths[i]);
          free((void *)sources[i]);
        }
        free(paths);
        free(sources);
        return luaL_error(L, "out of memory");
      }
      sources = ns;
      cap = ncap;
    }
    paths[count] = xstrdup(path);
    sources[count] = xstrdup(source);
    if (!paths[count] || !sources[count]) {
      free((void *)paths[count]);
      free((void *)sources[count]);
      for (size_t i = 0; i < count; i++) {
        free((void *)paths[i]);
        free((void *)sources[i]);
      }
      free(paths);
      free(sources);
      return luaL_error(L, "out of memory");
    }
    count++;
    lua_pop(L, 1);
  }

  size_t bufsize = BUF_START;
  char *buf = (char *)malloc(bufsize);
  if (!buf) {
    for (size_t i = 0; i < count; i++) {
      free((void *)paths[i]);
      free((void *)sources[i]);
    }
    free(paths);
    free(sources);
    return luaL_error(L, "out of memory");
  }
  int rc = mitosis_compile_project(ud->ctx, paths, sources, count, entry,
                                   target, buf, bufsize);
  if (rc == MITOSIS_ERR_BUFFER_TOO_SMALL) {
    free(buf);
    bufsize *= 2;
    buf = (char *)malloc(bufsize);
    if (!buf) {
      for (size_t i = 0; i < count; i++) {
        free((void *)paths[i]);
        free((void *)sources[i]);
      }
      free(paths);
      free(sources);
      return luaL_error(L, "out of memory");
    }
    rc = mitosis_compile_project(ud->ctx, paths, sources, count, entry, target,
                                 buf, bufsize);
  }
  for (size_t i = 0; i < count; i++) {
    free((void *)paths[i]);
    free((void *)sources[i]);
  }
  free(paths);
  free(sources);
  if (rc != MITOSIS_OK) return fail(L, ud->ctx, buf);
  return push_result(L, buf);
}

static int l_new(lua_State *L) {
  lua_mitosis *ud = (lua_mitosis *)lua_newuserdatauv(L, sizeof(*ud), 0);
  ud->ctx = NULL;
  luaL_setmetatable(L, MITOSIS_MT);
  mitosis_ctx *ctx = mitosis_new();
  if (!ctx) {
    const char *msg = mitosis_last_error(NULL);
    if (!msg || msg[0] == '\0') msg = "mitosis_new failed";
    return luaL_error(L, "%s", msg);
  }
  ud->ctx = ctx;
  return 1;
}

static const luaL_Reg mitosis_methods[] = {
    {"targets", l_targets},
    {"compile", l_compile},
    {"compile_project", l_compile_project},
    {"emit_ir", l_emit_ir},
    {NULL, NULL},
};

static const luaL_Reg mitosis_funcs[] = {
    {"new", l_new},
    {NULL, NULL},
};

int luaopen_mitosis(lua_State *L) {
  luaL_newmetatable(L, MITOSIS_MT);
  lua_pushcfunction(L, l_gc);
  lua_setfield(L, -2, "__gc");
  lua_newtable(L);
  luaL_setfuncs(L, mitosis_methods, 0);
  lua_setfield(L, -2, "__index");
  lua_pushliteral(L, MITOSIS_MT);
  lua_setfield(L, -2, "__metatable");
  lua_pop(L, 1);

  luaL_newlib(L, mitosis_funcs);
  return 1;
}
