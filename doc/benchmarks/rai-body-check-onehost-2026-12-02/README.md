# Body condition in the prototype: one-host checks (Dec 2 2026)

`tools/rai/run_gate_b.py <dir> --allow-busy --rate 1000 --blocks 30000 --accounts 30000
--fork-percentage 10 --byzantine-node equivocate,conflicting,equivocate
--byzantine-leads-close --fork-grace 120 --min-closed 3 --timeout 240 --settle-timeout 120 --seed 1`

Six validators on one host, f = p = 1, 8 s epochs. The host had a busy Chrome
helper (`--allow-busy`), so these are correctness checks only, not performance.
Logs over 100 kB are gzipped.

| Run | Build | Result |
|---|---|---|
| `fork10-byznode-1000-nofinalexclusion` | ce67a50be | **failed**: epoch 1 never closed; two correct reports named fork losers no node held any more (`EPOCH_REPORT_BODIES_MISSING`) |
| `fork10-byznode-1000-noerasedbodies` | + final-chain exclusion | settled, but epoch 4 never closed and 54 forked positions stayed open: early-voted fork candidates whose election had left the AEC, held by nobody |
| `fork10-byznode-1000` | + bodies of erased fork candidates kept | **settled**, forks resolved (0 open after the grace), closes median 3.6 s, max 3.9 s, 969 blocks/s; 3 transient missing-body lines |

The checks guard against a Byzantine vote for a withheld or invented block; none of
the paper's runs contains one. These runs check only that the prototype's
implementation of the checks does not hold correct closes back: a correct validator
must keep the bodies of the blocks it voted, fork candidates included.
