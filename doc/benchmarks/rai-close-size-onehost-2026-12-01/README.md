# How a close grows with the epoch and with the ledger, one host, Dec 1 2026

Six validators on the 8-core M1 laptop, f = p = 1, 1,000 blocks/s, 5% forks, seed 1 unless noted,
`tools/rai/run_gate_b.py --rate 1000 --fork-percentage 5 --epoch-ms <D> --blocks <B> --accounts <B>`.
Close phases per validator from the diagnostics logs (`RAI_LaTeX/tools/close_breakdown.py` functions):
freeze, reconcile, check, agree, install, total = epoch end to installation.

## Epoch size (`epoch-size/`, paper build rai_dsn_anon 192b93b64)

Blocks = 2.5 epochs of load; the close of epoch 1 is the one fully under load (epoch 2 is loaded
while it runs).

| run | epoch | blocks in epoch 1 | epoch-1 close, median over validators |
|---|---|---|---|
| d8-r1000 | 8 s | 7,835 | 886 ms |
| d16-r1000 | 16 s | 15,273 | 1,883 ms |
| d32-r1000 | 32 s | 31,000 | 4,001 ms |

About 0.11-0.13 ms per block; every phase grows. Node memory: 8.5 GB in all at 80,000 blocks.

## Ledger size (`ledger-size/paper-build`, paper build)

8 s epochs, 112,000 blocks (14 epochs of ~7,800 blocks). The median close grows from ~1.0 s
(epoch 1, 17,053 certified entries) to 1.3-1.5 s (epochs 12-13, 102,000-110,000 entries); freeze,
reconcile and install grow with the certified state. Cause (code + profile): every epoch the build
copies the report base (`into_flat_base`, `CertifiedState::over`), clones the predecessor for each
derivation (`derivation_start`), hashes every finalized slot for d_e (`state_hash`), rebuilds the
report base from scratch after a checkpoint fetch, scans every finalized slot for the committee's
frontiers, and writes the whole state to the durable record (`to_bytes`).

## Micro-benchmark (ignored test `close_scaling`, branch rai_state_share)

One epoch of 8,000 fresh finalized blocks over a decided state of N entries (two per account),
single thread, ms. Paper build = the same benchmark on the code of rai_dsn_anon.

| step | paper build 50k / 200k / 800k | rai_state_share 50k / 800k / 3.2M |
|---|---|---|
| install after a fetched checkpoint (report base afresh) | 49 / 180 / 716 | diff path (incremental base) |
| state_hash (d_e) | 9 / 32 / 124 | 0 (kept with the slots) |
| complete_report (freeze) | 20 / 41 / 118 | 17 / 26 / 32 |
| next_report_base (install) | 23 / 46 / 108 | 27 / 56 / 90 |
| frontiers (committee) | 5 / 21 / 91 | 0.4 / 7 / 29 (scan of the kept map) |
| derivation_start (state copy) | 2 / 5 / 19 | 1.3 / 0.4 / 1.4 |
| finalize the epoch's blocks (incl. set hash) | ~2 (no hash) | 16 / 25 / 29 |
| durable record per epoch | to_bytes 1 / 4 / 14 | delta_bytes 3.6 / 5.0 / 6.5 (whole snapshot every 32 epochs) |

## A/B on the 14-epoch run (`ab/`)

rai_state_share 4c9d66243 (state shared in persistent maps, EpochLedger finalized slots in two
layers, LtHash16 for d_e) against the paper build, seeds 1-3, runs alternated on a quiet host.

| build | median close per run (ms) | pooled per-validator close (ms) | p95 latency (ms) | blocks/s |
|---|---|---|---|---|
| paper build | 1,160 / 1,039 / 1,063 | 1,187 | 398 / 284 / 317 | 971-974 |
| rai_state_share | 1,097 / 1,094 / 1,109 | 1,209 | 686 / 285 / 366 | 971-974 |

Earlier variants of the branch (all-persistent EpochLedger) were 6-20% slower; the standard-map
EpochLedger matched the paper build but loses the sharing.

## Durable record as deltas (rai_state_share, after the A/B)

The decided state is written as its change over the previous epoch's, with a whole snapshot every
32 epochs (commit "perf(rai): the durable decided state is written as each epoch's change").
A local run on that build with a validator killed 20 s into the load (`--restart 2:at:20
--restart-down-ms 5000`, 40,000 blocks, 10% forks) settled; the restarted node restored two decided
states and the audit found no conflicting signature.
