# frozen_string_literal: true

require "fiddle"
require "json"

# Ruby binding for the mitosis-rs C adapter (adapters/c/libmitosis.so).
#
# The shared library is loaded relative to this file and drives the embedded
# WebAssembly component through the wasmtime C API. Standard library only.
module MitosisRs
  # Raised whenever the component or the C adapter reports an error.
  class Error < StandardError; end

  # C library built by adapters/c/build.sh. Resolved relative to __dir__.
  LIB_PATH = File.expand_path("../../c/libmitosis.so", __dir__)

  # Initial output buffer size: 256 KiB. Grown once (doubled) on rc == 1.
  INITIAL_BUFFER_SIZE = 256 * 1024

  # Fiddle::Function wrappers around the C API.
  module Native
    LIB = Fiddle.dlopen(LIB_PATH)

    def self.bind(name, args, ret)
      Fiddle::Function.new(LIB[name], args, ret)
    end

    NEW_CTX = bind("mitosis_new", [], Fiddle::TYPE_VOIDP)
    FREE_CTX = bind("mitosis_free_ctx", [Fiddle::TYPE_VOIDP], Fiddle::TYPE_VOID)
    TARGETS = bind(
      "mitosis_targets",
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )
    COMPILE = bind(
      "mitosis_compile",
      [
        Fiddle::TYPE_VOIDP, # ctx
        Fiddle::TYPE_VOIDP, # source
        Fiddle::TYPE_VOIDP, # target
        Fiddle::TYPE_VOIDP, # path
        Fiddle::TYPE_VOIDP, # out
        Fiddle::TYPE_SIZE_T  # out_len
      ],
      Fiddle::TYPE_INT
    )
    EMIT_IR = bind(
      "mitosis_emit_ir",
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )
    COMPILE_PROJECT = bind(
      "mitosis_compile_project",
      [
        Fiddle::TYPE_VOIDP, # ctx
        Fiddle::TYPE_VOIDP, # paths
        Fiddle::TYPE_VOIDP, # sources
        Fiddle::TYPE_SIZE_T, # count
        Fiddle::TYPE_VOIDP, # entry
        Fiddle::TYPE_VOIDP, # target
        Fiddle::TYPE_VOIDP, # out
        Fiddle::TYPE_SIZE_T  # out_len
      ],
      Fiddle::TYPE_INT
    )
    LAST_ERROR = bind("mitosis_last_error", [Fiddle::TYPE_VOIDP], Fiddle::TYPE_VOIDP)
  end

  # A single component instance. Not thread-safe; create one per thread.
  class Context
    def initialize
      @ptr = Native::NEW_CTX.call
      if @ptr.nil? || @ptr == 0
        @ptr = nil
        raise Error, last_error
      end
    end

    # Returns the supported targets as an Array of Strings.
    def targets
      ensure_open
      out = with_buffer do |buf, len|
        Native::TARGETS.call(@ptr, buf, len)
      end
      out.split(",")
    end

    # Compiles +source+ for +target+. +path+ is the logical filename.
    def compile(source, target, path = nil)
      ensure_open
      path = "component.lite.tsx" if path.nil?
      src_ptr = c_string(source)
      target_ptr = c_string(target)
      path_ptr = c_string(path)
      begin
        with_buffer do |buf, len|
          Native::COMPILE.call(@ptr, src_ptr, target_ptr, path_ptr, buf, len)
        end
      ensure
        [src_ptr, target_ptr, path_ptr].each { |p| Fiddle.free(p) }
      end
    end

    # Compiles a project given a Hash/Enumerable of path => source pairs.
    # Returns a Hash of output filename => generated code (parsed JSON object).
    def compile_project(files, entry, target)
      ensure_open
      pairs = files.respond_to?(:to_h) ? files.to_h.to_a : files.to_a
      paths = pairs.map { |path, _| path.to_s }
      sources = pairs.map { |_, src| src.to_s }

      path_ptrs = paths.map { |s| c_string(s) }
      source_ptrs = sources.map { |s| c_string(s) }
      entry_ptr = c_string(entry.to_s)
      target_ptr = c_string(target.to_s)
      paths_arr = nil
      sources_arr = nil

      begin
        paths_arr = pointer_array(path_ptrs)
        sources_arr = pointer_array(source_ptrs)
        json = with_buffer do |buf, len|
          Native::COMPILE_PROJECT.call(
            @ptr,
            paths_arr,
            sources_arr,
            paths.length,
            entry_ptr,
            target_ptr,
            buf,
            len
          )
        end
        JSON.parse(json)
      ensure
        [paths_arr, sources_arr, entry_ptr, target_ptr, *path_ptrs, *source_ptrs].compact.each do |ptr|
          Fiddle.free(ptr)
        end
      end
    end

    # Returns the Mitosis IR of +source+ as a JSON string.
    def emit_ir(source)
      ensure_open
      src_ptr = c_string(source)
      begin
        with_buffer do |buf, len|
          Native::EMIT_IR.call(@ptr, src_ptr, buf, len)
        end
      ensure
        Fiddle.free(src_ptr)
      end
    end

    # Releases the component context. Idempotent.
    def close
      return if @ptr.nil?

      Native::FREE_CTX.call(@ptr)
      @ptr = nil
    end
    alias free close

    def closed?
      @ptr.nil?
    end

    private

    def ensure_open
      raise Error, "context is closed" if @ptr.nil?

      @ptr
    end

    def last_error
      return "mitosis_new failed" if @ptr.nil?

      ptr = Native::LAST_ERROR.call(@ptr)
      return "unknown error" if ptr.nil? || ptr == 0

      msg = Fiddle::Pointer.new(ptr).to_s.force_encoding(Encoding::UTF_8)
      msg.empty? ? "unknown error" : msg
    end

    # Allocates a NUL-terminated copy of +str+ in C memory.
    def c_string(str)
      bytes = str.to_s.encode(Encoding::UTF_8).b
      ptr = Fiddle::Pointer.malloc(bytes.bytesize + 1)
      ptr[0, bytes.bytesize] = bytes unless bytes.empty?
      ptr[bytes.bytesize] = 0
      ptr
    end

    # Builds a C array of const char* pointers.
    def pointer_array(ptrs)
      width = Fiddle::SIZEOF_VOIDP
      size = ptrs.empty? ? width : ptrs.length * width
      arr = Fiddle::Pointer.malloc(size)
      ptrs.each_with_index do |p, i|
        arr[i * width, width] = [p.to_i].pack("J")
      end
      arr
    end

    # Invokes the block with a buffer. Starts at 256 KiB; if the C call returns
    # 1 (buffer too small), grows once to 512 KiB and retries.
    def with_buffer
      size = INITIAL_BUFFER_SIZE
      ptr = Fiddle::Pointer.malloc(size)
      begin
        rc = yield(ptr, size)
        if rc == 1
          new_ptr = Fiddle::Pointer.malloc(size * 2)
          Fiddle.free(ptr)
          ptr = new_ptr
          size *= 2
          rc = yield(ptr, size)
        end
        raise Error, last_error unless rc == 0

        ptr.to_s.force_encoding(Encoding::UTF_8)
      ensure
        Fiddle.free(ptr)
      end
    end
  end
end
