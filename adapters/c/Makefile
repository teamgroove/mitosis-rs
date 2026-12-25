CC ?= cc
AR ?= ar
WASMTIME_DIR ?= vendor/wasmtime
CFLAGS ?= -O2 -Wall -Wextra -std=c11
CPPFLAGS += -I. -I$(WASMTIME_DIR)/include
LDFLAGS += -L$(WASMTIME_DIR)/lib -Wl,-rpath,'$$ORIGIN/$(WASMTIME_DIR)/lib' -Wl,-z,noexecstack
LDLIBS += -lwasmtime -lpthread -ldl -lm

# Both artefacts, because hosts differ: static for cgo/Lua/JNI, shared for
# dlopen-based bindings (PHP FFI, Ruby Fiddle, C# P/Invoke).
all: libmitosis.a libmitosis.so test

component.o: component.wasm
	ld -r -b binary -o $@ $<
	objcopy --rename-section .data=.rodata,alloc,load,readonly,data,contents $@

mitosis.o: mitosis.c mitosis.h
	$(CC) $(CPPFLAGS) $(CFLAGS) -c -o $@ $<

mitosis.pic.o: mitosis.c mitosis.h
	$(CC) $(CPPFLAGS) $(CFLAGS) -fPIC -c -o $@ $<

libmitosis.a: mitosis.o component.o
	$(AR) rcs $@ $^

libmitosis.so: mitosis.pic.o component.o
	$(CC) -shared -o $@ $^ $(LDFLAGS) $(LDLIBS)

test: test.c libmitosis.a
	$(CC) $(CPPFLAGS) $(CFLAGS) -o $@ test.c libmitosis.a $(LDFLAGS) $(LDLIBS)

clean:
	rm -f mitosis.o mitosis.pic.o component.o libmitosis.a libmitosis.so test

.PHONY: all clean
