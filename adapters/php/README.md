# mitosis-rs — PHP adapter

> mitosis-rs is an unofficial fork and port of Mitosis (BuilderIO/mitosis, https://github.com/BuilderIO/mitosis). Not official, not endorsed by Builder.io.

Runs the WebAssembly component `mitosis_rs_component.wasm` (WIT world `compiler`)
through the C adapter (`adapters/c/libmitosis.so`) using PHP FFI.

## Requirements

- PHP >= 8.1 with the `ffi` extension enabled (`php -d ffi.enable=1` or `ffi.enable=true` in `php.ini`)
- The shared C library built first:

```bash
cd adapters/c && ./build.sh
```

That produces `adapters/c/libmitosis.so` (its `DT_RUNPATH` points at the bundled
wasmtime shared library, so no `LD_LIBRARY_PATH` is needed). The PHP adapter
resolves the library relative to `src/MitosisRs.php`.

No Composer packages or other PHP extensions are required.

## Usage

```php
<?php

require __DIR__ . '/src/MitosisRs.php';

$mitosis = new MitosisRs();
$source = file_get_contents('../../testdata/components/counter.lite.tsx');

print_r($mitosis->targets());                 // 21 targets, incl. react, svelte, webcomponent
echo $mitosis->compile($source, 'svelte');    // generated Svelte code
echo $mitosis->compile($source, 'react', 'counter.lite.tsx');

$files = $mitosis->compileProject(
    [
        'App.lite.tsx' => $source,
        'Header.lite.tsx' => str_replace('Counter', 'Header', $source),
    ],
    'App.lite.tsx',
    'react'
);                                            // ['App.jsx' => '...', 'Header.jsx' => '...']

echo $mitosis->emitIr($source);               // IR as a JSON string
```

## Errors

Failures raise `MitosisRsException` carrying the component's message:

```php
try {
    $mitosis->compile($source, 'doesnotexist');
} catch (MitosisRsException $e) {
    echo $e->getMessage();
}
```

## Tests

```bash
cd adapters/php && php -d ffi.enable=1 test/adapter_test.php
```

The suite runs the eight cases `t1`–`t8` from `docs/ADAPTER-TESTS.md` against the
shared fixture `testdata/components/counter.lite.tsx`, prints `t<n> ok` or
`t<n> FAIL <reason>`, prints `adapter php: n/8`, and exits 0 only at 8/8.
