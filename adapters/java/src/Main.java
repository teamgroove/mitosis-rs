import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import mitosisrs.MitosisContext;
import mitosisrs.MitosisException;

public final class Main {
    private Main() {}

    public static void main(String[] args) {
        int passed = 0;
        MitosisContext ctx = null;
        try {
            Path root = findRepoRoot();
            String source = readFixture(root);
            try {
                ctx = new MitosisContext();
            } catch (RuntimeException e) {
                String reason = "context init failed: " + nonEmpty(e.getMessage());
                for (String id : new String[] {"t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8", "t9"}) {
                    System.out.println(id + " FAIL " + reason);
                }
                System.out.println("adapter java: 0/9");
                System.exit(1);
                return;
            }

            String[] ids = {"t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8", "t9"};
            for (String id : ids) {
                String reason;
                try {
                    reason = runCase(id, ctx, source);
                } catch (MitosisException e) {
                    reason = nonEmpty(e.getMessage());
                } catch (Exception e) {
                    reason = e.getClass().getSimpleName() + ": " + nonEmpty(e.getMessage());
                }
                if (reason == null) {
                    System.out.println(id + " ok");
                    passed++;
                } else {
                    System.out.println(id + " FAIL " + reason);
                }
            }
        } catch (Exception e) {
            System.out.println("t1 FAIL " + nonEmpty(e.getMessage()));
            System.out.println("adapter java: 0/9");
            System.exit(1);
            return;
        } finally {
            if (ctx != null) {
                ctx.close();
            }
        }
        System.out.println("adapter java: " + passed + "/9");
        System.exit(passed == 9 ? 0 : 1);
    }

    private static String runCase(String id, MitosisContext ctx, String source) {
        switch (id) {
            case "t1":
                return caseT1(ctx);
            case "t2":
                return caseT2(ctx, source);
            case "t3":
                return caseT3(ctx, source);
            case "t4":
                return caseT4(ctx, source);
            case "t5":
                return caseT5(ctx);
            case "t6":
                return caseT6(ctx, source);
            case "t7":
                return caseT7(ctx, source);
            case "t8":
                return caseT8(ctx, source);
            case "t9":
                return caseT9(ctx, source);
            default:
                return "unknown case";
        }
    }

    private static String caseT1(MitosisContext ctx) {
        List<String> targets = ctx.targets();
        if (targets.size() != 21) {
            return "expected 21 targets, got " + targets.size();
        }
        Set<String> set = new HashSet<>(targets);
        for (String required : new String[] {"react", "svelte", "webcomponent"}) {
            if (!set.contains(required)) {
                return "missing target " + required;
            }
        }
        return null;
    }

    private static String caseT2(MitosisContext ctx, String source) {
        String code = ctx.compile(source, "react", "counter.lite.tsx");
        if (!code.contains("function Counter")) {
            return "react output lacks `function Counter`";
        }
        if (!code.contains("useState")) {
            return "react output lacks `useState`";
        }
        return null;
    }

    private static String caseT3(MitosisContext ctx, String source) {
        String code = ctx.compile(source, "svelte", "counter.lite.tsx");
        if (!code.contains("<script>")) {
            return "svelte output lacks `<script>`";
        }
        if (!code.contains("{#if count > 0}")) {
            return "svelte output lacks `{#if count > 0}`";
        }
        return null;
    }

    private static String caseT4(MitosisContext ctx, String source) {
        try {
            ctx.compile(source, "gibtsnicht", "counter.lite.tsx");
            return "compile(gibtsnicht) succeeded unexpectedly";
        } catch (MitosisException e) {
            String msg = e.getMessage();
            if (msg == null || msg.trim().isEmpty()) {
                return "error message is empty";
            }
            if (!msg.contains("gibtsnicht")) {
                return "error does not name the offending target: " + msg;
            }
            return null;
        }
    }

    private static String caseT5(MitosisContext ctx) {
        try {
            ctx.compile("export default function (", "react", "counter.lite.tsx");
            return "compile(invalid source) succeeded unexpectedly";
        } catch (MitosisException e) {
            String msg = e.getMessage();
            if (msg == null || msg.trim().isEmpty()) {
                return "error message is empty";
            }
            return null;
        }
    }

    private static String caseT6(MitosisContext ctx, String source) {
        String ir = ctx.emitIr(source);
        Map<String, Object> parsed;
        try {
            parsed = parseJsonObject(ir);
        } catch (IllegalArgumentException e) {
            return "emit_ir output is not valid JSON: " + e.getMessage();
        }
        Object type = parsed.get("@type");
        if (!"@builder.io/mitosis/component".equals(type)) {
            return "@type mismatch: got `" + type + "`";
        }
        Object name = parsed.get("name");
        if (!"Counter".equals(name)) {
            return "name mismatch: got `" + name + "`";
        }
        return null;
    }

