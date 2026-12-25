package mitosisrs;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public final class MitosisContext implements AutoCloseable {
    private static final int RC_OK = 0;
    private static final int RC_BUFFER_TOO_SMALL = 1;
    private static final long INITIAL_BUFFER = 256L * 1024L;
    private static final long MAX_C_STRING_SCAN = 16L * 1024L * 1024L;

    private static final MethodHandle MITOSIS_NEW;
    private static final MethodHandle MITOSIS_FREE_CTX;
    private static final MethodHandle MITOSIS_TARGETS;
    private static final MethodHandle MITOSIS_COMPILE;
    private static final MethodHandle MITOSIS_EMIT_IR;
    private static final MethodHandle MITOSIS_COMPILE_PROJECT;
    private static final MethodHandle MITOSIS_LAST_ERROR;

    static {
        try {
            Path lib = findRepoRoot().resolve("adapters/c/libmitosis.so");
            if (!Files.isRegularFile(lib)) {
                throw new IllegalStateException("missing native library: " + lib);
            }
            System.load(lib.toAbsolutePath().toString());
            Linker linker = Linker.nativeLinker();
            SymbolLookup lookup = SymbolLookup.loaderLookup();

            MITOSIS_NEW = linker.downcallHandle(
                    symbol(lookup, "mitosis_new"),
                    FunctionDescriptor.of(ValueLayout.ADDRESS));
            MITOSIS_FREE_CTX = linker.downcallHandle(
                    symbol(lookup, "mitosis_free_ctx"),
                    FunctionDescriptor.ofVoid(ValueLayout.ADDRESS));
            MITOSIS_TARGETS = linker.downcallHandle(
                    symbol(lookup, "mitosis_targets"),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT,
                            ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG));
            MITOSIS_COMPILE = linker.downcallHandle(
                    symbol(lookup, "mitosis_compile"),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT,
                            ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                            ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG));
            MITOSIS_EMIT_IR = linker.downcallHandle(
                    symbol(lookup, "mitosis_emit_ir"),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT,
                            ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                            ValueLayout.ADDRESS, ValueLayout.JAVA_LONG));
            MITOSIS_COMPILE_PROJECT = linker.downcallHandle(
                    symbol(lookup, "mitosis_compile_project"),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT,
                            ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                            ValueLayout.JAVA_LONG, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
                            ValueLayout.ADDRESS, ValueLayout.JAVA_LONG));
            MITOSIS_LAST_ERROR = linker.downcallHandle(
                    symbol(lookup, "mitosis_last_error"),
                    FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.ADDRESS));
        } catch (Throwable t) {
            throw new ExceptionInInitializerError(t);
        }
    }

    private static MemorySegment symbol(SymbolLookup lookup, String name) {
        return lookup.find(name)
                .orElseThrow(() -> new IllegalStateException("missing native symbol: " + name));
    }

    private static Path findRepoRoot() {
        Path dir = Path.of("").toAbsolutePath().normalize();
        while (dir != null) {
            if (Files.isRegularFile(dir.resolve("adapters/c/mitosis.h"))
                    && Files.isRegularFile(dir.resolve("docs/ADAPTER-TESTS.md"))) {
                return dir;
            }
            dir = dir.getParent();
        }
        throw new IllegalStateException("cannot locate repository root from working directory");
    }

    private MemorySegment ctx;
    private boolean closed;

    public MitosisContext() {
        try {
            MemorySegment ptr = (MemorySegment) MITOSIS_NEW.invoke();
            if (ptr == null || ptr.address() == 0) {
                throw new MitosisException(normalizeError(
                        lastErrorMessage(MemorySegment.NULL), "mitosis_new failed"));
            }
            this.ctx = ptr;
        } catch (MitosisException e) {
            throw e;
        } catch (Throwable t) {
            throw new MitosisException("mitosis_new failed: " + t, t);
        }
    }

    public List<String> targets() {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            String result = invokeBuffer(arena, "mitosis_targets",
                    (buf, len) -> (int) MITOSIS_TARGETS.invokeExact(ctx, buf, len));
            List<String> out = new ArrayList<>();
            if (!result.isEmpty()) {
                for (String target : result.split(",")) {
                    out.add(target.trim());
                }
            }
            return out;
        }
    }

    public String compile(String source, String target, String path) {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment srcSeg = arena.allocateUtf8String(source);
            MemorySegment targetSeg = arena.allocateUtf8String(target);
            MemorySegment pathSeg = arena.allocateUtf8String(path);
            return invokeBuffer(arena, "mitosis_compile",
                    (buf, len) -> (int) MITOSIS_COMPILE.invokeExact(
                            ctx, srcSeg, targetSeg, pathSeg, buf, len));
        }
    }

    public String emitIr(String source) {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment srcSeg = arena.allocateUtf8String(source);
            return invokeBuffer(arena, "mitosis_emit_ir",
                    (buf, len) -> (int) MITOSIS_EMIT_IR.invokeExact(ctx, srcSeg, buf, len));
        }
    }

    public Map<String, String> compileProject(Map<String, String> files, String entry,
                                               String target) {
        ensureOpen();
        try (Arena arena = Arena.ofConfined()) {
            int count = files.size();
            MemorySegment paths = arena.allocateArray(ValueLayout.ADDRESS, count);
            MemorySegment sources = arena.allocateArray(ValueLayout.ADDRESS, count);
            int i = 0;
            for (Map.Entry<String, String> file : files.entrySet()) {
                paths.setAtIndex(ValueLayout.ADDRESS, i, arena.allocateUtf8String(file.getKey()));
                sources.setAtIndex(ValueLayout.ADDRESS, i, arena.allocateUtf8String(file.getValue()));
                i++;
            }
            MemorySegment entrySeg = arena.allocateUtf8String(entry);
            MemorySegment targetSeg = arena.allocateUtf8String(target);
            String json = invokeBuffer(arena, "mitosis_compile_project",
                    (buf, len) -> (int) MITOSIS_COMPILE_PROJECT.invokeExact(
                            ctx, paths, sources, (long) count, entrySeg, targetSeg, buf, len));
            return parseJsonStringMap(json);
        }
    }

    @FunctionalInterface
    private interface BufferCall {
        int invoke(MemorySegment buf, long len) throws Throwable;
    }

    private String invokeBuffer(Arena arena, String name, BufferCall call) {
        long capacity = INITIAL_BUFFER;
        MemorySegment buf = arena.allocate(capacity);
        int rc;
        try {
            rc = call.invoke(buf, capacity);
            if (rc == RC_BUFFER_TOO_SMALL) {
                capacity *= 2;
                buf = arena.allocate(capacity);
                rc = call.invoke(buf, capacity);
            }
        } catch (Throwable t) {
            throw new MitosisException(name + " failed: " + t, t);
        }
        if (rc != RC_OK) {
            String err = lastErrorMessage(ctx);
            throw new MitosisException(normalizeError(err, name + " failed (rc=" + rc + ")"));
        }
        return readCString(buf, capacity);
    }

    private String lastErrorMessage(MemorySegment context) {
        try {
            MemorySegment ptr = (MemorySegment) MITOSIS_LAST_ERROR.invokeExact(context);
            if (ptr == null || ptr.address() == 0) {
                return "";
            }
            return readCString(ptr.reinterpret(Long.MAX_VALUE), MAX_C_STRING_SCAN);
        } catch (Throwable t) {
            return "";
        }
    }

    private static String normalizeError(String message, String fallback) {
        if (message == null || message.isBlank()) {
            return fallback;
        }
        return message;
    }

    private static String readCString(MemorySegment segment, long maxLength) {
        long length = 0;
        while (length < maxLength
                && segment.get(ValueLayout.JAVA_BYTE, length) != 0) {
            length++;
        }
        byte[] bytes = segment.asSlice(0, length).toArray(ValueLayout.JAVA_BYTE);
        return new String(bytes, StandardCharsets.UTF_8);
    }

    private void ensureOpen() {
        if (closed || ctx == null || ctx.address() == 0) {
            throw new IllegalStateException("MitosisContext is closed");
        }
    }

    @Override
    public void close() {
        if (closed) {
            return;
        }
        closed = true;
        MemorySegment ptr = ctx;
        ctx = MemorySegment.NULL;
        if (ptr != null && ptr.address() != 0) {
            try {
                MITOSIS_FREE_CTX.invokeExact(ptr);
            } catch (Throwable t) {
                throw new MitosisException("mitosis_free_ctx failed: " + t, t);
            }
        }
    }

    private static Map<String, String> parseJsonStringMap(String json) {
        Parser p = new Parser(json);
        p.skipWhitespace();
        p.expect('{');
        Map<String, String> out = new LinkedHashMap<>();
        p.skipWhitespace();
        if (p.peek() == '}') {
            p.next();
        } else {
            while (true) {
                p.skipWhitespace();
                String key = p.parseString();
                p.skipWhitespace();
                p.expect(':');
                p.skipWhitespace();
                String value = p.parseString();
                out.put(key, value);
                p.skipWhitespace();
                char c = p.next();
                if (c == '}') {
                    break;
                }
                if (c != ',') {
                    throw new MitosisException("compile_project output is not valid JSON at " + (p.pos - 1));
                }
            }
        }
        p.skipWhitespace();
        if (!p.atEnd()) {
            throw new MitosisException("compile_project output has trailing JSON data");
        }
        return out;
    }

    private static final class Parser {
        private final String s;
        private int pos;

        Parser(String s) {
            this.s = s;
        }

        boolean atEnd() {
            return pos >= s.length();
        }

        char peek() {
            if (atEnd()) {
                throw new MitosisException("unexpected end of JSON");
            }
            return s.charAt(pos);
        }

        char next() {
            char c = peek();
            pos++;
            return c;
        }

        void skipWhitespace() {
            while (pos < s.length()) {
                char c = s.charAt(pos);
                if (c == ' ' || c == '\t' || c == '\n' || c == '\r') {
                    pos++;
                } else {
                    break;
                }
            }
        }

        void expect(char expected) {
            char c = next();
            if (c != expected) {
                throw new MitosisException("expected '" + expected + "' in JSON at " + (pos - 1));
            }
        }

        String parseString() {
            expect('"');
            StringBuilder b = new StringBuilder();
            while (true) {
                char c = next();
                if (c == '"') {
                    return b.toString();
                }
                if (c < 0x20) {
                    throw new MitosisException("control character in JSON string");
                }
                if (c != '\\') {
                    b.append(c);
                    continue;
                }
                char esc = next();
                switch (esc) {
                    case '"': b.append('"'); break;
                    case '\\': b.append('\\'); break;
                    case '/': b.append('/'); break;
                    case 'b': b.append('\b'); break;
                    case 'f': b.append('\f'); break;
                    case 'n': b.append('\n'); break;
                    case 'r': b.append('\r'); break;
                    case 't': b.append('\t'); break;
                    case 'u':
                        if (pos + 4 > s.length()) {
                            throw new MitosisException("truncated unicode escape in JSON");
                        }
                        int value = 0;
                        for (int i = 0; i < 4; i++) {
                            int digit = Character.digit(s.charAt(pos++), 16);
                            if (digit < 0) {
                                throw new MitosisException("invalid unicode escape in JSON");
                            }
                            value = (value << 4) | digit;
                        }
                        b.append((char) value);
                        break;
                    default:
                        throw new MitosisException("invalid escape in JSON string");
                }
            }
        }
    }
}
