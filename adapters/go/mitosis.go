// Package mitosisrs drives the mitosis-rs WebAssembly component through the
// C adapter library in adapters/c using cgo.
package mitosisrs

/*
#cgo CFLAGS: -I${SRCDIR}/../c -I${SRCDIR}/../c/vendor/wasmtime/include
#cgo LDFLAGS: ${SRCDIR}/../c/libmitosis.a ${SRCDIR}/../c/vendor/wasmtime/lib/libwasmtime.a -lpthread -ldl -lm

#include <stdlib.h>
#include "mitosis.h"
*/
import "C"

import (
	"encoding/json"
	"errors"
	"fmt"
	"runtime"
	"sort"
	"strings"
	"sync"
	"unsafe"
)

const initialBufferSize = 256 * 1024

// Ctx wraps a mitosis C context. It is not safe for concurrent use.
type Ctx struct {
	mu     sync.Mutex
	ptr    *C.mitosis_ctx
	closed bool
}

// New creates a new compiler context backed by the embedded component.
func New() (*Ctx, error) {
	ptr := C.mitosis_new()
	if ptr == nil {
		return nil, lastError(nil, "mitosis_new")
	}
	ctx := &Ctx{ptr: ptr}
	runtime.SetFinalizer(ctx, func(c *Ctx) {
		_ = c.Close()
	})
	return ctx, nil
}

// Close releases the underlying C context. It is idempotent.
func (c *Ctx) Close() error {
	if c == nil {
		return nil
	}
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.closed {
		return nil
	}
	if c.ptr != nil {
		C.mitosis_free_ctx(c.ptr)
		c.ptr = nil
	}
	c.closed = true
	runtime.SetFinalizer(c, nil)
	return nil
}

// lastError reads the context's last error text; it is never empty.
func lastError(ctx *C.mitosis_ctx, fallback string) error {
	msg := C.GoString(C.mitosis_last_error(ctx))
	if strings.TrimSpace(msg) == "" {
		msg = fallback + " failed"
	}
	return errors.New(msg)
}

// callBuffer runs fn into a 256 KiB buffer, retrying with a grown buffer on
// MITOSIS_ERR_BUFFER_TOO_SMALL (rc=1).
func (c *Ctx) callBuffer(fn func(buf *C.char, size C.size_t) C.int) (string, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.closed || c.ptr == nil {
		return "", errors.New("mitosis context is closed")
	}

	size := C.size_t(initialBufferSize)
	buf := C.malloc(size)
	if buf == nil {
		return "", errors.New("out of memory allocating result buffer")
	}
	defer C.free(buf)

	// Grow on rc=1. In practice one growth is enough; looping also covers
	// unexpectedly large outputs without truncating.
	for {
		rc := fn((*C.char)(buf), size)
		switch rc {
		case C.MITOSIS_OK:
			return C.GoString((*C.char)(buf)), nil
		case C.MITOSIS_ERR_BUFFER_TOO_SMALL:
			newSize := size * 2
			if newSize <= size {
				return "", errors.New("result buffer size overflow")
			}
			nbuf := C.realloc(buf, newSize)
			if nbuf == nil {
				return "", errors.New("out of memory growing result buffer")
			}
			buf = nbuf
			size = newSize
		default:
			return "", lastError(c.ptr, fmt.Sprintf("mitosis call (rc=%d)", int(rc)))
		}
	}
}

// Targets returns the supported target names.
func (c *Ctx) Targets() ([]string, error) {
	raw, err := c.callBuffer(func(buf *C.char, size C.size_t) C.int {
		return C.mitosis_targets(c.ptr, buf, size)
	})
	if err != nil {
		return nil, err
	}
	raw = strings.TrimSpace(raw)
	if raw == "" {
		return []string{}, nil
	}
	parts := strings.Split(raw, ",")
	for i := range parts {
		parts[i] = strings.TrimSpace(parts[i])
	}
	return parts, nil
}

// Compile compiles source for target. path is the logical file name.
func (c *Ctx) Compile(source, target, path string) (string, error) {
	cSource := C.CString(source)
	cTarget := C.CString(target)
	cPath := C.CString(path)
	defer C.free(unsafe.Pointer(cSource))
	defer C.free(unsafe.Pointer(cTarget))
	defer C.free(unsafe.Pointer(cPath))

	return c.callBuffer(func(buf *C.char, size C.size_t) C.int {
		return C.mitosis_compile(c.ptr, cSource, cTarget, cPath, buf, size)
	})
}

// EmitIR returns the component IR for source as JSON.
func (c *Ctx) EmitIR(source string) (string, error) {
	cSource := C.CString(source)
	defer C.free(unsafe.Pointer(cSource))

	return c.callBuffer(func(buf *C.char, size C.size_t) C.int {
		return C.mitosis_emit_ir(c.ptr, cSource, buf, size)
	})
}

// CompileProject compiles a multi-file project. The C API returns a JSON object
// mapping output file names to generated source; this method decodes it.
func (c *Ctx) CompileProject(files map[string]string, entry, target string) (map[string]string, error) {
	paths := make([]string, 0, len(files))
	for p := range files {
		paths = append(paths, p)
	}
	sort.Strings(paths)

	n := len(paths)
	cPaths := make([]*C.char, n)
	cSources := make([]*C.char, n)
	for i, p := range paths {
		cPaths[i] = C.CString(p)
		cSources[i] = C.CString(files[p])
		defer C.free(unsafe.Pointer(cPaths[i]))
		defer C.free(unsafe.Pointer(cSources[i]))
	}

	cEntry := C.CString(entry)
	cTarget := C.CString(target)
	defer C.free(unsafe.Pointer(cEntry))
	defer C.free(unsafe.Pointer(cTarget))

	var cPathsPtr **C.char
	var cSourcesPtr **C.char
	if n > 0 {
		cPathsPtr = &cPaths[0]
		cSourcesPtr = &cSources[0]
	}

	raw, err := c.callBuffer(func(buf *C.char, size C.size_t) C.int {
		return C.mitosis_compile_project(c.ptr, cPathsPtr, cSourcesPtr, C.size_t(n), cEntry, cTarget, buf, size)
	})
	if err != nil {
		return nil, err
	}

	out := make(map[string]string)
	if err := json.Unmarshal([]byte(raw), &out); err != nil {
		return nil, fmt.Errorf("decode compile_project output: %w", err)
	}
	return out, nil
}
