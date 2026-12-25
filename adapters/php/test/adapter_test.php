<?php

declare(strict_types=1);

require __DIR__ . '/../src/MitosisRs.php';

$repoRoot = dirname(__DIR__, 3);
$fixture = $repoRoot . '/testdata/components/counter.lite.tsx';
$source = file_get_contents($fixture);
if ($source === false) {
    fwrite(STDERR, "Cannot read fixture: {$fixture}\n");
    exit(1);
}

function assert_true(bool $condition, string $reason): void
{
    if (!$condition) {
        throw new RuntimeException($reason);
    }
}

/**
 * @param callable(): mixed $fn
 */
function expect_error(callable $fn): string
{
    try {
        $fn();
    } catch (MitosisRsException $e) {
        $message = $e->getMessage();
        assert_true(trim($message) !== '', 'error message must be non-empty');
        return $message;
    }
    throw new RuntimeException('expected an error, but the call succeeded');
}

function test_t1_targets(MitosisRs $adapter, string $source): void
{
    $targets = $adapter->targets();
    assert_true(count($targets) === 21, 'expected exactly 21 targets, got ' . count($targets));
    foreach (['react', 'svelte', 'webcomponent'] as $required) {
        assert_true(in_array($required, $targets, true), "missing target {$required}");
    }
}

function test_t2_compile_react(MitosisRs $adapter, string $source): void
{
    $code = $adapter->compile($source, 'react', 'counter.lite.tsx');
    assert_true(str_contains($code, 'function Counter'), 'react output lacks `function Counter`');
    assert_true(str_contains($code, 'useState'), 'react output lacks `useState`');
}

function test_t3_compile_svelte(MitosisRs $adapter, string $source): void
{
    $code = $adapter->compile($source, 'svelte', 'counter.lite.tsx');
    assert_true(str_contains($code, '<script>'), 'svelte output lacks `<script>`');
    assert_true(str_contains($code, '{#if count > 0}'), 'svelte output lacks `{#if count > 0}`');
}

function test_t4_compile_unknown_target(MitosisRs $adapter, string $source): void
{
    $message = expect_error(
        fn () => $adapter->compile($source, 'gibtsnicht', 'counter.lite.tsx')
    );
    assert_true(
        str_contains($message, 'gibtsnicht'),
        "error does not name the offending target: {$message}"
    );
}

function test_t5_compile_invalid_source(MitosisRs $adapter, string $source): void
{
    expect_error(
        fn () => $adapter->compile('export default function (', 'react', 'counter.lite.tsx')
    );
}

function test_t6_emit_ir(MitosisRs $adapter, string $source): void
{
    $ir = $adapter->emitIr($source);
    $decoded = json_decode($ir, true);
    assert_true(is_array($decoded), 'emitIr output is not valid JSON');
    assert_true(
        ($decoded['@type'] ?? null) === '@builder.io/mitosis/component',
        '@type mismatch: got ' . var_export($decoded['@type'] ?? null, true)
    );
    assert_true(
        ($decoded['name'] ?? null) === 'Counter',
        'name mismatch: got ' . var_export($decoded['name'] ?? null, true)
    );
}

function test_t7_compile_project(MitosisRs $adapter, string $source): void
{
    $headerSource = str_replace('Counter', 'Header', $source);
    $result = $adapter->compileProject(
        [
            'App.lite.tsx' => $source,
            'Header.lite.tsx' => $headerSource,
        ],
        'App.lite.tsx',
        'react'
    );

    $keys = array_keys($result);
    sort($keys);
    assert_true(
        $keys === ['App.jsx', 'Header.jsx'],
        'expected keys App.jsx/Header.jsx, got ' . implode(', ', $keys)
    );
    assert_true(
        str_contains($result['App.jsx'], 'function Counter'),
        'App.jsx lacks `function Counter`'
    );
    assert_true(
        str_contains($result['Header.jsx'], 'function Header'),
        'Header.jsx lacks `function Header`'
    );
}

function test_t8_compile_project_unknown_target(MitosisRs $adapter, string $source): void
{
    $message = expect_error(
        fn () => $adapter->compileProject(
            ['App.lite.tsx' => $source],
            'App.lite.tsx',
            'gibtsnicht'
        )
    );
    assert_true(
        str_contains($message, 'gibtsnicht'),
        "error does not name the offending target: {$message}"
    );
}

function first_diff_hint(string $expected, string $actual): string
{
    $expLines = explode("\n", $expected);
    $actLines = explode("\n", $actual);
    $count = max(count($expLines), count($actLines));
    for ($i = 0; $i < $count; $i++) {
        $e = $expLines[$i] ?? '<missing>';
        $a = $actLines[$i] ?? '<missing>';
        if ($e !== $a) {
            return sprintf(
                'first differing line %d: expected `%s`, got `%s`',
                $i + 1,
                substr($e, 0, 120),
                substr($a, 0, 120)
            );
        }
    }
    return sprintf('bytes differ (expected %d, got %d)', strlen($expected), strlen($actual));
}

function test_t9_all_targets_parity(MitosisRs $adapter, string $source): void
{
    $goldenDir = dirname(__DIR__, 3) . '/testdata/golden/targets/counter';
    $targets = $adapter->targets();
    assert_true(count($targets) === 21, 'expected 21 targets, got ' . count($targets));
    foreach ($targets as $target) {
        $goldenPath = $goldenDir . '/' . $target . '.txt';
        if (!is_file($goldenPath)) {
            throw new RuntimeException("target {$target}: missing golden {$goldenPath}");
        }
        $expected = file_get_contents($goldenPath);
        if ($expected === false) {
            throw new RuntimeException("target {$target}: cannot read golden {$goldenPath}");
        }
        $actual = $adapter->compile($source, $target, 'counter.lite.tsx');
        if ($actual !== $expected) {
            throw new RuntimeException(
                "target {$target}: " . first_diff_hint($expected, $actual)
            );
        }
    }
}

$cases = [
    't1' => 'test_t1_targets',
    't2' => 'test_t2_compile_react',
    't3' => 'test_t3_compile_svelte',
    't4' => 'test_t4_compile_unknown_target',
    't5' => 'test_t5_compile_invalid_source',
    't6' => 'test_t6_emit_ir',
    't7' => 'test_t7_compile_project',
    't8' => 'test_t8_compile_project_unknown_target',
    't9' => 'test_t9_all_targets_parity',
];

$passed = 0;
try {
    $adapter = new MitosisRs();
    foreach ($cases as $id => $test) {
        try {
            $test($adapter, $source);
            echo "{$id} ok\n";
            $passed++;
        } catch (Throwable $e) {
            $reason = str_replace(["\r", "\n"], ' ', $e->getMessage());
            echo "{$id} FAIL {$reason}\n";
        }
    }
} catch (Throwable $e) {
    $reason = str_replace(["\r", "\n"], ' ', $e->getMessage());
    foreach (array_keys($cases) as $id) {
        echo "{$id} FAIL {$reason}\n";
    }
}

$total = count($cases);
echo "adapter php: {$passed}/{$total}\n";
exit($passed === $total ? 0 : 1);
