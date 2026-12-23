CC ?= cc
AR ?= ar
ADAPTER ?= ../../../adapters/c
WASMTIME_DIR ?= vendor/wasmtime
WASMTIME_VERSION ?= 52.0.1
CFLAGS ?= -O2 -Wall -Wextra -std=c11
CPPFLAGS += -I$(ADAPTER) -I$(WASMTIME_DIR)/include
LDFLAGS += -L$(WASMTIME_DIR)/lib -Wl,-rpath,'$$ORIGIN/$(WASMTIME_DIR)/lib' -Wl,-z,noexecstack
LDLIBS += -lwasmtime -lpthread -ldl -lm

# Cargo may redirect its target dir via CARGO_TARGET_DIR.
TARGET_DIR ?= $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),../../../target)
WASM_SRC ?= $(TARGET_DIR)/wasm32-wasip2/release/mitosis_rs_component.wasm

all: compile

$(WASM_SRC):
	cd ../../.. && cargo build --release --target wasm32-wasip2 -p mitosis-rs-component

component.wasm: $(WASM_SRC)
	cp $< $@

component.o: component.wasm
	ld -r -b binary -o $@ $<
	objcopy --rename-section .data=.rodata,alloc,load,readonly,data,contents $@

mitosis.o: $(ADAPTER)/mitosis.c $(ADAPTER)/mitosis.h | wasmtime
	$(CC) $(CPPFLAGS) $(CFLAGS) -c -o $@ $<

libmitosis.a: mitosis.o component.o
	$(AR) rcs $@ $^

compile: compile.c libmitosis.a
	$(CC) $(CPPFLAGS) $(CFLAGS) -o $@ compile.c libmitosis.a $(LDFLAGS) $(LDLIBS)

wasmtime: $(WASMTIME_DIR)/include/wasmtime.h

$(WASMTIME_DIR)/include/wasmtime.h:
	@set -e; \
	arch=$$(uname -m); \
	case "$$arch" in x86_64) triple=x86_64-linux ;; aarch64|arm64) triple=aarch64-linux ;; *) echo "unsupported arch: $$arch" >&2; exit 1 ;; esac; \
	mkdir -p vendor; \
	tarball=vendor/wasmtime-v$(WASMTIME_VERSION)-$$triple-c-api.tar.xz; \
	if [ ! -f "$$tarball" ]; then \
	  curl -fL --retry 3 -o "$$tarball" "https://github.com/bytecodealliance/wasmtime/releases/download/v$(WASMTIME_VERSION)/wasmtime-v$(WASMTIME_VERSION)-$$triple-c-api.tar.xz"; \
	fi; \
	tmp=vendor/.extract; rm -rf "$$tmp" && mkdir -p "$$tmp"; \
	tar -xJf "$$tarball" -C "$$tmp"; \
	src=$$(find "$$tmp" -maxdepth 1 -type d -name 'wasmtime-*' | head -n1); \
	rm -rf "$(WASMTIME_DIR)"; mkdir -p "$(WASMTIME_DIR)"; \
	cp -a "$$src/include" "$$src/lib" "$(WASMTIME_DIR)/"; \
	rm -rf "$$tmp"; \
	touch "$(WASMTIME_DIR)/include/wasmtime.h"

clean:
	rm -f compile *.o libmitosis.a component.wasm

.PHONY: all clean wasmtime
