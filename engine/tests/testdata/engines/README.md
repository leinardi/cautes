# Engine fixtures

What the engines wrote, byte for byte, for the parsers of `engine::driver`
(`engine/tests/parsers.rs`). The hooks that tidy files leave `testdata/` alone; the OpenDCDiag
logs are YAML but named `.log`, so that the YAML hooks do not rewrite or reject them.

| File | What | Source |
| --- | --- | --- |
| `mlucas-pass.jsonl` | Two passes of the 64K self-tests, all passed | `Mlucas -fft 64 -iters 1000 -cpu 2 -shift 0 -loop 2 -report …`, AVX2 build of the Mlucas module's commit and patches, development machine, 2026-12-20 |
| `mlucas-roundoff.jsonl` | One pass at 16K: two radix sets passed, one rejected for its round-off with a residue that matched the reference | `Mlucas -fft 16 -iters 1000 -cpu 2 -shift 0 -loop 1 -report …`, as above |
| `mlucas-halted-carry.jsonl` | A halt with `ERR_CARRY` in the second pass, and the stop | The same build with a fault injected by hand into the carry of radix set 1, `-fft 64 … -loop 0` |
| `mlucas-halted-roundoff.jsonl` | A halt with `ERR_ROUNDOFF` | As above, a fatal round-off forced in radix set 3 |
| `mlucas-wrong-residue.jsonl` | A wrong residue, `ERR_INCORRECT_RES64` | As above, a wrong residue forced in radix set 2 |
| `mlucas-truncated.jsonl` | `mlucas-pass.jsonl` cut in the middle of its sixth line | Cut by hand |
| `opendcdiag-pass.log` | A passing run: 149 tests passed, one skipped, `exit: pass` | `opendcdiag --cpuset=2 -T 1s -Y -o - --retest-on-failure=0 -e eigen_gemm_double14 -e zlib`, Devel Flatpak, development machine, 2026-12-04 |
| `opendcdiag-skip.log` | Every test skipped, exit status 0 and `exit: pass`: a run that proves nothing | `opendcdiag --cpuset=2 -T 1s -Y -o - --max-test-count=2 -e ifs -e ifs_array_bist --disable=mce_check --disable=smi_count`, as above |
| `opendcdiag-fail.log` | A failure with a data miscompare on logical CPU 1, then its retests, `exit: fail` | Spike 1c, `fault-injection/opendcdiag/mem/trial043/run.yaml` (same commit, host build) |
| `opendcdiag-cut.log` | `opendcdiag-pass.log` cut in the middle of the `result` line of its 40th entry | Cut by hand |
| `garbage.txt` | Lines of the right shape with wrong values, and lines of no shape | Written by hand |

The worker's fixture is its golden file, `ramtest/tests/golden/session.jsonl`, read where it is.
