using System.Text;
using System.Text.Json;
using MitosisRs;

namespace MitosisRs;

internal static class Program
{
    private static int Main()
    {
        string fixturePath = LocateFixture();
        string counter = File.ReadAllText(fixturePath);

        int passed = 0;

        RunCase("t1", "targets", () => CaseT1Targets());
        RunCase("t2", "compile react", () => CaseT2CompileReact(counter));
        RunCase("t3", "compile svelte", () => CaseT3CompileSvelte(counter));
        RunCase("t4", "compile unknown target", () => CaseT4CompileUnknownTarget(counter));
        RunCase("t5", "compile invalid source", () => CaseT5CompileInvalidSource());
        RunCase("t6", "emit ir", () => CaseT6EmitIr(counter));
        RunCase("t7", "compile project", () => CaseT7CompileProject(counter));
        RunCase("t8", "compile project unknown target", () => CaseT8CompileProjectUnknownTarget(counter));
        RunCase("t9", "all-targets parity", () => CaseT9AllTargetsParity(counter));

        Console.WriteLine($"adapter csharp: {passed}/9");
        return passed == 9 ? 0 : 1;

        void RunCase(string id, string name, Action action)
        {
            try
            {
                action();
                passed++;
                Console.WriteLine($"{id} ok");
            }
            catch (Exception ex)
            {
                Console.WriteLine($"{id} FAIL {ex.Message}");
            }
        }
    }

    private static void CaseT1Targets()
    {
        using var ctx = new MitosisContext();
        IReadOnlyList<string> targets = ctx.Targets();
        Assert(targets.Count == 21, $"expected 21 targets, got {targets.Count}: {string.Join(",", targets)}");
        var set = new HashSet<string>(targets, StringComparer.Ordinal);
        foreach (string wanted in new[] { "react", "svelte", "webcomponent" })
        {
            Assert(set.Contains(wanted), $"missing target {wanted}");
        }
    }

    private static void CaseT2CompileReact(string source)
    {
        using var ctx = new MitosisContext();
        string code = ctx.Compile(source, "react", "counter.lite.tsx");
        Assert(code.Contains("function Counter", StringComparison.Ordinal), "react output lacks `function Counter`");
        Assert(code.Contains("useState", StringComparison.Ordinal), "react output lacks `useState`");
    }

    private static void CaseT3CompileSvelte(string source)
    {
        using var ctx = new MitosisContext();
        string code = ctx.Compile(source, "svelte", "counter.lite.tsx");
        Assert(code.Contains("<script>", StringComparison.Ordinal), "svelte output lacks `<script>`");
        Assert(code.Contains("{#if count > 0}", StringComparison.Ordinal), "svelte output lacks `{#if count > 0}`");
    }

    private static void CaseT4CompileUnknownTarget(string source)
    {
        using var ctx = new MitosisContext();
        MitosisException? error = null;
        try
        {
            ctx.Compile(source, "gibtsnicht", "counter.lite.tsx");
        }
        catch (MitosisException ex)
        {
            error = ex;
        }
        Assert(error is not null, "expected an error compiling unknown target");
        Assert(!string.IsNullOrWhiteSpace(error!.Message), "error message is empty");
        Assert(error.Message.Contains("gibtsnicht", StringComparison.Ordinal), $"error does not name offending target: {error.Message}");
    }

    private static void CaseT5CompileInvalidSource()
    {
        using var ctx = new MitosisContext();
        MitosisException? error = null;
        try
        {
            ctx.Compile("export default function (", "react", "counter.lite.tsx");
        }
        catch (MitosisException ex)
        {
            error = ex;
        }
        Assert(error is not null, "expected an error compiling invalid source");
        Assert(!string.IsNullOrWhiteSpace(error!.Message), "error message is empty");
    }

    private static void CaseT6EmitIr(string source)
    {
        using var ctx = new MitosisContext();
        string ir = ctx.EmitIr(source);
        using JsonDocument doc = JsonDocument.Parse(ir);
        JsonElement root = doc.RootElement;
        Assert(root.ValueKind == JsonValueKind.Object, "IR is not a JSON object");
        string? type = root.TryGetProperty("@type", out JsonElement typeEl) && typeEl.ValueKind == JsonValueKind.String
            ? typeEl.GetString()
            : null;
        Assert(type == "@builder.io/mitosis/component", $"`@type` = {type ?? "<missing>"}, want `@builder.io/mitosis/component`");
        string? name = root.TryGetProperty("name", out JsonElement nameEl) && nameEl.ValueKind == JsonValueKind.String
            ? nameEl.GetString()
            : null;
        Assert(name == "Counter", $"`name` = {name ?? "<missing>"}, want `Counter`");
    }

