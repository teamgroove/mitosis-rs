<?php

declare(strict_types=1);

/**
 * Error raised by the mitosis-rs component or its host binding.
 */
class MitosisRsException extends RuntimeException
{
}

/**
 * PHP adapter for the mitosis-rs WebAssembly component.
 *
 * Loads the shared C library (`adapters/c/libmitosis.so`) through FFI. Build
 * it first with `adapters/c/build.sh`; its DT_RUNPATH already points at the
 * bundled wasmtime shared library.
 */
final class MitosisRs
{
    private const INITIAL_BUFFER_SIZE = 262144; // 256 KiB
    private const RETRY_BUFFER_SIZE = 1048576;  // 1 MiB

    private const CDEF = <<<'CDEF'
typedef struct mitosis_ctx mitosis_ctx;
typedef unsigned long size_t;
mitosis_ctx *mitosis_new(void);
void mitosis_free_ctx(mitosis_ctx *ctx);
int mitosis_targets(mitosis_ctx *ctx, char *out, size_t out_len);
int mitosis_compile(mitosis_ctx *ctx, const char *source, const char *target, const char *path, char *out, size_t out_len);
int mitosis_compile_project(mitosis_ctx *ctx, const char **paths, const char **sources, size_t count, const char *entry, const char *target, char *out, size_t out_len);
int mitosis_emit_ir(mitosis_ctx *ctx, const char *source, char *out, size_t out_len);
const char *mitosis_last_error(mitosis_ctx *ctx);
CDEF;

    private ?FFI $ffi;
    private ?FFI\CData $ctx;

    public function __construct(?string $libraryPath = null)
    {
        if (!extension_loaded('ffi')) {
            throw new MitosisRsException('PHP extension "ffi" is required (run with -d ffi.enable=1)');
        }

        $libraryPath ??= dirname(__DIR__, 2) . '/c/libmitosis.so';
        if (!is_file($libraryPath)) {
            throw new MitosisRsException(
                "Cannot find {$libraryPath}; build it first with adapters/c/build.sh"
            );
        }

        $this->ffi = FFI::cdef(self::CDEF, $libraryPath);
        $ctx = $this->ffi->mitosis_new();
        if (FFI::isNull($ctx)) {
            $message = $this->lastError(null);
            throw new MitosisRsException(
                $message !== '' ? $message : 'mitosis_new() failed to instantiate the component'
            );
        }
        $this->ctx = $ctx;
    }

    public function __destruct()
    {
        if (isset($this->ffi, $this->ctx) && $this->ctx !== null && !FFI::isNull($this->ctx)) {
            $this->ffi->mitosis_free_ctx($this->ctx);
        }
        $this->ctx = null;
        $this->ffi = null;
    }

    /**
     * @return list<string> the supported target names
     */
    public function targets(): array
    {
        $csv = $this->callWithBuffer(
            fn (FFI\CData $out, int $size): int => $this->ffi->mitosis_targets($this->ctx, $out, $size)
        );

        return $csv === '' ? [] : explode(',', $csv);
    }

    /**
     * Compile one component source to the given target.
     */
    public function compile(string $source, string $target, ?string $path = null): string
    {
        $path ??= 'component.lite.tsx';

        return $this->callWithBuffer(
            fn (FFI\CData $out, int $size): int => $this->ffi->mitosis_compile(
                $this->ctx,
                $source,
                $target,
                $path,
                $out,
                $size
            )
        );
    }

    /**
     * Compile a project of files (path => source) starting at entry.
     *
     * @param array<string, string> $files
     * @return array<string, string> output filename => generated code
     */
    public function compileProject(array $files, string $entry, string $target): array
    {
        if ($files === []) {
            throw new MitosisRsException('compileProject() requires at least one file');
        }

        $paths = [];
        $sources = [];
        foreach ($files as $path => $source) {
            $paths[] = (string) $path;
            $sources[] = (string) $source;
        }
        $count = count($paths);

        $pathArray = FFI::new("const char*[{$count}]");
        $sourceArray = FFI::new("const char*[{$count}]");
        $keepAlive = [];

        foreach ($paths as $i => $path) {
            $keepAlive["path{$i}"] = $this->toCString($path);
            $pathArray[$i] = FFI::cast('const char*', $keepAlive["path{$i}"]);
        }
        foreach ($sources as $i => $source) {
            $keepAlive["source{$i}"] = $this->toCString($source);
            $sourceArray[$i] = FFI::cast('const char*', $keepAlive["source{$i}"]);
        }
        $entryBuf = $this->toCString($entry);

        $json = $this->callWithBuffer(
            fn (FFI\CData $out, int $size): int => $this->ffi->mitosis_compile_project(
                $this->ctx,
                $pathArray,
                $sourceArray,
                $count,
                $entryBuf,
                $target,
                $out,
                $size
            )
        );

        $decoded = json_decode($json, true);
        if (!is_array($decoded)) {
            throw new MitosisRsException('compileProject() returned invalid JSON');
        }

        $result = [];
        foreach ($decoded as $name => $code) {
            $result[(string) $name] = (string) $code;
        }

        return $result;
    }

    /**
     * Emit the Mitosis IR for a component as a JSON string.
     */
    public function emitIr(string $source): string
    {
        return $this->callWithBuffer(
            fn (FFI\CData $out, int $size): int => $this->ffi->mitosis_emit_ir(
                $this->ctx,
                $source,
                $out,
                $size
            )
        );
    }

    /**
     * @param callable(FFI\CData, int): int $call
     */
    private function callWithBuffer(callable $call): string
    {
        $size = self::INITIAL_BUFFER_SIZE;
        $out = FFI::new("char[{$size}]");
        $rc = $call($out, $size);

        if ($rc === 1) {
            $size = self::RETRY_BUFFER_SIZE;
            $out = FFI::new("char[{$size}]");
            $rc = $call($out, $size);
        }

        if ($rc !== 0) {
            $message = $this->ctx !== null ? $this->lastError($this->ctx) : '';
            if ($message === '') {
                $message = "mitosis error (rc={$rc})";
            }
            throw new MitosisRsException($message);
        }

        return FFI::string($out);
    }

    /**
     * Read the context's last error. PHP may hand back a PHP string or a
     * CData `const char *` depending on the FFI return conversion.
     */
    private function lastError(?FFI\CData $ctx): string
    {
        $error = $this->ffi->mitosis_last_error($ctx);

        return is_string($error) ? $error : FFI::string($error);
    }

    private function toCString(string $value): FFI\CData
    {
        $length = strlen($value);
        $buffer = FFI::new('char[' . ($length + 1) . ']');
        FFI::memcpy($buffer, $value, $length);
        $buffer[$length] = "\0";

        return $buffer;
    }
}
