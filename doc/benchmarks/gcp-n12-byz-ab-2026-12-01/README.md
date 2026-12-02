# A/B: the keep-pass early-vote fallback at twelve seats (Dec 1 2026)

nofork-byznode, RAI, rep 1 seed every run, twelve seats across six regions (the fleet of
`../gcp-matrix-n12-fix-45k-2026-12-01`), limits of the Nov 16 matrix. Runs in time order:

| dir | build | blocks/s | p50/p95/p99 ms | slowest member's finalization p50 | epochs | egress |
|---|---|---|---|---|---|---|
| old | Nov 16 build (a0181c9b) | 1903 | 480/1272/1677 | 0.46 s | 5 | 2.4 GB |
| new | paper build 720d1f6d8 (ae672a37) | 1928 | 561/2307/2799 | 10.3 s | 15 | 11.6 GB |
| nf1 | paper build without the fallback (0898680ee, 3d9b34bf) | 1945 | 433/670/769 | 0.41 s | 5 | 2.2 GB |
| new2 | paper build | 1937 | 424/649/803 | 0.41 s | 5 | 2.1 GB |
| nf2 | without the fallback | 1936 | 435/675/751 | 0.42 s | 5 | 2.2 GB |
| old2 | Nov 16 build | 1937 | 428/635/700 | 0.41 s | 5 | 2.2 GB |
| new3-new5, nf3-nf5 | | stopped (user); new3 was cut mid-run and is not kept | | | | |

The paper build's first matrix run of this cell (not kept here) spiralled too: 1254 blocks/s, p95 6.0 s,
~17 epochs, 23.5 GB. In the bad runs three members (PR2 Montreal, PR3 Las Vegas, PR4 Taiwan) held
~12.7k instances at the epoch gate from epoch 3 and installed checkpoints late; committees were identical
everywhere (the newcomer rule was not involved). The runs have no forks (49,049 blocks on every node,
one per position), so the fallback was locking unforked blocks. Fix: `rai_n12_byzfix` 4610e5cea.
