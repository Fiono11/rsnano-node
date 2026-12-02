#!/bin/sh
# usage: ./run.sh RaiClose Close_TRUE_3
exec java -XX:+UseParallelGC -Xmx6g -cp ../tla2tools.jar tlc2.TLC -deadlock -workers auto -metadir /tmp/tlc-$2 -config $2.cfg $1.tla

# Overlap without the gate (R6), and without both the gate and the cross-epoch guard.
# ./run.sh RaiOverlap Overlap_noGate; ./run.sh RaiOverlap Overlap_noGateCross
