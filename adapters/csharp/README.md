# C# adapter (`adapters/csharp`)

A plain .NET 8 console project that drives the WebAssembly component through the C
library (`adapters/c/libmitosis.so`) using `DllImport` P/Invoke only — no NuGet packages
and no test framework.

## Prerequisites

- .NET 8 SDK (`dotnet --version` reports 8.x)
- `adapters/c` built once: `cd adapters/c && ./build.sh` produces `libmitosis.so`

## Build and run

```bash
cd adapters/csharp
dotnet run --project MitosisRs.csproj
```

The runner prints `t1 ok` / `t<n> FAIL <reason>` per case, finishes with
`adapter csharp: n/9`, and exits 0 only at 9/9.

`libmitosis.so` is located by walking up from `AppContext.BaseDirectory` to the repo root
(`adapters/c/libmitosis.so`). `DllImport` otherwise resolves `libmitosis.so` from
`$LD_LIBRARY_PATH` or an explicit path supplied to the native loader.
