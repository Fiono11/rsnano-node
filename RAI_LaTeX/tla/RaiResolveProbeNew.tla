---------------------------- MODULE RaiResolveProbeNew ----------------------------
(* Reachability probes for Resolve4_fbfork_new_234_chg4_*: expected VIOLATED.   *)
(* ProbeLateKeep: S_2 keeps nothing, S_3 keeps a side, the position is still    *)
(* open, and every validator is in epoch 4 (the case ThreeGood relies on).      *)
(* ProbeNewSplit: in addition, a newcomer has first-voted the dropped side      *)
(* early in epoch 4 (the split the newcomer rule forbids).                      *)
EXTENDS RaiResolve
ProbeLateKeep == ~(S[2].locks = {} /\ S[3].locks # {} /\ ~Resolved
                   /\ \A v \in C : cur[v] >= 4)
ProbeNewSplit == ~(\E v \in NEWC : fv[4][v] \in Blocks /\ ~sv[4][v]
                   /\ S[3].locks # {} /\ fv[4][v] \notin Kept(3) /\ ~Resolved)
===================================================================================
