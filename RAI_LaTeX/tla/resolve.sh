#!/bin/sh
# Termination at a forked position (RaiResolve), N = 4.
#  *_sim: random simulation of Spec (every pattern of good epochs)
#  *_23:  Spec23, exhaustive, an arbitrary fork epoch followed by two good epochs
# The _23 runs use deadlock checking: a state where a good epoch can never be left would be reported.
J=${TLA2TOOLS:-../tla2tools.jar}
run(){ c=$1; shift; /usr/bin/time -p java -XX:+UseParallelGC -Xmx10g -cp "$J" tlc2.TLC -workers auto -metadir /tmp/tlc-$c "$@" -config $c.cfg RaiResolve.tla > out_$c.txt 2>&1; echo "$c: $(grep -E 'violated|No error|Deadlock|distinct states found|^real' out_$c.txt | tr '\n' ' ')"; }
# `resolve.sh fb`: the keep pass with the fallback to early votes (num counts per worker).
if [ "${1:-}" = fb ]; then
  run Resolve4_fb_early
  run Resolve4_fb_23
  run Resolve4_fb_sim -simulate num=4000000 -depth 150
  run Resolve4_fb_234
  exit 0
fi
# `resolve.sh ghost`: RaiResolveGhost, a third block only the Byzantine validator holds. Without the body
# condition ThreeGood (N=4) and TwoGood (N=6, simulation) fail; with it (_fix) they hold.
if [ "${1:-}" = ghost ]; then
  runm(){ m=$1; c=$2; shift 2; /usr/bin/time -p java -XX:+UseParallelGC -Xmx6g -cp "$J" tlc2.TLC -workers 2 -metadir /tmp/tlc-$c "$@" -config $c.cfg $m.tla > out_$c.txt 2>&1; echo "$c: $(grep -E 'violated|No error|Deadlock|distinct states found|^real' out_$c.txt | tr '\n' ' ')"; }
  runm RaiResolveGhost ResolveGhost4_early
  runm RaiResolveGhost ResolveGhost4_early_fix
  runm RaiResolveGhost ResolveGhost6_two -simulate num=2000000 -depth 150
  runm RaiResolveGhost ResolveGhost6_two_fix -simulate num=250000 -depth 150   # recorded run: three workers, 750,000 traces
  exit 0
fi
# `resolve.sh held`: RaiResolveGhost with ZHELD, a third block the correct validators hold but can never vote
# (an invalid sibling). KEEPMODE "any" keeps it: ThreeGood fails (N=4). "late" refuses it but lets its settled
# vote stop the early fallback: TwoGood fails (N=6, simulation). "keepable" (the paper's rule) holds both.
if [ "${1:-}" = held ]; then
  runm(){ m=$1; c=$2; shift 2; /usr/bin/time -p java -XX:+UseParallelGC -Xmx6g -cp "$J" tlc2.TLC -workers 2 -metadir /tmp/tlc-$c "$@" -config $c.cfg $m.tla > out_$c.txt 2>&1; echo "$c: $(grep -E 'violated|No error|Deadlock|distinct states found|^real' out_$c.txt | tr '\n' ' ')"; }
  runm RaiResolveGhost ResolveGhost4_held_any
  runm RaiResolveGhost ResolveGhost6_held_late -simulate num=2000000 -depth 150
  runm RaiResolveGhost ResolveGhost4_held_fix
  runm RaiResolveGhost ResolveGhost6_held_fix -simulate num=250000 -depth 150
  exit 0
fi
# `resolve.sh fbfork`: the fallback only where the selected reports name both blocks (FORKONLY, the
# prototype since 4610e5cea). TwoGood is expected to fail (_two); ThreeGood and TwoGoodKept to hold.
if [ "${1:-}" = fbfork ]; then
  run Resolve4_fbfork_early_two
  run Resolve4_fbfork_early
  run Resolve4_fbfork_23
  run Resolve4_fbfork_new_23
  run Resolve4_fbfork_new_good
  run Resolve4_fbfork_234
  run Resolve4_fbfork_sim -simulate num=500000 -depth 150
  exit 0
fi
# `resolve.sh new`: a committee change after the fork epoch (newcomer rule on / off).
if [ "${1:-}" = new ]; then
  run Resolve4_new_23
  run Resolve4_new_23_norule
  run Resolve4_new_good
  exit 0
fi
run Resolve4_norules_sim -simulate num=3000000 -depth 120
run Resolve4_norules_23_sim -simulate num=2000000 -depth 100
run Resolve4_rules_sim -simulate num=20000000 -depth 150
run Resolve4_rules_23_ProbeOneGood
run Resolve4_rules_23_ProbeGood23
run Resolve4_rules_23
