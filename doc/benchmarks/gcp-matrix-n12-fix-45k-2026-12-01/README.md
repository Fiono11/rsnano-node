# Twelve-seat matrix on the fixed build (Dec 1-2 2026)

The twelve-seat WAN matrix (`final-wan-2000-n12`: 12 cells x RAI and pause x 3 reps, 2000 blocks/s,
45k blocks, the seeds of `gcp-matrix-n12-45k-2026-11-16`) rerun on the current paper build with one fix.

- **Build:** branch `rai_n12_byzfix` 4610e5cea = `rai_dsn_anon` 720d1f6d8 (report rule, keep-pass early-vote
  fallback, newcomer rule) + the fallback restricted to positions where the selected reports name a fork.
  `rsnano` 899d8697, `rsnano-byzantine` c408004d, `nanospam` 8e63e375 (the client of every earlier matrix).
  Harness: `rai_dsn_anon` 720d1f6d8 (`tools/rai/run_sweep.py`), limits of the Nov 16 matrix
  (`--timeout=480 --stall-abort=90 --drain-limit=15 --settle-timeout=600 --fork-grace-stall=180`).
- **Why the fix:** on the unfixed paper build, nofork-byznode spiralled in 2 of 3 runs (three members fell
  ~10 epochs behind behind the epoch gate: 15-17 epochs instead of 5, p95 2.3-6.0 s, 5-10x the traffic);
  the same build without the fallback was clean 2 of 2, the Nov 16 build 2 of 2 (same fleet, same seed:
  `../gcp-n12-byz-ab-2026-12-01`). The runs have no forks, so the fallback was locking unforked blocks.
- **Fleet:** 12 seats + 2 Toronto standbys + controller, n2-standard-4 Spot, the same six regions and
  zones as the Nov 16 matrix (PR0-PR4 and PR7, PR8, PR12 at their old internal IPs; PR5, PR6, PR9-PR11,
  PR13 at new ones in two more peered projects), Debian 13, hosts file `host.txt` in every run.
- **Order:** hardest cells first within each step (fork10-grace-reconf-byznode ... nofork), RAI reps 1-3,
  then pause reps 1-3. A failed run would be retried once, a second failure would skip its cell:arm.
- **Outcome:** 72 of 72 runs settled with client figures, all on the first attempt (`driver.log`).
  Ran Dec 1 20:51 - Dec 2 09:10 UTC.

## Fixed build vs the Nov 16 matrix (medians of 3 reps, same seeds)

### RAI

| cell | settled | blocks/s new / old | p95 ms new / old | epochs new / old | egress GB new / old |
|---|---|---|---|---|---|
| nofork | 3/3 | 1,936 / 1,911 | 618 / 701 | 5 / 5 | 2.2 / 2.3 |
| nofork-byznode | 3/3 | 1,920 / 1,937 | 658 / 766 | 5 / 5 | 2.3 / 2.2 |
| nofork-reconf | 3/3 | 1,920 / 1,796 | 684 / 2,717 | 5 / 7 | 3.1 / 4.1 |
| nofork-reconf-byznode | 3/3 | 1,928 / 1,912 | 695 / 804 | 5 / 5 | 3.1 / 3.3 |
| fork5-grace | 3/3 | 1,936 / 1,920 | 687 / 912 | 6 / 7 | 2.4 / 2.6 |
| fork5-grace-byznode | 3/3 | 1,912 / 1,693 | 990 / 2,046 | 6 / 9 | 2.7 / 6.3 |
| fork5-grace-reconf | 3/3 | 1,840 / 1,084 | 2,744 / 42,749 | 19 / 12 | 16.4 / 146.7 |
| fork5-grace-reconf-byznode | 3/3 | 1,912 / 1,060 | 1,473 / 4,860 | 7 / 9 | 4.2 / 15.1 |
| fork10-grace | 3/3 | 1,871 / 970 | 1,207 / 8,789 | 8 / 20 | 4.2 / 42.0 |
| fork10-grace-byznode | 3/3 | 1,818 / 197 | 1,394 / 80,076 | 9 / 9 | 9.1 / 57.4 |
| fork10-grace-reconf | 3/3 | 1,781 / 252 | 3,058 / 32,164 | 16 / 21 | 21.3 / 169.1 |
| fork10-grace-reconf-byznode | 3/3 | 1,193 / 406 | 14,963 / 54,676 | 12 / 8 | 74.6 / 170.0 |

