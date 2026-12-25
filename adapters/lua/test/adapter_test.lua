-- Adapter acceptance suite for the Lua binding (docs/ADAPTER-TESTS.md).
-- Plain Lua 5.4, no external dependencies.

local function script_dir()
  local info = debug and debug.getinfo and debug.getinfo(1, "S")
  local src = (info and info.source) or arg and arg[0] or "test/adapter_test.lua"
  if src:sub(1, 1) == "@" then src = src:sub(2) end
  local dir = src:match("^(.*)/[^/]*$")
  return dir or "."
end

local HERE = script_dir()
local ADAPTER_DIR = HERE .. "/.."
local ROOT = ADAPTER_DIR .. "/../.."

package.cpath = ADAPTER_DIR .. "/build/?.so;" .. package.cpath
local mitosis = require("mitosis")

-- Minimal strict JSON decoder (objects, arrays, strings, numbers, booleans, null).
local function json_decode(text)
  local pos, len = 1, #text

  local function skip_ws()
    while pos <= len do
      local c = text:sub(pos, pos)
      if c == " " or c == "\t" or c == "\n" or c == "\r" then
        pos = pos + 1
      else
        break
      end
    end
  end

  local parse_value

  local function parse_string()
    if text:sub(pos, pos) ~= '"' then
      error("expected string at byte " .. pos)
    end
    pos = pos + 1
    local out = {}
    while pos <= len do
      local c = text:sub(pos, pos)
      if c == '"' then
        pos = pos + 1
        return table.concat(out)
      elseif c == "\\" then
        pos = pos + 1
        local e = text:sub(pos, pos)
        if e == '"' or e == "\\" or e == "/" then
          out[#out + 1] = e
          pos = pos + 1
        elseif e == "b" then
          out[#out + 1] = "\b"; pos = pos + 1
        elseif e == "f" then
          out[#out + 1] = "\f"; pos = pos + 1
        elseif e == "n" then
          out[#out + 1] = "\n"; pos = pos + 1
        elseif e == "r" then
          out[#out + 1] = "\r"; pos = pos + 1
        elseif e == "t" then
          out[#out + 1] = "\t"; pos = pos + 1
        elseif e == "u" then
          local hex = text:sub(pos + 1, pos + 4)
          if not hex:match("^%x%x%x%x$") then
            error("bad unicode escape at byte " .. pos)
          end
          local cp = tonumber(hex, 16)
          if cp >= 0xD800 and cp <= 0xDBFF then
            local low_hex = text:sub(pos + 7, pos + 10)
            if text:sub(pos + 5, pos + 6) ~= "\\u" or not low_hex:match("^%x%x%x%x$") then
              error("bad surrogate pair at byte " .. pos)
            end
            local low = tonumber(low_hex, 16)
            cp = 0x10000 + ((cp - 0xD800) << 10) + (low - 0xDC00)
            pos = pos + 11
          else
            pos = pos + 5
          end
          out[#out + 1] = utf8.char(cp)
        else
          error("bad escape at byte " .. pos)
        end
      elseif c:byte() < 0x20 then
        error("control character in string at byte " .. pos)
      else
        out[#out + 1] = c
        pos = pos + 1
      end
    end
    error("unterminated string")
  end

  local function parse_number()
    local start = pos
    local s = text:sub(pos)
    local num = s:match("^-?%d+%.?%d*[eE]?[+-]?%d*")
    if not num or num == "" then error("expected number at byte " .. pos) end
    local v = tonumber(num)
    if not v then error("bad number at byte " .. pos) end
    pos = start + #num
    return v
  end

  local function parse_array(depth)
    pos = pos + 1
    skip_ws()
    local arr = {}
    if text:sub(pos, pos) == "]" then
      pos = pos + 1
      return arr
    end
    while true do
      skip_ws()
      arr[#arr + 1] = parse_value(depth + 1)
      skip_ws()
      local c = text:sub(pos, pos)
      if c == "," then
        pos = pos + 1
      elseif c == "]" then
        pos = pos + 1
        return arr
      else
        error("expected ',' or ']' at byte " .. pos)
      end
    end
  end

  local function parse_object(depth)
    pos = pos + 1
    skip_ws()
    local obj = {}
    if text:sub(pos, pos) == "}" then
      pos = pos + 1
      return obj
    end
    while true do
      skip_ws()
      local key = parse_string()
      skip_ws()
      if text:sub(pos, pos) ~= ":" then
        error("expected ':' at byte " .. pos)
      end
      pos = pos + 1
      skip_ws()
      obj[key] = parse_value(depth + 1)
      skip_ws()
      local c = text:sub(pos, pos)
      if c == "," then
        pos = pos + 1
      elseif c == "}" then
        pos = pos + 1
        return obj
      else
        error("expected ',' or '}' at byte " .. pos)
      end
    end
  end

  parse_value = function(depth)
    if depth > 200 then error("JSON nested too deeply") end
    skip_ws()
    local c = text:sub(pos, pos)
    if c == '"' then
      return parse_string()
    elseif c == "{" then
      return parse_object(depth)
    elseif c == "[" then
      return parse_array(depth)
    elseif c == "t" and text:sub(pos, pos + 3) == "true" then
      pos = pos + 4
      return true
    elseif c == "f" and text:sub(pos, pos + 4) == "false" then
      pos = pos + 5
      return false
    elseif c == "n" and text:sub(pos, pos + 3) == "null" then
      pos = pos + 4
      return nil
    elseif c == "-" or c:match("%d") then
      return parse_number()
    else
      error("unexpected character at byte " .. pos)
    end
  end

  local value = parse_value(0)
  skip_ws()
  if pos <= len then
    error("trailing content at byte " .. pos)
  end
  return value
end

local function read_file(path)
  local f, err = io.open(path, "rb")
  if not f then error("cannot read " .. path .. ": " .. tostring(err)) end
  local data = f:read("*a")
  f:close()
  return data
end

local function split_commas(s)
  local out = {}
  local start = 1
  while true do
    local comma = s:find(",", start, true)
    if comma then
      out[#out + 1] = s:sub(start, comma - 1)
      start = comma + 1
    else
      out[#out + 1] = s:sub(start)
      break
    end
  end
  return out
end

local function contains(haystack, needle)
  return type(haystack) == "string" and haystack:find(needle, 1, true) ~= nil
end

local function replace_all(s, from, to)
  return (s:gsub(from:gsub("%p", "%%%0"), to))
end

local function call_error(fn, ...)
  local ok, res = pcall(fn, ...)
  if ok then return nil end
  return tostring(res)
end

local SRC_PATH = ROOT .. "/testdata/components/counter.lite.tsx"
local SRC = read_file(SRC_PATH)
local ctx = mitosis.new()

local cases = {}

cases.t1 = function()
  local targets = ctx:targets()
  assert(type(targets) == "string", "targets() did not return a string")
  local list = split_commas(targets)
  assert(#list == 21, "expected 21 targets, got " .. #list)
  local set = {}
  for _, t in ipairs(list) do set[t] = true end
  for _, want in ipairs({ "react", "svelte", "webcomponent" }) do
    assert(set[want], "missing target " .. want)
  end
end

cases.t2 = function()
  local out = ctx:compile(SRC, "react", "counter.lite.tsx")
  assert(contains(out, "function Counter"), "output lacks `function Counter`")
  assert(contains(out, "useState"), "output lacks `useState`")
end

cases.t3 = function()
  local out = ctx:compile(SRC, "svelte", "counter.lite.tsx")
  assert(contains(out, "<script>"), "output lacks `<script>`")
  assert(contains(out, "{#if count > 0}"), "output lacks `{#if count > 0}`")
end

cases.t4 = function()
  local err = call_error(function() return ctx:compile(SRC, "gibtsnicht", "counter.lite.tsx") end)
  assert(err ~= nil, "compile(gibtsnicht) succeeded unexpectedly")
  assert(#err > 0, "error message is empty")
  assert(contains(err, "gibtsnicht"), "error does not name offending target: " .. err)
end

cases.t5 = function()
  local err = call_error(function()
    return ctx:compile("export default function (", "react", "counter.lite.tsx")
  end)
  assert(err ~= nil, "compile(invalid source) succeeded unexpectedly")
  assert(#err > 0, "error message is empty")
end

cases.t6 = function()
  local ir = ctx:emit_ir(SRC)
  local obj = json_decode(ir)
  assert(type(obj) == "table", "IR did not parse as a JSON object")
  assert(obj["@type"] == "@builder.io/mitosis/component",
    "unexpected @type: " .. tostring(obj["@type"]))
  assert(obj.name == "Counter", "unexpected name: " .. tostring(obj.name))
end

cases.t7 = function()
  local header = replace_all(SRC, "Counter", "Header")
  local files = {
    ["App.lite.tsx"] = SRC,
    ["Header.lite.tsx"] = header,
  }
  local out = ctx:compile_project(files, "App.lite.tsx", "react")
  local obj = json_decode(out)
  assert(type(obj) == "table", "project output did not parse as JSON object")
  assert(type(obj["App.jsx"]) == "string", "project output lacks key App.jsx")
  assert(type(obj["Header.jsx"]) == "string", "project output lacks key Header.jsx")
  assert(contains(obj["App.jsx"], "function Counter"), "App.jsx lacks `function Counter`")
  assert(contains(obj["Header.jsx"], "function Header"), "Header.jsx lacks `function Header`")
end

cases.t8 = function()
  local files = { ["App.lite.tsx"] = SRC }
  local err = call_error(function()
    return ctx:compile_project(files, "App.lite.tsx", "gibtsnicht")
  end)
  assert(err ~= nil, "compile_project(gibtsnicht) succeeded unexpectedly")
  assert(#err > 0, "error message is empty")
  assert(contains(err, "gibtsnicht"), "error does not name offending target: " .. err)
end

local function first_diff_hint(expected, actual)
  local epos, apos = 1, 1
  local elen, alen = #expected, #actual
  local line = 1
  local function short(s)
    if #s > 120 then return s:sub(1, 120) .. "..." end
    return s
  end
  while epos <= elen or apos <= alen do
    local e_nl = expected:find("\n", epos, true)
    local e_end = e_nl and (e_nl - 1) or elen
    local a_nl = actual:find("\n", apos, true)
    local a_end = a_nl and (a_nl - 1) or alen
    local e_line = epos <= elen and expected:sub(epos, e_end) or "<missing>"
    local a_line = apos <= alen and actual:sub(apos, a_end) or "<missing>"
    if e_line ~= a_line then
      return string.format("first differing line %d: expected `%s`, got `%s`",
        line, short(e_line), short(a_line))
    end
    if (e_nl ~= nil) ~= (a_nl ~= nil) then
      return string.format("first differing line %d: expected `%s`%s, got `%s`%s",
        line, short(e_line), e_nl and " with newline" or "",
        short(a_line), a_nl and " with newline" or "")
    end
    if e_nl then epos = e_nl + 1 else epos = elen + 1 end
    if a_nl then apos = a_nl + 1 else apos = alen + 1 end
    line = line + 1
  end
  return string.format("bytes differ (expected %d, got %d)", elen, alen)
end

cases.t9 = function()
  local targets = split_commas(ctx:targets())
  assert(#targets == 21, "expected 21 targets, got " .. #targets)
  for _, target in ipairs(targets) do
    local golden_path = ROOT .. "/testdata/golden/targets/counter/" .. target .. ".txt"
    local ok, golden = pcall(read_file, golden_path)
    if not ok then error("target " .. target .. ": missing golden " .. golden_path, 0) end
    local out = ctx:compile(SRC, target, "counter.lite.tsx")
    if out ~= golden then
      error("target " .. target .. ": " .. first_diff_hint(golden, out), 0)
    end
  end
end

local order = { "t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8", "t9" }
local passed = 0
for _, id in ipairs(order) do
  local ok, why = pcall(cases[id])
  if ok then
    print(id .. " ok")
    passed = passed + 1
  else
    print(id .. " FAIL " .. tostring(why))
  end
end

print(string.format("adapter lua: %d/9", passed))
os.exit(passed == 9 and 0 or 1)
