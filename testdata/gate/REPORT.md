## `gate-compile` in Rust

![gate-compile report card](card.svg)

| | |
| --- | --- |
| Unit | `scripts/orig.ts` (TypeScript/JavaScript) |
| Comparison | exact |
| Recorded cases matched | 38 / 68 |
| Speedup, call included | nothing to compare |
| Fallback to the original | 0.0% (0 of 68 recorded cases) |
| Switched on | off |
| End state | scaffold: delete the bindings at cut-over |

Note: error messages not compared: 38 recorded errors checked by class only ('record --messages' compares the text too)

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `compile` | 68 | 1.29 s | 23.6 µs | left out: cases do not match |

### Remaining differences

| Cases | Id | Difference |
| ---: | --- | --- |
| 25 | `0048d5b4` | `compile: return vs throw (type)` |
| 5 | `e6132d68` | `compile: return $ (value, whitespace)` |

Measured with `rust-anything report` on AMD EPYC-Genoa Processor, 8 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