    private static String caseT7(MitosisContext ctx, String source) {
        Map<String, String> files = new LinkedHashMap<>();
        files.put("App.lite.tsx", source);
        files.put("Header.lite.tsx", source.replace("Counter", "Header"));
        Map<String, String> out = ctx.compileProject(files, "App.lite.tsx", "react");
        Set<String> keys = out.keySet();
        if (keys.size() != 2 || !keys.contains("App.jsx") || !keys.contains("Header.jsx")) {
            return "output keys = " + keys + ", want [App.jsx, Header.jsx]";
        }
        if (!out.get("App.jsx").contains("function Counter")) {
            return "App.jsx lacks `function Counter`";
        }
        if (!out.get("Header.jsx").contains("function Header")) {
            return "Header.jsx lacks `function Header`";
        }
        return null;
    }

    private static String caseT8(MitosisContext ctx, String source) {
        Map<String, String> files = new LinkedHashMap<>();
        files.put("App.lite.tsx", source);
        try {
            ctx.compileProject(files, "App.lite.tsx", "gibtsnicht");
            return "compile_project(gibtsnicht) succeeded unexpectedly";
        } catch (MitosisException e) {
            String msg = e.getMessage();
            if (msg == null || msg.trim().isEmpty()) {
                return "error message is empty";
            }
            if (!msg.contains("gibtsnicht")) {
                return "error does not name the offending target: " + msg;
            }
            return null;
        }
    }

    private static String firstDiffHint(String expected, String actual) {
        String[] expLines = expected.split("\\n", -1);
        String[] actLines = actual.split("\\n", -1);
        int count = Math.max(expLines.length, actLines.length);
        for (int i = 0; i < count; i++) {
            String e = i < expLines.length ? expLines[i] : "<missing>";
            String a = i < actLines.length ? actLines[i] : "<missing>";
            if (!e.equals(a)) {
                if (e.length() > 120) {
                    e = e.substring(0, 120) + "...";
                }
                if (a.length() > 120) {
                    a = a.substring(0, 120) + "...";
                }
                return "first differing line " + (i + 1)
                        + ": expected `" + e + "`, got `" + a + "`";
            }
        }
        return "bytes differ (expected " + expected.getBytes(StandardCharsets.UTF_8).length
                + ", got " + actual.getBytes(StandardCharsets.UTF_8).length + ")";
    }

    private static String caseT9(MitosisContext ctx, String source) {
        List<String> targets = ctx.targets();
        if (targets.size() != 21) {
            return "expected 21 targets, got " + targets.size();
        }
        Path goldenDir = findRepoRoot().resolve("testdata/golden/targets/counter");
        for (String target : targets) {
            Path goldenPath = goldenDir.resolve(target + ".txt");
            byte[] golden;
            try {
                golden = Files.readAllBytes(goldenPath);
            } catch (IOException e) {
                return "target " + target + ": missing golden " + goldenPath + " (" + e.getMessage() + ")";
            }
            String actual = ctx.compile(source, target, "counter.lite.tsx");
            byte[] actualBytes = actual.getBytes(StandardCharsets.UTF_8);
            if (!Arrays.equals(golden, actualBytes)) {
                String expected = new String(golden, StandardCharsets.UTF_8);
                return "target " + target + ": " + firstDiffHint(expected, actual);
            }
        }
        return null;
    }

    private static Path findRepoRoot() {
        Path dir = Path.of("").toAbsolutePath().normalize();
        while (dir != null) {
            if (Files.isRegularFile(dir.resolve("adapters/c/libmitosis.so"))
                    && Files.isRegularFile(dir.resolve("testdata/components/counter.lite.tsx"))) {
                return dir;
            }
            dir = dir.getParent();
        }
        throw new IllegalStateException("cannot locate repository root from working directory");
    }

    private static String readFixture(Path root) throws IOException {
        return Files.readString(root.resolve("testdata/components/counter.lite.tsx"),
                StandardCharsets.UTF_8);
    }

    private static String nonEmpty(String value) {
        return value == null || value.isBlank() ? "failed" : value;
    }

    // Minimal JSON parser used to prove emit_ir returns a valid JSON object.
    private static Map<String, Object> parseJsonObject(String json) {
        JsonParser p = new JsonParser(json);
        p.skipWhitespace();
        if (p.peek() != '{') {
            throw new IllegalArgumentException("top-level value is not an object");
        }
        @SuppressWarnings("unchecked")
        Map<String, Object> obj = (Map<String, Object>) p.parseValue();
        p.skipWhitespace();
        if (!p.atEnd()) {
            throw new IllegalArgumentException("trailing data at " + p.pos);
        }
        return obj;
    }