    private static void CaseT7CompileProject(string source)
    {
        using var ctx = new MitosisContext();
        var files = new Dictionary<string, string>
        {
            ["App.lite.tsx"] = source,
            ["Header.lite.tsx"] = source.Replace("Counter", "Header", StringComparison.Ordinal),
        };
        IReadOnlyDictionary<string, string> output = ctx.CompileProject(files, "App.lite.tsx", "react");
        string[] keys = output.Keys.OrderBy(k => k, StringComparer.Ordinal).ToArray();
        Assert(keys.Length == 2 && keys[0] == "App.jsx" && keys[1] == "Header.jsx",
            $"output keys = [{string.Join(", ", keys)}], want [App.jsx, Header.jsx]");
        Assert(output["App.jsx"].Contains("function Counter", StringComparison.Ordinal), "App.jsx lacks `function Counter`");
        Assert(output["Header.jsx"].Contains("function Header", StringComparison.Ordinal), "Header.jsx lacks `function Header`");
    }

    private static void CaseT8CompileProjectUnknownTarget(string source)
    {
        using var ctx = new MitosisContext();
        var files = new Dictionary<string, string> { ["App.lite.tsx"] = source };
        MitosisException? error = null;
        try
        {
            ctx.CompileProject(files, "App.lite.tsx", "gibtsnicht");
        }
        catch (MitosisException ex)
        {
            error = ex;
        }
        Assert(error is not null, "expected an error compiling project with unknown target");
        Assert(!string.IsNullOrWhiteSpace(error!.Message), "error message is empty");
        Assert(error.Message.Contains("gibtsnicht", StringComparison.Ordinal), $"error does not name offending target: {error.Message}");
    }

    private static string FirstDiffHint(string expected, string actual)
    {
        string[] expLines = expected.Split('\n');
        string[] actLines = actual.Split('\n');
        int count = Math.Max(expLines.Length, actLines.Length);
        for (int i = 0; i < count; i++)
        {
            string e = i < expLines.Length ? expLines[i] : "<missing>";
            string a = i < actLines.Length ? actLines[i] : "<missing>";
            if (e != a)
            {
                if (e.Length > 120) e = e[..120] + "...";
                if (a.Length > 120) a = a[..120] + "...";
                return $"first differing line {i + 1}: expected `{e}`, got `{a}`";
            }
        }
        return $"bytes differ (expected {Encoding.UTF8.GetByteCount(expected)}, got {Encoding.UTF8.GetByteCount(actual)})";
    }

    private static void CaseT9AllTargetsParity(string source)
    {
        using var ctx = new MitosisContext();
        string goldenDir = Path.GetFullPath(Path.Combine(
            Path.GetDirectoryName(LocateFixture())!, "..", "golden", "targets", "counter"));
        IReadOnlyList<string> targets = ctx.Targets();
        Assert(targets.Count == 21, $"expected 21 targets, got {targets.Count}");
        foreach (string target in targets)
        {
            string goldenPath = Path.Combine(goldenDir, target + ".txt");
            Assert(File.Exists(goldenPath), $"target {target}: missing golden {goldenPath}");
            byte[] expected = File.ReadAllBytes(goldenPath);
            string actual = ctx.Compile(source, target, "counter.lite.tsx");
            byte[] actualBytes = Encoding.UTF8.GetBytes(actual);
            if (!expected.AsSpan().SequenceEqual(actualBytes))
            {
                throw new InvalidOperationException(
                    $"target {target}: {FirstDiffHint(Encoding.UTF8.GetString(expected), actual)}");
            }
        }
    }

    private static string LocateFixture()
    {
        string? directory = AppContext.BaseDirectory;
        while (!string.IsNullOrEmpty(directory))
        {
            string candidate = Path.Combine(directory, "testdata", "components", "counter.lite.tsx");
            if (File.Exists(candidate))
            {
                return candidate;
            }
            directory = Directory.GetParent(directory)?.FullName;
        }
        throw new FileNotFoundException("could not locate testdata/components/counter.lite.tsx from the executable directory");
    }

    private static void Assert(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }
}
