# Java adapter (`adapters/java`)

Binds the shared C library (`adapters/c/libmitosis.so`) through the JDK 21
Foreign Function & Memory API and runs the eight-case adapter matrix from
`docs/ADAPTER-TESTS.md` against `testdata/components/counter.lite.tsx`.

## Prerequisites

- JDK 21 (`javac` and `java` on `PATH`)
- `adapters/c` built once so `adapters/c/libmitosis.so` and
  `adapters/c/vendor/wasmtime/` exist:

  ```bash
  cd adapters/c && ./build.sh
  ```

No Maven, Gradle, jars or downloaded dependencies are used.

## Flags

- `--enable-preview --source 21` — the Foreign Function & Memory API is a
  preview API in JDK 21.
- `--enable-native-access=ALL-UNNAMED` — allows the classpath (unnamed module)
  to use the FFM downcall API without native-access warnings.

Both flags are applied by `run.sh` to `javac`/`java` as appropriate.

## Run

```bash
cd adapters/java && ./run.sh
```

The runner locates `adapters/c/libmitosis.so` and
`testdata/components/counter.lite.tsx` by walking up from the working directory
to the repository root. It prints `t1 ok` … `t8 ok` (or `t<n> FAIL <reason>`),
then `adapter java: n/8`, and exits 0 only at 8/8.
