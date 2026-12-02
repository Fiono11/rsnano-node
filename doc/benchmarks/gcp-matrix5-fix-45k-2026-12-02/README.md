# Six-seat matrix on the fixed build (Dec 2 2026)

The six-region matrix of the main text (`final-wan-2000`: 12 cells x RAI and pause x 3 reps, 2,000 blocks/s,
45k blocks, the seeds of `gcp-matrix5-45k-2026-11-30`) rerun on the build with the keep pass's early-vote
fallback restricted to positions where the selected reports name a fork.

- **Build:** branch `rai_n12_byzfix` 4610e5cea (node `899d8697`, Byzantine node `c408004d`, client
  `8e63e375`, the client of every earlier matrix); harness `rai_dsn_anon` 720d1f6d8 with the limits of the
  Nov 30 matrix (`--timeout=480 --stall-abort=90 --drain-limit=15 --settle-timeout=600 --fork-grace-stall=30`).
- **Fleet:** six seats (Warsaw, Iowa, Montreal, Las Vegas, Taiwan, Melbourne) and the Toronto standby,
  n2-standard-4 Spot, controller in Warsaw; hosts in every run's `host.txt.gz`.
- **Order:** hardest cells first, RAI reps 1-3, then pause reps 1-3. Dec 2 10:26-16:41 UTC for 71 runs; the
  Montreal seat was preempted before the last run (nofork pause rep 3) started, the driver stopped, and the
  resumed driver ran it at 16:51-16:59. No run failed or was repeated (`driver.log`).
- **Outcome:** 72 of 72 settled with client figures. Estimated spend about $11 (50 GB egress).
- **Against the earlier build without the three rules** (`gcp-matrix4-45k-2026-11-06`, then
  `gcp-matrix3-45k-2026-11-06`, same seeds; the comparison of Section X): RAI p95 lower in 34 of 36 runs,
  slowest close shorter in 33; pause p95 lower and slowest close shorter in all 36.

The paper's figures and numbers come from `RAI_LaTeX/tools/wan_figures.py sections/eval-data/wan
<this record> gcp-matrix4-45k-2026-11-06 gcp-matrix3-45k-2026-11-06 gcp-matrix2-45k-2026-11-05` (Nano from
the last three), `transition_window.py` (with and without `--warsaw`) on this record, and
`close_breakdown.py` on this record's node diagnostics (decompressed).
