# frozen_string_literal: true

# Nine-case adapter test matrix from docs/ADAPTER-TESTS.md (t1..t9).
# Plain Ruby script: no minitest/rspec dependency.

require "json"
require_relative "../lib/mitosis_rs"

COUNTER_PATH = File.expand_path("../../../testdata/components/counter.lite.tsx", __dir__)
GOLDEN_DIR = File.expand_path("../../../testdata/golden/targets/counter", __dir__)
SOURCE = File.read(COUNTER_PATH, encoding: "UTF-8")

$passed = 0
$total = 9

def check(condition, message)
  raise message unless condition

  true
end

def run_case(id, name)
  yield
  $passed += 1
  puts "#{id} ok"
rescue StandardError => e
  reason = e.message.to_s.empty? ? e.class.name : e.message
  puts "#{id} FAIL #{reason}"
end

def expect_error
  yield
  nil
rescue MitosisRs::Error => e
  e.message
end

def first_diff_hint(expected, actual)
  exp_lines = expected.split("\n", -1)
  act_lines = actual.split("\n", -1)
  [exp_lines.length, act_lines.length].max.times do |i|
    e = exp_lines[i] || "<missing>"
    a = act_lines[i] || "<missing>"
    next if e == a

    return "first differing line #{i + 1}: expected `#{e[0, 120]}`, got `#{a[0, 120]}`"
  end
  "bytes differ (expected #{expected.bytesize}, got #{actual.bytesize})"
end

ctx = MitosisRs::Context.new
begin
  run_case("t1", "targets") do
    targets = ctx.targets
    check(targets.length == 21, "expected 21 targets, got #{targets.length}")
    check(targets.include?("react"), "missing target react")
    check(targets.include?("svelte"), "missing target svelte")
    check(targets.include?("webcomponent"), "missing target webcomponent")
  end

  run_case("t2", "compile react") do
    code = ctx.compile(SOURCE, "react", "counter.lite.tsx")
    check(code.is_a?(String), "compile react did not return a String")
    check(code.include?("function Counter"), "react output lacks `function Counter`")
    check(code.include?("useState"), "react output lacks `useState`")
  end

  run_case("t3", "compile svelte") do
    code = ctx.compile(SOURCE, "svelte", "counter.lite.tsx")
    check(code.is_a?(String), "compile svelte did not return a String")
    check(code.include?("<script>"), "svelte output lacks `<script>`")
    check(code.include?("{#if count > 0}"), "svelte output lacks `{#if count > 0}`")
  end

  run_case("t4", "compile unknown target") do
    msg = expect_error { ctx.compile(SOURCE, "gibtsnicht", "counter.lite.tsx") }
    check(!msg.nil?, "compile(gibtsnicht) succeeded unexpectedly")
    check(!msg.empty?, "error message is empty")
    check(msg.include?("gibtsnicht"),
          "error does not name the offending target: #{msg}")
  end

  run_case("t5", "compile invalid source") do
    msg = expect_error { ctx.compile("export default function (", "react", "counter.lite.tsx") }
    check(!msg.nil?, "compile(invalid source) succeeded unexpectedly")
    check(!msg.empty?, "compile(invalid source): empty error message")
  end

  run_case("t6", "emit ir") do
    ir = ctx.emit_ir(SOURCE)
    data = JSON.parse(ir)
    check(data["@type"] == "@builder.io/mitosis/component",
          "@type mismatch: got `#{data['@type']}`")
    check(data["name"] == "Counter", "name mismatch: got `#{data['name']}`")
  end

  run_case("t7", "compile project") do
    files = {
      "App.lite.tsx" => SOURCE,
      "Header.lite.tsx" => SOURCE.gsub("Counter", "Header")
    }
    result = ctx.compile_project(files, "App.lite.tsx", "react")
    check(result.keys.sort == ["App.jsx", "Header.jsx"],
          "project output keys mismatch: #{result.keys.sort.inspect}")
    check(result["App.jsx"].include?("function Counter"),
          "App.jsx lacks `function Counter`")
    check(result["Header.jsx"].include?("function Header"),
          "Header.jsx lacks `function Header`")
  end

  run_case("t8", "compile project unknown target") do
    files = { "App.lite.tsx" => SOURCE }
    msg = expect_error { ctx.compile_project(files, "App.lite.tsx", "gibtsnicht") }
    check(!msg.nil?, "compile_project(gibtsnicht) succeeded unexpectedly")
    check(!msg.empty?, "error message is empty")
    check(msg.include?("gibtsnicht"),
          "error does not name the offending target: #{msg}")
  end

  run_case("t9", "all-targets parity") do
    targets = ctx.targets
    check(targets.length == 21, "expected 21 targets, got #{targets.length}")
    targets.each do |target|
      golden_path = File.join(GOLDEN_DIR, "#{target}.txt")
      raise "target #{target}: missing golden #{golden_path}" unless File.file?(golden_path)

      expected = File.binread(golden_path)
      actual = ctx.compile(SOURCE, target, "counter.lite.tsx")
      next if actual.b == expected

      raise "target #{target}: #{first_diff_hint(expected, actual)}"
    end
  end
ensure
  ctx.close
end

puts "adapter ruby: #{$passed}/#{$total}"
exit($passed == $total ? 0 : 1)
