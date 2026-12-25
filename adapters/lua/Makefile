CC ?= cc
LUA_PKG ?= lua5.4

LUA_CFLAGS := $(shell pkg-config --cflags $(LUA_PKG))
LUA_LIBS   := $(shell pkg-config --libs $(LUA_PKG))
WT_INC     := ../c/vendor/wasmtime/include
WT_LIBDIR  := ../c/vendor/wasmtime/lib
WT_STATIC  := $(wildcard $(WT_LIBDIR)/libwasmtime.a)

CFLAGS ?= -O2 -Wall -Wextra -std=c11
CPPFLAGS += -I../c -I$(WT_INC) $(LUA_CFLAGS)
LDFLAGS += -Wl,-z,noexecstack -Wl,-Bsymbolic

ifeq ($(WT_STATIC),)
WT_LINK := -L$(WT_LIBDIR) -lwasmtime -Wl,-rpath,'$$ORIGIN/../../c/vendor/wasmtime/lib'
else
WT_LINK := $(WT_STATIC)
endif
LDLIBS += -lpthread -ldl -lm

BUILD := build
TARGET := $(BUILD)/mitosis.so

all: $(TARGET)

$(BUILD):
	mkdir -p $(BUILD)

$(TARGET): src/mitosis_lua.c ../c/libmitosis.a $(WT_LIBDIR) | $(BUILD)
	$(CC) $(CPPFLAGS) $(CFLAGS) -fPIC -shared -o $@ src/mitosis_lua.c \
		../c/libmitosis.a $(WT_LINK) $(LDFLAGS) $(LUA_LIBS) $(LDLIBS)

test: $(TARGET)
	lua5.4 test/adapter_test.lua

clean:
	rm -rf $(BUILD)

.PHONY: all test clean