    private static final class JsonParser {
        private final String s;
        private int pos;

        JsonParser(String s) {
            this.s = s;
        }

        boolean atEnd() {
            return pos >= s.length();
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

        char peek() {
            if (atEnd()) {
                throw new IllegalArgumentException("unexpected end of input");
            }
            return s.charAt(pos);
        }

        char next() {
            char c = peek();
            pos++;
            return c;
        }

        Object parseValue() {
            skipWhitespace();
            char c = peek();
            if (c == '"') {
                return parseString();
            }
            if (c == '{') {
                return parseObject();
            }
            if (c == '[') {
                return parseArray();
            }
            if (c == 't') {
                expectLiteral("true");
                return Boolean.TRUE;
            }
            if (c == 'f') {
                expectLiteral("false");
                return Boolean.FALSE;
            }
            if (c == 'n') {
                expectLiteral("null");
                return null;
            }
            if (c == '-' || (c >= '0' && c <= '9')) {
                return parseNumber();
            }
            throw new IllegalArgumentException("unexpected character '" + c + "' at " + pos);
        }

        Map<String, Object> parseObject() {
            if (next() != '{') {
                throw new IllegalArgumentException("expected '{'");
            }
            Map<String, Object> out = new LinkedHashMap<>();
            skipWhitespace();
            if (peek() == '}') {
                next();
                return out;
            }
            while (true) {
                skipWhitespace();
                String key = parseString();
                skipWhitespace();
                if (next() != ':') {
                    throw new IllegalArgumentException("expected ':' at " + (pos - 1));
                }
                out.put(key, parseValue());
                skipWhitespace();
                char c = next();
                if (c == '}') {
                    return out;
                }
                if (c != ',') {
                    throw new IllegalArgumentException("expected ',' or '}' at " + (pos - 1));
                }
            }
        }

        List<Object> parseArray() {
            if (next() != '[') {
                throw new IllegalArgumentException("expected '['");
            }
            List<Object> out = new java.util.ArrayList<>();
            skipWhitespace();
            if (peek() == ']') {
                next();
                return out;
            }
            while (true) {
                out.add(parseValue());
                skipWhitespace();
                char c = next();
                if (c == ']') {
                    return out;
                }
                if (c != ',') {
                    throw new IllegalArgumentException("expected ',' or ']' at " + (pos - 1));
                }
            }
        }

        String parseString() {
            if (next() != '"') {
                throw new IllegalArgumentException("expected string at " + (pos - 1));
            }
            StringBuilder b = new StringBuilder();
            while (true) {
                char c = next();
                if (c == '"') {
                    return b.toString();
                }
                if (c < 0x20) {
                    throw new IllegalArgumentException("control character in string");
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
                            throw new IllegalArgumentException("truncated unicode escape");
                        }
                        int value = 0;
                        for (int i = 0; i < 4; i++) {
                            int digit = Character.digit(s.charAt(pos++), 16);
                            if (digit < 0) {
                                throw new IllegalArgumentException("invalid unicode escape");
                            }
                            value = (value << 4) | digit;
                        }
                        b.append((char) value);
                        break;
                    default:
                        throw new IllegalArgumentException("invalid escape \\" + esc);
                }
            }
        }

        Double parseNumber() {
            int start = pos;
            if (peek() == '-') {
                pos++;
            }
            if (peek() == '0') {
                pos++;
            } else {
                if (peek() < '1' || peek() > '9') {
                    throw new IllegalArgumentException("invalid number at " + start);
                }
                while (pos < s.length() && Character.isDigit(s.charAt(pos))) {
                    pos++;
                }
            }
            if (pos < s.length() && s.charAt(pos) == '.') {
                pos++;
                int digits = pos;
                while (pos < s.length() && Character.isDigit(s.charAt(pos))) {
                    pos++;
                }
                if (pos == digits) {
                    throw new IllegalArgumentException("invalid number at " + start);
                }
            }
            if (pos < s.length() && (s.charAt(pos) == 'e' || s.charAt(pos) == 'E')) {
                pos++;
                if (pos < s.length() && (s.charAt(pos) == '+' || s.charAt(pos) == '-')) {
                    pos++;
                }
                int digits = pos;
                while (pos < s.length() && Character.isDigit(s.charAt(pos))) {
                    pos++;
                }
                if (pos == digits) {
                    throw new IllegalArgumentException("invalid number at " + start);
                }
            }
            try {
                return Double.parseDouble(s.substring(start, pos));
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("invalid number at " + start);
            }
        }

        void expectLiteral(String literal) {
            if (!s.startsWith(literal, pos)) {
                throw new IllegalArgumentException("expected " + literal + " at " + pos);
            }
            pos += literal.length();
        }
    }
}
