# Restarts and a crashing departing member across six regions, rerun on the current build, Dec 1 2026

The set of `gcp-restart-wan-fix-2026-11-23`, run again on the build with every rule added after the
six-validator matrix: the report rule, the keep pass's fallback to early votes and the newcomer rule.
`run_sweep.py --set restart-wan`, RAI only, 45,000 blocks at 2,000 blocks/s, 8 s epochs, f = p = 1
on six seats (one per region: Warsaw, Iowa, Montreal, Las Vegas, Taiwan, Melbourne) plus the Toronto
standby for the committee change (`hosts-r7.txt`). Every signature is logged and audited.

Build: branch `rai_rerun` = the paper build `rai_dsn_anon` 192b93b64 plus the close catch-up fix
(8a8c9265c, as 034e70c96) and the restart-wan harness (a1d108222); rsnano `2287e4a7`, nanospam
`8e63e375`, rustc 1.100.0. Order: repetition 1 of every cell, then 2, then 3. Driver flags as the
Nov 23 set: `--timeout=480:--stall-abort=90:--drain-limit=15:--settle-timeout=600:--fork-grace-stall=180`.

| cell | what happens | runs | blocks/s (Nov 23) | p50 / p95 ms | others' slowest close s (Nov 23) | restarted node back s | audit (correct validators) |
|---|---|---|---|---|---|---|---|
| fork10-restart | PR2 killed 12 s into the load, down 5 s | 3/3 settled | 1,912 / 1,920 / 1,920 (1,920 x3) | 397-400 / 568-597 | 7.0-7.2 (7.3-11.0) | 18.6-24.9 | 0 conflicts in 0.71-0.80 M slots |
| fork5-restart-two | PR1 killed as epoch 2's close starts, PR3 16 s into the load, both down 10 s | 3/3 settled | 1,207 / 1,211 / 1,223 (1,227-1,248) | 386-414 / 604-635 | 31.0-37.6 (30.0-34.9) | (joined the closes) | 0 conflicts in 0.63-0.69 M slots |
| fork5-handoff-crash | PR2 hands its seat to PR6 in epoch 0, killed as its last close (epoch 1) starts, down 30 s | 3/3 settled | 1,068 / 1,072 / 1,084 (1,057-1,076) | 394-417 / 554-583 | 3.1-16.7 (2.9-3.1) | 50-53 (incl. 30 s down) | 0 conflicts in 0.58-0.76 M slots |
| fork5-handoff-crash-byznode | the same with PR5 Byzantine (equivocates, leads every close) | 3/3 settled | 1,059 / 1,059 / 1,064 (1,051-1,066) | 397-512 / 560-6,103 | 4.2-11.1 (43.2-44.0) | 48-51 | 0 conflicts in 0.44-0.70 M slots; PR5 itself 3,354-3,805 |

blocks/s is `confirmation_rate_cps`; "others' slowest close" the largest `first_close_ms`; "back"
the largest `last_close_ms` (the restarted node's). Every run resolved its forked positions
(`fork_grace.outcome = resolved`).

Records keep each run's `result.json`, summary, hosts, node diagnostics and signed-vote logs.
