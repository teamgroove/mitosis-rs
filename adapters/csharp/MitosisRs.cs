using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;

namespace MitosisRs;

public sealed class MitosisException : Exception
{
    public int Code { get; }

    public MitosisException(string message, int code = 0) : base(message)
    {
        Code = code;
    }
}

public sealed class MitosisContext : IDisposable
{
    private const string LibraryName = "mitosis";
    private const int InitialBufferSize = 256 * 1024;
    private const int RcOk = 0;
    private const int RcBufferTooSmall = 1;

    private IntPtr _ctx;
    private bool _disposed;

    static MitosisContext()
    {
        NativeLibrary.SetDllImportResolver(typeof(MitosisContext).Assembly, ResolveLibrary);
    }

    public MitosisContext()
    {
        _ctx = MitosisNew();
        if (_ctx == IntPtr.Zero)
        {
            throw new MitosisException("mitosis_new returned NULL");
        }
    }

    public IReadOnlyList<string> Targets()
    {
        EnsureNotDisposed();
        string raw = WithBuffer((buffer, len) => MitosisTargets(_ctx, buffer, len));
        return raw.Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
    }

    public string Compile(string source, string target, string path)
    {
        EnsureNotDisposed();
        ArgumentNullException.ThrowIfNull(source);
        ArgumentNullException.ThrowIfNull(target);
        ArgumentNullException.ThrowIfNull(path);
        string comp = source;
        return WithBuffer((buffer, len) => MitosisCompile(_ctx, comp, target, path, buffer, len));
    }

    public IReadOnlyDictionary<string, string> CompileProject(
        IReadOnlyDictionary<string, string> files,
        string entry,
        string target)
    {
        EnsureNotDisposed();
        ArgumentNullException.ThrowIfNull(files);
        ArgumentNullException.ThrowIfNull(entry);
        ArgumentNullException.ThrowIfNull(target);

        var ordered = files.OrderBy(pair => pair.Key, StringComparer.Ordinal).ToArray();
        int count = ordered.Length;
        IntPtr pathsPtr = Marshal.AllocHGlobal(Math.Max(1, count) * IntPtr.Size);
        IntPtr sourcesPtr = Marshal.AllocHGlobal(Math.Max(1, count) * IntPtr.Size);
        var allocated = new List<IntPtr>(count * 2);
        try
        {
            for (int i = 0; i < count; i++)
            {
                IntPtr pathPtr = Marshal.StringToCoTaskMemUTF8(ordered[i].Key);
                allocated.Add(pathPtr);
                IntPtr sourcePtr = Marshal.StringToCoTaskMemUTF8(ordered[i].Value);
                allocated.Add(sourcePtr);
                Marshal.WriteIntPtr(pathsPtr, i * IntPtr.Size, pathPtr);
                Marshal.WriteIntPtr(sourcesPtr, i * IntPtr.Size, sourcePtr);
            }

            string json = WithBuffer((buffer, len) =>
                MitosisCompileProject(_ctx, pathsPtr, sourcesPtr, (nuint)count, entry, target, buffer, len));

            return JsonSerializer.Deserialize<Dictionary<string, string>>(json)
                ?? throw new MitosisException("compile-project returned null JSON");
        }
        finally
        {
            foreach (IntPtr ptr in allocated)
            {
                Marshal.FreeCoTaskMem(ptr);
            }
            Marshal.FreeHGlobal(pathsPtr);
            Marshal.FreeHGlobal(sourcesPtr);
        }
    }

    public string EmitIr(string source)
    {
        EnsureNotDisposed();
        ArgumentNullException.ThrowIfNull(source);
        string input = source;
        return WithBuffer((buffer, len) => MitosisEmitIr(_ctx, input, buffer, len));
    }

    private string WithBuffer(Func<byte[], nuint, int> call)
    {
        byte[] buffer = new byte[InitialBufferSize];
        int rc = call(buffer, (nuint)buffer.Length);
        if (rc == RcBufferTooSmall)
        {
            buffer = new byte[InitialBufferSize * 2];
            rc = call(buffer, (nuint)buffer.Length);
        }
        if (rc != RcOk)
        {
            throw ErrorFor(rc);
        }
        return DecodeUtf8Z(buffer);
    }

    private MitosisException ErrorFor(int rc)
    {
        string message = _ctx == IntPtr.Zero ? string.Empty : LastError();
        if (string.IsNullOrWhiteSpace(message))
        {
            message = $"mitosis error code {rc}";
        }
        return new MitosisException(message, rc);
    }

    private string LastError()
    {
        IntPtr ptr = MitosisLastError(_ctx);
        return ptr == IntPtr.Zero ? string.Empty : (Marshal.PtrToStringUTF8(ptr) ?? string.Empty);
    }

    private static string DecodeUtf8Z(byte[] buffer)
    {
        int length = Array.IndexOf(buffer, (byte)0);
        if (length < 0)
        {
            length = buffer.Length;
        }
        return Encoding.UTF8.GetString(buffer, 0, length);
    }

    private void EnsureNotDisposed()
    {
        if (_disposed)
        {
            throw new ObjectDisposedException(nameof(MitosisContext));
        }
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }
        _disposed = true;
        if (_ctx != IntPtr.Zero)
        {
            MitosisFreeCtx(_ctx);
            _ctx = IntPtr.Zero;
        }
    }

    private static IntPtr ResolveLibrary(string libraryName, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (libraryName != LibraryName)
        {
            return IntPtr.Zero;
        }
        string? path = FindLibraryPath();
        if (path is not null && NativeLibrary.TryLoad(path, out IntPtr handle))
        {
            return handle;
        }
        // Fall back to the default loader lookup, honoring LD_LIBRARY_PATH.
        return IntPtr.Zero;
    }

    private static string? FindLibraryPath()
    {
        string? directory = AppContext.BaseDirectory;
        while (!string.IsNullOrEmpty(directory))
        {
            string candidate = Path.Combine(directory, "adapters", "c", "libmitosis.so");
            if (File.Exists(candidate))
            {
                return candidate;
            }
            directory = Directory.GetParent(directory)?.FullName;
        }
        return null;
    }

    [DllImport(LibraryName, EntryPoint = "mitosis_new", CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr MitosisNew();

    [DllImport(LibraryName, EntryPoint = "mitosis_free_ctx", CallingConvention = CallingConvention.Cdecl)]
    private static extern void MitosisFreeCtx(IntPtr ctx);

    [DllImport(LibraryName, EntryPoint = "mitosis_targets", CallingConvention = CallingConvention.Cdecl)]
    private static extern int MitosisTargets(IntPtr ctx, byte[] output, nuint outputLen);

    [DllImport(LibraryName, EntryPoint = "mitosis_compile", CallingConvention = CallingConvention.Cdecl)]
    private static extern int MitosisCompile(
        IntPtr ctx,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string source,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string target,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string path,
        byte[] output,
        nuint outputLen);

    [DllImport(LibraryName, EntryPoint = "mitosis_emit_ir", CallingConvention = CallingConvention.Cdecl)]
    private static extern int MitosisEmitIr(
        IntPtr ctx,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string source,
        byte[] output,
        nuint outputLen);

    [DllImport(LibraryName, EntryPoint = "mitosis_compile_project", CallingConvention = CallingConvention.Cdecl)]
    private static extern int MitosisCompileProject(
        IntPtr ctx,
        IntPtr paths,
        IntPtr sources,
        nuint count,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string entry,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string target,
        byte[] output,
        nuint outputLen);

    [DllImport(LibraryName, EntryPoint = "mitosis_last_error", CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr MitosisLastError(IntPtr ctx);
}