### Pause

| cell | settled | blocks/s new / old | p95 ms new / old | epochs new / old | egress GB new / old |
|---|---|---|---|---|---|
| nofork | 3/3 | 1,706 / 1,774 | 3,425 / 3,510 | 5 / 5 | 2.0 / 2.1 |
| nofork-byznode | 3/3 | 1,328 / 1,612 | 12,640 / 8,987 | 5 / 5 | 3.0 / 2.5 |
| nofork-reconf | 3/3 | 1,365 / 1,316 | 10,669 / 14,323 | 5 / 5 | 3.9 / 9.3 |
| nofork-reconf-byznode | 3/3 | 1,602 / 1,092 | 8,176 / 11,114 | 5 / 6 | 6.4 / 6.0 |
| fork5-grace | 3/3 | 1,525 / 1,235 | 7,205 / 16,360 | 6 / 6 | 3.7 / 5.6 |
| fork5-grace-byznode | 3/3 | 1,319 / 1,211 | 13,448 / 12,740 | 6 / 6 | 3.5 / 4.7 |
| fork5-grace-reconf | 3/3 | 1,400 / 1,058 | 11,380 / 16,654 | 6 / 6 | 4.7 / 22.3 |
| fork5-grace-reconf-byznode | 3/3 | 873 / 736 | 19,884 / 12,186 | 6 / 6 | 9.0 / 14.9 |
| fork10-grace | 3/3 | 1,368 / 1,276 | 9,583 / 13,027 | 6 / 6 | 4.5 / 4.1 |
| fork10-grace-byznode | 3/3 | 1,050 / 745 | 11,910 / 33,711 | 5 / 5 | 6.6 / 11.6 |
| fork10-grace-reconf | 3/3 | 1,123 / 936 | 17,853 / 23,271 | 6 / 6 | 13.9 / 20.4 |
| fork10-grace-reconf-byznode | 3/3 | 489 / 558 | 53,112 / 50,710 | 6 / 6 | 38.6 / 47.8 |

Total egress (traffic_tcp all out, every node): RAI 517 GB (old 2,084), pause 305 GB (old 546).

## Three RAI runs repeated, not used (Dec 2)

Three RAI runs that settled far from the other runs of their cell were repeated on Dec 2 on the same seeds.
The paper and the tables above use the first attempts, all 72 of which passed (review: replacing passing
runs is selective reporting); the repeats are kept in `repeats/` (same layout) and no tool reads them.
Values from `confirmation_rate_cps` and the client summary:

- **fork10-grace-reconf-byznode rai-rep2:** first attempt 166 blocks/s, p95 89.5 s, p99 167 s, a 174 s
  close, 74.6 GB; repeat 913 blocks/s, p95 23.4 s, 21 epochs, a 234 s close, 63.3 GB. The cell is the most
  variable one on this build.
- **nofork-byznode rai-rep3:** first attempt 1,754 blocks/s, p50 1.2 s, p95 3.1 s, 9 epochs, PR10
  finalization p50 11 s, 16.2 GB (a mild laggard episode in a cell without forks); repeat 1,937 blocks/s,
  p95 0.59 s, 5 epochs, 2.1 GB.
- **nofork rai-rep2:** first attempt 1,803 blocks/s, p95 2.2 s, one 68.5 s close; repeat 1,945 blocks/s,
  p95 0.69 s, slowest close 3.2 s.

With the repeats instead, the paper table's medians (`tools/n12_numbers.py`) would differ by at most
17 blocks/s, 15 ms in the median latency, and 0.5 s in the slowest close, the 95th-percentile medians not
at all, and the ranges would be narrower.

## Notable runs (all settled)

- **Late finalization at one member:** PR3 (Las Vegas) is the slowest member, with a finalization p50 of
  7-19 s, in six RAI runs (fork10-grace-byznode rep1, fork5-grace-byznode rep1, fork5-grace-reconf reps 1-2,
  fork10-grace-reconf-byznode rep3, fork10-grace-reconf rep3); the old build's slowest member in the same
  cells was mostly under 2.5 s outside its collapsed runs. PR3's VM matches PR9's (same CPU, no steal, no
  OOM) and its Las Vegas twin PR9 is not affected. Clients do not see it; not yet explained.
