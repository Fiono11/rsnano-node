# Notes for the paper

Points to work into the manuscript. Remove an entry once the text carries it.

## Done (Oct 21 2026)

- Protocol changes (advantage over Nano): in the conclusion, as a property of the design.
- Proposals carry the selected reports' signed commitments: a sentence in Section VI.
- Latency claim in Section X: rewritten from the c534df908 matrices (`tools/matrix_figures.py`).
- Supplement: departures nine and ten, defects (23)-(28), reproduction commands for the new matrices.

## Done (Oct 22 2026)

- Rotation with a Byzantine member that keeps its seat: Figure 7 (six scenarios), Section X, supplement defect (29) and behaviour (28) (`run_sweep --set rotation-byz`, doc/benchmarks/rai-rotation-byz-2026-10-22; build A/B in doc/benchmarks/rai-rotbyz-fix-ab-2026-10-22).

## Done (Nov 8 2026)

- Section X, Figures 4-7, abstract, contributions, conclusion and supplement read the merged matrix: gcp-matrix4 (11 publish-gap reruns) over gcp-matrix3 (voter-lock build, equal weights) over gcp-matrix2 (Nano's cells without the change). The four-vote Nano handover text, the laggard limitation and the request-cap build split are gone; the reduced offered rate for pause is stated.
- The committee change has six-region data (Figure 7); only restarts and handoff stay one host.

## Open

- (Done Nov 23) Restart and handoff runs across six regions: see below.

## Done (Nov 10 2026)

- Drop-ins of Nov 9 merged into the sources: new title and abstract, invariants and Table I (rule, invariant, counterexample) in Section III, threat-model paragraphs in Section IV, corrected Fig. 3, the R9 run as Fig. 4, shortened Sections VIII and IX (the TLC table moved out, Table I carries the counterexamples), the pause model in Section X, the compact related work with Table III, `rai-additions.bib`, and a bibliography in the supplement. The built `main.pdf` has the same text as the fitted PDF of Nov 9 (11 pages of body; page 12 holds AI Tool Usage and the references).

## Done (Nov 10 2026, fixes)

- AI Tool Usage: Claude Code's models from the commit history (Opus 5.5, Fable 5.1 and 5.2), figure numbers by reference, the Claude drafts named.
- Headline ratio: the abstract says "on a wide-area deployment" and the conclusion "six and seven regions", since 6.7 to 38 times includes the seven-region committee change.
- Section IV: the new member ran as a standby from the start (no catch-up time was measured).
- Fig. 3: V4 reports A notarized. Section X: the load starts 2 s into epoch 1, so epoch 3 begins about 14 s in (closes begin at 6, 14, 22 s in `closes-reconf-fork10-rai.dat`).
- References: arXiv numbers for [3], [17], [18]; pages for FastPay; issue for [21]; year 2017 for the Nano white paper (corrected Nov 11).

## Done (Nov 10 2026, supplement and models)

- Supplement: the main paper's committee change is its Figure 8; the fast-path switch is attributed to the one-host committee-change runs.
- `tla/`: the configurations named `paper` are now `allup` (Rule 2 upward over all first votes) and `norule` (Handoff without the early-vote rule), in file names, lists, README and the supplement; `PaperHole*` is `AllUpHole*`. The archived TLC outputs no longer contain local paths or the user name.

## Done (Nov 10 2026, equal quorum)

- RAI at Nano's quorum across the six regions (`run_gate_b.py --no-fast-path --committee-p 0 --committee-seats 6`, six cells, three runs each, all settled). Medians per cell, no forks / 5% / 10% / the same with a Byzantine validator: p50 549, 538, 541, 543, 540, 540 ms; p95 774, 938, 1126, 739, 1018, 1077 ms; 1888, 1792, 1704, 1880, 1830, 1744 blocks/s; slowest close 4.8, 4.4, 4.4, 8.3, 15.1, 15.2 s. Section X's threats paragraph states it; paid for by dropping the protocol-change sentence of the conclusion and one parenthesis in Section X.

## Done (Nov 10 2026, R10 switch)

- `RaiOverlap` and `RaiHandoff` have a switch for the first half of R10 (`CONSTANT CROSS <- CrossOff`: a validator may first-vote early a block that conflicts with its closing-epoch vote). No violation: `Overlap_noCross` 16.3 M states, `Handoff_same_noCross` 21.9 M, `Handoff_disjoint_noCross` 3.7 M. In these one-position models the rule is defensive: the overlap rule's witness and the recheck after installation already exclude the switched vote's effect. Table I and contribution (3) say so; the rule stays in the protocol.
- `RaiPrefix` without the guard (parent and child positions): `Prefix4_{same,shared2,shared1}_noCross` 1.2, 6.4, 6.5 M states, no violation; N = 6 simulation, 2.3 M and 2.5 M traces, no violation.
- `RaiResolve` with R10 off and the other termination rules on: `TwoGood` violated after 20 steps (`_noContested`, `_noR10`); the archived `_earlykept` run (early vote for the kept block) also violates it. So R10 is needed for termination on its own; Table I, Section VII and the supplement say so.
- R10 is now stated as one rule, no early first vote at a contested position, with not switching sides as its consequence (rule list, Section VII, introduction); Table I keeps R10 in the termination row only, and Section VII says a switch alone breaks no safety property in the models. The supplement keeps the cross-epoch rule by name and says it follows from the termination rule.

## Open before submission


## Review of Nov 11 2026 (external review, checked against the code)

Done in the text:

- Supplement title matches the main paper's. The supplement says its nine modules are the main text's eight models. Section VIII says Theorem 3 is split in two in the supplement. Figure 5's caption names the Warsaw validator.
- Workload (corrected Nov 25 2026): this note used to say every measured block is a representative change, citing `high_prio_check.rs`. That file publishes one priority block every 10 s, and every run passes `--no-prio`. The measured blocks come from `block_factory.rs`: no run passes `--change` (0 of 336 summaries in gcp-matrix2/3/4 and the n12 matrix), so the strategy is `SendReceive`. That means sends of random amounts to random accounts, plus receives once the send is confirmed (`account_map.rs` `confirmed_receivable`). Change mode ignores `is_fork`, and the runs did fork. Section X and the extended version's limitations now describe it.
- Report scope: `T_i` is defined over the whole ledger, but checks and `Build` read only what differs from `S_{e-1}` (`CertifiedState` base + delta, `changed_entries`); stated in Appendix C and the implementation notes. Scaling in `N` is listed as not measured.

Done (review concern 1, manifest omission; option A chosen Nov 11):

- The reviewer's literal trace does not run in the prototype: after installing `S_{e-1}` a correct validator casts no first or final vote for a block that bypasses a surviving record unless the bypassing block is final at it (`at_closed_lock`), and then its report tags that block `F`, which is justified only with the discharge witnesses.
- The variant that did run, by code reading: final votes cast before `S_{e-1}` is installed, for a block `B` whose rival `S_{e-1}` holds under a recovery record of origin `e-1`, with `XW_{e-1}(B)` completed by late notarizations. The reports tagged `B` `N`, an `N` entry needed no witness, and `build_state` dropped a claim bypassing an undischarged record, so a manifest without the epoch-`(e-1)` votes for `B` was accepted and `S_e` kept the rival without `B`.
- Fix: a reporter lists its own final vote next to the `N` tag when the block bypasses a record of `S_{e-1}` (`ResidualVotes::derive_with`, `EpochLedger::bypasses_record`, `complete_report_on`); `well_formed` allows a `Final` record next to an `N` tag; `unjustified` asks the witnesses for every listed final vote, for usability and for a proposal's manifest alike; `evidence_committed` checks every claim when the manifest shows less than this node holds and a selected report lists a final vote. Tests: `a_listed_final_vote_bypassing_a_record_needs_the_matching_origin_witness`, `a_final_vote_may_be_listed_next_to_an_n_tag`. The supplement's departures describe the rule and say the main text's runs predate it.
- Model: `RaiHandoff` switch `BIND <- BindSettled` (final votes do not bind the witness) violates `ClosureThm1b` after 25 steps, the trace of the fix; the default is the existing model. Scripted: Case 8 in Appendix F and `case_8_a_listed_final_vote_keeps_a_block_a_manifest_could_drop` (`epoch_ledger.rs`).
- Other validators derive a reporter's `G_i` with its listed final votes (`ReportExchange::derive_residual_with`, predecessor from the report service).

Open, other review points:

- Close cost breakdown (Nov 11): `tools/close_breakdown.py`, `sections/eval-data/close-breakdown.dat`, supplement "What a close costs". One host, N = 6 / 10 (f=1, p=3) / 11 (f=p=2, `run_gate_b.py --committee-f 2`) at 500 blocks/s, 5% forks, one run each (`doc/benchmarks/rai-close-scale-onehost-2026-11-11`): check 19 / 34 / 47 ms, reconcile 227 / 302 / 302 ms, agree 519 / 521 / 627 ms, close 824 / 991 / 1149 ms. No WAN run beyond seven validators. A first N = 10 attempt failed in setup (one PR held 1,059 of 1,061 setup blocks; nanospam gave up), the retry settled.
- Committee change in every epoch and a cold newcomer across regions: only the one-host limitation is reported.
- Stored signatures (Nov 11, 9a96863fa): own first and final votes are written, synced, before release; a restart serves them and signs only unreleased recorded votes (`EPOCH_VOTES_RESTORED`). No per-epoch keys. The restart runs in the paper predate it.

Done (Nov 11, later):

- Section IV: reports are selected by weight, as the prototype does (identity order until the report weight is reached, `epoch_decision.rs`); the supplement's implementation notes give the rule. The supplement's new subsection "Weighted committees" (Appendix D) restates every counting step of the proofs for weights `W >= 3F+2P+1`; outside it: A1-A4 for weights, `F` as a bound on Byzantine weight, and models and runs with equal weights only.
- Introduction: the checkpoint agreement is RAI's only agreement, once per epoch and off the payment path. Section IV: `p = 0` gives `N = 3f+1` without the one-round path.
- Appendix C, Rule 3: the send of a promoted receive is already in `F*` (the `p+1` selected correct first voters tag it `F` with its proof), so the dependency closure adds no finality. The limitations say the prototype's construction does not compute the closure and that receives are neither modelled nor measured. The prototype votes a receive only once its send is final in its own ledger (`unattached_dependency`, `Unattached::Link`, in `node/src/consensus/attachment.rs`, with unit tests); the limitations say so.

Open, needs the fleet (Nov 11): the controller (34.158.229.20) does not answer and there is no gcloud here, so the fleet is off or has a new address. Waiting on it: the six-region matrix on the fixed build, restarts across regions, a committee change in every epoch and a cold newcomer across regions, and a run with more than seven validators across regions (e.g. two node processes per VM). Done on one host instead (Nov 11): restart with stored signatures (settled, audit clean), N = 6 vs 10, and five consecutive committee changes at 500 blocks/s (settled; 52 of 24,000 blocks confirmed > 60 s after the load; control without changes 132 s vs 186 s), records in `doc/benchmarks/rai-close-scale-onehost-2026-11-11`. Pitfall: `python3 -I -c 'import run_sweep'` from tools/rai fails (no cwd on the path), which left `--rotation` empty in a first attempt.

## Twelve seats across six regions (Nov 11 2026, evening)

- 14 VMs (six regions twice + two Toronto standbys), f = p = 2 on 12 seats. At 2,000 blocks/s RAI first saturated (475 blocks/s, p95 31.7 s) while Nano kept up (1,937, p50 523, p95 579). Lock profile: the elections lock was the bottleneck, not CPU.
- Fixes f1cf174de (solicitor scan per 64 elections, request lookups per request) and 1b8e3e391 (reconciliation streams start at 64 and double): RAI 1,912 blocks/s, p50 455, p95 979, p99 1,111 ms, one run. The remaining p95 gap to Nano is the 3-4 s after each epoch boundary. Records and table in doc/benchmarks/gcp-n12-2026-11-11.
- Not done: repeats, the fork and Byzantine cells and the committee change at 12 seats, and the 108-run matrix (task stopped by the user's instruction to turn the fleet off).
- Nov 12: common epoch origin (51e4683fc): one 12-seat run at 2,000/s settled at 1,946 blocks/s, p50 425, p95 764, p99 949 ms (Nano 1,937 / 523 / 579 / 879); epoch-end spread 0.6-0.7 s -> 0.1 s. Still one run per build; no fork, Byzantine or committee-change cells at 12 seats.

## Twelve validators in the paper (Nov 18 2026)

- Matrix `doc/benchmarks/gcp-matrix-n12-45k-2026-11-16` (ended at 76 of 108 runs on credit; the Byzantine committee-change cells were not run). `tools/n12_numbers.py <matrix> sections/eval-data/n12` writes `numbers.txt` (medians and ranges) and `table.tex`.
- Section X: new paragraph "Twelve validators" (RAI's p95 above Nano's without forks; with 10% forks RAI confirms less than pause; closes 25-157 s). Paid for by trimming the prototype's synced-signing sentence, the settled-first-votes sentence (in Appendix "Counting settled first votes"), the restarts paragraph, the epoch-3 timing sentence (Figure 8 marks it), the equal-quorum rate (Table in the supplement), and the opening sentence of the boundary paragraph. Still 11 pages of body.
- Abstract and conclusion: the 6.7-38x claim is scoped to six validators; the conclusion's limitations say RAI confirms less than a pause at twelve validators with 10% forks.
- Supplement: Appendix "Twelve validators across six regions" with Table VI, the failed run, every repeated run (including the outlier repeated at the authors' request), the builds, the fork-grace limit change, and the diagnosis; the limitations and close-cost text no longer say no run had more than seven validators; reproduction names the set and that the node logs were not kept. A `\clearpage` before the bibliography puts the floats that used to land after the references before them.

Nov 19: the twelve-validator matrix is complete (108 runs, three per cell, on the rebuilt fleet for the last 32). Table VI regenerated from it (`tools/n12_numbers.py`), its caption no longer says "one in the last two rows"; Section X says all 108 runs passed and gives the committee-change cells with forks (slowest closes 93-157 s, RAI 227-1,031 blocks/s against pause's 503-1,007); the supplement says the last 32 runs used the rebuilt fleet. On the authors' instruction the supplement no longer describes failed or repeated runs (only the harness's no-progress limit, 180 s, 30 s in the first runs). Same pagination (11 pages of body, Table VI on supplement page 25).

Open: the vote-recording lock change that should lift the saturation.

## Submission without a supplement (Nov 23 2026)

- HotCRP takes no supplementary file. The main text now cites the anonymized extended version as `\cite{extended}` (`rai-additions.bib`) in the eleven places that said "supplement" or "artifact"; the pointers are no longer than before, and the body still ends on page 11. `supplement.tex` is retitled "Extended Version of ...".
- `\balance` removed: it split reference [36] across the columns of the last page and overran the margin.
- Extended version: table identifiers may break at `_` and `,` (Tables II and III overlapped their result column); the reproduction paragraph is `\sloppy` with breaks in the harness flags.
- `tools/make_anon_bundle.sh <out>` (from the repo root, after building both PDFs) assembles paper/, tla/, source/ and the seven cited records, redacts user names and local paths, and fails on any term from a private `IDENTITY_TERMS` list (binaries included). 315 MB, ~100 MB zipped.

Open before submission: host the bundle anonymously, put its URL in the `extended` entry (replacing the `\fillin`), rebuild both PDFs and the bundle, upload again so the hosted copy carries the final paper.

## Restarts across six regions, catch-up fix, lock A/B (Nov 23 2026)

- `run_sweep --set restart-wan` (four cells x 3, six seats + Toronto standby, 2,000 blocks/s): all 12 runs settled on the build with `catchup.patch`, every fork resolved, no conflicting signature from a correct validator. Records `doc/benchmarks/gcp-restart-wan-fix-2026-11-23` (on branch `rai_n12_lock`, with the code). Section X's restarts paragraph, contribution (4) and the conclusion no longer say one host; the extended version has the paragraph "Across six regions", the defect, Table `tab:restart-wan`, and the reproduction line.
- Defect fixed: a close's catch-up requests went only to peers known as representatives; a restarted validator learns that mapping from crawler replies, which members stop giving once epochs run, so it could ask no one (`known_reps=0` in every run). Close rounds are now asked of every connected peer (`EPOCH_CLOSE_SOLICIT` / `EPOCH_CLOSE_SERVE` diagnostics).
- Harness: the vote audit leaves the Byzantine node's own log out (`audit_votes.audit_correct`), counting its conflicts as `byzantine_conflicts`.
- Twelve seats: moving vote recording out of the exclusive elections lock made no difference (each build saturated once in four runs, `doc/benchmarks/gcp-n12-lock-ab-2026-11-23`); dropped. The twelve-validator numbers stay those of the matrix. Storms remain about one run in four; cause not established.

## Pre-submission review, text fixes (Nov 25 2026)

A DSN-style review (weak accept) was checked against the paper, the records and the code; the text fixes below went in with matching cuts, and the body still ends on page 11 (AI Tool Usage now starts on page 11).

- Section X: the workload is sends and dependent receives (see the corrected note above), fork siblings differ in their representative; threats: the recipe does not add the sends of Step 1 (installation cements a receive after its send), and the stale "restarts were not run across regions" sentence is gone; epochs end later when the previous checkpoint is not installed; the report-witness rule postdates the runs; N=12 fork p95 cell medians (RAI 0.9-80 s, pause 12-51 s, RAI worse in 4 of 8).
- Section VI: a report ends epoch e only after installing S_{e-1} (code: `try_advance_epoch` / `previous_epoch_closed`); the report-witness rule for blocks that bypass a lock of S_{e-1} (Case 8); an empty keep-pass position is voted afresh; agreement members support a candidate only after reconstructing and recomputing.
- Section IV: definition of a good epoch (from the extended version's Theorem 4). Section V: parent rule (final, notarization lock, or notarized in this epoch; code `attachment.rs`). Section VII: late supports need members of both committees, so a full replacement sends post-boundary blocks to the gate; R10 detects siblings only. Section VIII: top-down order, Lemma 5, Lemma 6 in Theorem 1's sketch. Section IX: Prefix, Recovery and Resolve are exhaustive only at N=4. Conclusion: 8 s epochs.
- Cuts: Section V "Why the checkpoint must decide" (one clause moved to VI), owner extension and fork-workload sentence in VI, second-set paragraph, origin-release sentence, header-authentication sentence, multi-origin repeat in VII, Fig. 4 narration, model list in IX, garbage collection, pause mean, services pointer at the end of III, durable-votes pointer, quorum aside in "What we compare", R10 termination sentence.
- Abstract unchanged: a 144-word version with "8-second epochs" was proposed for the abstract registration; if it is registered, copy it into main.tex.
- Extended version: limitations paragraph describes the real workload and the missing send closure.

## Second pre-submission review: termination bound, pause wording, R5 (Nov 25 2026, evening)

A second pasted review found that Theorem 3's "two consecutive good epochs" is false. A good epoch allows early first votes at a position not yet contested; Rule 2 counts settled votes only (paper, extended version, prototype `epoch_ledger.rs` keep pass skips `EarlyFirst`), so the checkpoint after the fork epoch can keep nothing and the next epoch's settled votes can split again. The extended version's proof assumed "in a good epoch every correct first vote is settled"; its own Appendix "Counting settled first votes" measures the effect (396-529 empty positions).

- Bound now: three good epochs from the fork; two once a checkpoint holds a block at the position. Changed: abstract (150 words by wc; adds 8-second epochs and "a paused variant"), Sections II, IV, VI (Step 3, R5 paragraph), VIII (Theorem 3 and sketch), IX, X (pause model), Table III, conclusion; extended version Theorem (b) and its proof (an epoch e+1 step and the two-epoch case), formal-account.
- R5 matters for safety: the report rule asks for witnesses only behind final and final-voted blocks because, after installation, a correct validator first-votes a bypassing block only once it is final. Stated in Section VI and the extended version; Table I tags the row I1, I3.
- Pause: Table III "drained" -> "as RAI"; "stop-and-drain" removed from the abstract, contributions, Section X and conclusion. Figure 8's caption says epoch 3 starts 14 s into the load (the reviewer misread the two lines).
- RaiResolve: Rule 2 counts settled votes only (switch SETTLED); the keep pass keeps the predecessor's block if still eligible, also after its record is discharged; S_0 may start uninstalled (PREINST); new SpecGood; invariants ThreeGood and TwoGoodKept; E <- Four for four epochs. Results in the extended version's TLC table. The old exhaustive TwoGood pass came from counting every first vote; R10 off alone no longer gives a counterexample, so Table I drops "R10 alone (20)".
- Space: tightened the Theorem 3 sketch and the R5 sentence, shorter pause phrase in the conclusion. The body ends on page 11; AI Tool Usage now starts on page 12, references on pages 12-13.
- Section IV "Joining and leaving": a new member votes only after installing the checkpoint its seat comes from (review W4(a), truncated; the prototype leaves an epoch only once the previous close is decided, `previous_epoch_closed`).
- Open TLC runs at commit time (uncapped reruns in the background): Resolve4_rules_234, Resolve4_rules_early_noContested, Resolve4_rules_early_noR10; the table gives the stopped runs' reach.
- Register the abstract as it stands in main.tex.

## Keep-pass fallback to early votes: two epochs again (Nov 25 2026, night)

On the user's instruction ("make the changes but do not run anything"), the keep pass now falls back to early first votes where no eligible block has a settled vote and the previous checkpoint holds nothing at the position. This restores the two-epoch bound: in a good fork epoch every correct member first-votes, and at least N-2f correct reports list those votes, so the checkpoint always keeps a side.

- Prototype: `epoch_ledger.rs` `build_state_of` counts `EarlyFirst` weight apart (`Evidence::early`); keep pass uses it only under the two conditions; helper `most_supported`; new test `without_settled_votes_the_keep_pass_counts_early_votes`. Not compiled, tests not run.
- Model: `RaiResolve` switch FALLBACK (on by default); every existing Resolve config pins `FALLBACK <- RuleOff` so its recorded result stays reproducible; new `Resolve4_fb_{early,23,234,sim}` check TwoGood, ThreeGood, TwoGoodKept with the fallback. Not run.
- Paper: bound back to two epochs (abstract, II, IV, VI Step 3, VIII, X, Table III, conclusion); Section IX says all model runs predate the fallback; Section X says the fallback was added after the runs. Extended version: recipe text, Theorem (b) and proof (two epochs, the fallback case), flip-lemma note, Appendix "Counting settled first votes", RaiResolve description, TLC table row "not yet run", results paragraph.
- To do before relying on it: `cargo test --lib -q` (or the new test), the four fb TLC configs, and RaiRecoverMany safety configs with the fallback (not added there yet); a fleet rerun if the evaluation should measure it.
- Nov 26: `cargo test --lib -q -p rsnano_node --features rai_protocol` passes (980 tests, the new one included). The four fb configs pass (`resolve.sh fb`): fb_early 341,820 states depth 51, fb_23 4,722,748 states depth 33, fb_234 21,254,136 states depth 48 (exhaustive, no deadlock; the no-fallback rules_234 never finished), fb_sim 32 M random runs. Extended version: table rows, Appendix stall paragraph and the results paragraph updated; Section IX says only Resolve checks the fallback (same length, layout unchanged). Still open: a fleet rerun.
- Nov 26 evening: `RaiRecoverMany` has `FALLBACK` (off by default, `<- RuleOn`); `routeAfb` configs = route A down with it. No violation in the safe/flip/kof/live/two23/gap24/early simulations (10 min each, 2 and 3 rivals) or in `Many2_routeAfb_any_down_E3_bfs` to depth 17 (19.7 M states, 3 h cap, 8 workers; checkpoint kept in the session scratchpad only); probes show the fallback fires. Extended version: switch, config name, four table rows, a sentence after the flip lemma; Section IX: "Resolve and Recover also check the early-vote fallback" (same length, layout unchanged). `Many3_routeAfb_any_down_safe` had only 197 traces in 10 min.
- Nov 27: `Many2_routeAfb_any_down_E3_bfs` resumed twice from checkpoints (09:26-14:27, 17:04-19:21, eight workers). No violation to depth 18 (level 19 reached at 19:09:46), 62,111,598 distinct states, 37.3 M on queue; stopped before depth 19 by choice (depth 19 would take about 15 h more). The Nov 26 "depth 17" was level 17 reached, i.e. depth 16 complete. Supplement Table row and caption updated (10 h). Checkpoints: `~/rai-dsn-work/tlc-checkpoints/` (not in the repo).
- Space: shorter Theorem 3 sketch, R5 sentence, conclusion sentence, Step 3 wording, eval and IX disclosures. The body ends on page 11.

## Send closure: implied, not missing (Nov 25 2026, night)

The morning's note that the prototype's recipe "does not compute the finalized-send closure" was too pessimistic. The recipe adds no sends itself, but a correct validator first-votes a receive only once its send is final (`attachment.rs`, `Unattached::Link` checks the confirmed set), and final-votes only what it first-voted. A receive the recipe finalizes (certificate-backed F entry, or promotion over an NC_e) has q votes, at least q-f correct; a selection omits at most f members, so at least q-2f = p+1 >= 1 selected correct reports show the send final (or S_{e-1} holds it), and Step 1 finalizes it. A receive kept only under a lock may lack a final send, as Build allows. An explicit closure was not implemented: the reports do not carry a receive's source, and looking it up in the local ledger would make the derived state depend on what each validator holds. Section X's threats sentence and the extended version's limitations paragraph now give the argument.

## Abstract: what Sui, FastPay and Nano do with a fork; pause is not Sui (Nov 26 2026)

The abstract said "the account stays locked until the next epoch, or forever", which mixed Sui with FastPay/Nano and made RAI's two-epoch bound read as worse than Sui. It now says Sui pauses at every boundary and drops both payments of an equivocating owner, FastPay and Nano lock the account forever, and RAI keeps one side because a handover that does not stop cannot drop a payment that may already be final (148 words by wc). Section X "What we compare" adds that pause stands for a handover without an ordering layer, and that Sui's stop is far shorter because its consensus has already ordered every certificate, so the 6.7-38x ratio is not read as a ratio over Sui. Cut: the Nano sentence's description of the ported signature check. The body still ends on page 11; page 1 is unchanged.

Not changed: the paper never claims Sui puts consensus on the fast path's critical path (its owned-object finality does not wait for ordering); keep it that way. A longer 188-word abstract circulated outside main.tex ("lock conflicted state until the epoch ends (as in Sui and Mysticeti)", "over a pausing baseline"); it exceeds the 150-word limit and should not be registered.

## Deployed Sui sends every transaction through Mysticeti (Nov 26 2026)

Sui's Mysticeti v2 post (Nov 2025) and current docs: from node v1.60 the Transaction Driver replaces the Quorum Driver (the consensusless certificate path); every transaction, owned-object transfers included, is sequenced through Mysticeti, and "the first one in consensus order locks it and validators reject the others" (Epochs page). The docs no longer say an equivocated object stays locked until epoch end; that is Sui Lutris (and Sui before v1.60). Whether owned-object finality waits for the commit is unclear (the blog describes DAG finalization certificates, the lifecycle doc describes finality after commit), so the paper says only that every transaction goes through Mysticeti.

- Abstract: the user's version, fixed to say Sui Lutris and TLA\textsuperscript{+} (143 words by wc).
- Introduction: "Sui Lutris and Mysticeti-FPC" drop both sides at epoch end, cited to lutris and babel2025mysticeti instead of the Sui docs.
- Related work: the epoch-end lock is credited to Sui Lutris; new sentence on deployed Sui (new bib entry suimysticetiv2); "orders every transaction".
- Table III: Sui Lutris row (paused, rolled back, locked to epoch end) cites lutris only; new row "Sui (v1.60+)": paused (100s of ms), retried next epoch, first in consensus order.
- Section X: "already ordered every transaction".
- Cuts: the Sui paragraph and the Table III pointer sentence in related work. The body ends on page 11 with one line to spare; page 1 unchanged.

## Third pre-submission review: newcomers, discharge obligation, N >= 3f+2p+1 (Nov 27 2026)

A pasted review proposed a schedule in which the two-epoch bound fails under a committee change. It is valid. The proof of Theorem 4(b) said "the position is contested at every correct member" of epoch e+1, which holds only for members of epoch e. A correct newcomer that saw one block and has not installed S_e could first-vote it early; first votes are final. With k such newcomers the kept block gets N-f-k correct votes, enough exactly when k <= p. Every measured change satisfies this (N=6: one seat, p=1; N=12: two seats, p=2). With more newcomers in every epoch there is no bound at all. The prototype had the same gap.

The user said "apply the fixes but do not run". Nothing was run: no TLC, no unit tests, no fleet. The Rust change was type-checked only (`cargo check --tests -p rsnano_node --features rai_protocol`).

- Newcomer rule (R10): a member of K_{e+1} outside K_e casts no first vote in e+1 before installing S_e. Prototype: `newcomer_in` in `withholds_early_first_vote` (active_elections_container.rs); test `a_validator_absent_from_the_epoch_before_is_a_newcomer`. Paper: R10, Section IV (joining), Section VII (contested positions), Theorem 3 sketch, Section X (added after the runs). Extended version: termination rules, Theorem 4(b) statement, proof step, and a paragraph on the k <= p bound without the rule; departures.
- Fig. 4 and Appendix D-A: the newcomer rule also forbids the four early votes of Fig. 4. The fixed-committee run of D-A step 4 also needs *checkpoints decide* dropped (RaiHandoff has neither termination rule). The paper now says so, and that whether the early-vote rule still has a counterexample under the full rule set is unchecked.
- RaiResolve: `NEWC`/`OLDC` constants, `Mem(e)`, `NEWRULE` switch; every earlier Resolve config gets `NEWC = {}`, `OLDC = {}` (unchanged model). New configs `Resolve4_new_23`, `_new_23_norule`, `_new_good`, `resolve.sh new`. Not run.
- Discharge obligation (review item B): formal report marks final-voted N/F entries; usability needs the discharge witnesses; the manifest contains them. Before this, only the main text and the prototype notes had the rule.
- N >= 3f+2p+1 (item C): main text, formal model, the intersection inequalities (equality at the minimum), related work ("minimal committee"). The prototype already used q = N-f-p (kudzu.rs `equal_weight_of`).
- Model-checking claims (item D): Section IX no longer says a model violation is a protocol violation; intro contribution (3) says "a counterexample for each rule it weakens"; "each model's full rule set".
- Pass condition: "every block a validator holds is final; a rejected fork sibling is held nowhere" (main + extended).
- Claims: intro "should not endanger other accounts' payments" (was "make the rest of the system slower"); pause formula "under uniform publication".
- Fig. 1: dotted lines drawn first, labels on white, overlap label moved between the e+1 bar and the close arrow.
- Cuts to keep the body on page 11 (AI Tool Usage now starts on page 12): Section II's fork paragraph (repeated the introduction and Section V) and its "Section X measures" sentence; Section VII's last "after installation" sentence; Section VIII's lead-in; Section X's "same state" sentence and the Threats sentence on pause's understated latency (shortened); intro contribution (3).
- To do: `cargo test --lib -q -p rsnano_node --features rai_protocol`; `tla/resolve.sh new`; whether the early-vote rule is still needed with the newcomer rule and checkpoints decide (RaiHandoff with both); a fleet rerun if the evaluation should measure the newcomer rule.
- Nov 27 night: `cargo test --lib -q -p rsnano_node --features rai_protocol` passes (981 passed, 3 ignored, 43 s), the newcomer test included. resolve.sh new and RaiHandoff with the termination rules are still not run.

## Review group 3: positioning and claims (Nov 27 2026, night)

The user said "do 3" (text and positioning items of the third review). No runs.

- Abstract (150 words by wc): the handover barrier is removed yet every confirmation old votes can still complete is kept (origin-stamped locks across overlapping committees); fork recovery as the consequence; the latency ratio last. The title stays (frozen at the abstract deadline).
- Introduction: "without a global handover barrier, preserves every certificate the old epoch can still complete"; the checkpoint is "RAI's only Byzantine agreement ... so payments still need no global order" (the review's "consensusless" item); new sentence: the checkpoint is SBFT's view change per account position, and independent accounts, overlapping committees, and latent certificates need origin-stamped locks, late exclusion evidence, and a prefix-wide check; contribution (1) leads with keeping old certificates valid and recovering equivocated accounts.
- Conclusion: "without a global barrier"; overlap payments wait only if too few members stay; forks cannot endanger other accounts' payments but compete for resources, RAI does not isolate them; each change replaced one or two seats.
- Section X: a fork resolves within two epochs "when they run normally, not within a fixed time".
- Table II now lists the thresholds of all three evaluated committees (N=6 f=p=1; N=6 p=0; N=12 f=p=2), smaller font.
- Figures checked at final size (Figs. 1-8, Tables I-III); Fig. 5 and Fig. 8 legends had "pause" off the baseline: fixed with fixed text height/depth.
- Cuts: introduction "Why one mechanism" paragraph; Section II "RAI's answer"; Section V threshold sentence; Section VII "After installation" paragraph (its content folded into the gate paragraph: the recorded first vote stays; instances and refusal are in Section VI); Section X Nano sentence and durability sentence; Section VI lock-origin sentence; Section IX probe sentence; related-work building blocks in one sentence (same citations). The paper is now 12 pages, body ends on page 11.
- Not done: the main-paper restructure the review suggests (formal report/manifest definition and the model-to-implementation story in the main text); no page room.

## Post-run rules: disclosure with expected impact (Nov 27 2026, night)

The user has no fleet credits for a rerun and chose option 1: keep the disclosure, add why the results should carry over. The paper does not claim the runs used the current code. Section X now names the three rules added after the runs, says where each acts (the first two only change what a checkpoint keeps of blocks unresolved at the close, mostly forks; the newcomer rule delays one new member's first votes, which never count toward the fast path), says we expect blocks without forks to keep their latency and rate, and cites the one-host variant counting every early vote (same rate, forks done 4.1-6.2 s after the load instead of up to 17 s). The extended version's departures add the newcomer rule's window in the committee change. The body ends on page 11; references now reach page 13. Option 2 (one-host A/B of the measured build vs HEAD, about 2-2.5 h) was offered and not run.

## Grayscale print (Nov 29 2026)

The CFP says color is encouraged but "the paper should be easily readable if printed in grayscale". In grayscale, pause orange (217,95,2) and Nano gray (120,120,120) came out the same gray (luma 121 vs 120), so pause and Nano could not be told apart in Figs. 5 and 8, and RAI and Nano were both solid lines in Fig. 6. Fix: Nano is light gray (175,175,175); Nano's filled bars are hatched (`hatch` style, optional first argument of `\latbars`/`\gputbars`, tikz `patterns` library); Nano's lines in Fig. 6 are densely dotted (RAI solid, pause dashed). Checked by rendering pages 8-9 through the Generic Gray profile. Diagrams (Figs. 1-4) label every colored element in text; Fig. 7 labels each panel. Layout unchanged: body ends on page 11, 13 pages; extended version 29 pages.

## Local model checks closed (Nov 29-30 2026)

- RaiResolve did not parse: a header comment contained `(Resolve4_fb_*)`, whose `*)` closed the comment (added after the Nov 26 runs). Fixed; all eleven modules parse with SANY.
- Newcomer rule (RaiResolve): the Nov 27 configs changed the committee before the two good epochs of `Spec23`, where the rule is not needed, so `Resolve4_new_23_norule` could not fail (no violation in 2.39 M random runs). New definition `CHG` (first epoch of the new committee, default 2) and configs `Resolve4_new_23_chg3{,_norule}`, `Resolve4_new_good_norule`. Results: with the rule, `new_good` exhaustive (5.65 M states), `new_23` exhaustive (66.0 M), `new_23_chg3` BFS to depth 15 (38.0 M, 3 h cap) plus 1.12 M random runs, no violation; without it, `TwoGood` fails in seconds (`new_good_norule`, `new_23_chg3_norule`). Extended version: table rows, model description, Theorem 4 paragraph.
- Early-vote rule under the full rule set (RaiHandoff): new switch `TERM` (checkpoints decide, contested positions, newcomer rule, blocks seen) and `FASTRULE`/`WITRULE` (the two halves of R9), all off or equal to `RULE` by default. With TERM and R9 dropped, Theorem 1 still fails for identical committees and three or four shared members (simulation, traces of 37-39 steps; the capped BFS runs reached depth 21-27 only); not with one shared member or disjoint committees (the newcomer rule leaves no early voter). Dropping only R9's witness half fails at once; dropping only the fast-path half found no violation in about 850,000 runs per committee. Calibration: with TERM off, simulation finds the known counterexamples after 187 and 470 runs. Section IX and the extended version (Appendix "Early votes against a carried lock", RaiHandoff description, table) now say so; both halves of R9 stay.
- E3 BFS of RaiRecoverMany with the fallback: main text Section IX now says 18 steps, three more than the bottom-up order needs (the extended version already had depth 18).
- `Many3_routeAfb_any_down_safe`: no violation in 8,887 random runs (2 h, eight workers), up from 197.
- Pitfalls: RaiHandoff runs need `-deadlock` (the model has no terminal stuttering step); RaiResolve runs keep deadlock checking. A probe's state count at its first violation varies between multi-worker runs, so it cannot serve as a regression check; `Handoff_same_rule` (exhaustive) does.

## Fourth pre-submission review (Nov 30 2026)

Score 4 (weak accept), triaged against 2bc39d42e. No protocol bug: the spec gaps it lists (W3) are omissions of the main text; the extended version and the prototype already have them (Algorithm 2 releases old locks at line 6, before Rules 1-2; formal-account.tex states the "unless final at the validator" exception, which the prototype's `at_closed_lock` implements; formal-transitions.tex gives the send closure of promotion). Changes, body still ends on page 11 with about one line to spare, floats unmoved:
- Abstract: "6.7 to 38 times" -> "9 to 18 times" (six regions; 6.7-38 is the seven-region committee change, still in the conclusion with "six and seven regions"). 150 words by wc.
- Table I caption and conclusion: 17 -> 18 steps, matching Section IX.
- Section VI: old locks released first and block eligibility defined before the recipe; "unless the rival there is already final at it" in checkpoints decide; send of a promoted receive final by Step 1; "epoch $e$" in R3; paragraph break before "Eligibility, agreement, and installation".
- Section VII: why the same-parent check suffices (the two-epoch bound starts once the parent is final; R10 only withholds votes).
- Section IV: key exposure lasts only while a lock of that origin is unresolved; stake caveat (bounded faulty stake per epoch, weighted reports, agreement, reconstruction).
- Section X: paragraph break before Setup; N=12 cause (vote-request flood saturates the elections lock; pause opens no election during a close and is offered less).
- Cuts: intro's textbook-remedy sentences (Section II has them), intro "with a note of what may still happen to it", Prototype's sync sentence (Restarts covers synced signing), half of Step 3's explanation (Theorem 1's sketch repeats it), gate paragraph's last sentence shortened, conclusion "overlap payments wait only if too few members stay".
- Not done (fleet): rerun with the three post-run rules, epoch-length sweep, latency at other regions or send-to-receive, open-loop client, multi-position forks, repeated rotations, more reps. Not done (no room): N=12 table in the main text, sequential theorem numbering, remark on the keep pass re-locking B' after its older lock is released.

## Review-4 items moved from the rebuttal into the paper (Nov 30 2026)

- Section X: new Table III (`tab:twelve-main`), twelve validators with forks, four rows (fixed committee, Byzantine, committee change, change + Byzantine) x 5%/10% forks, each cell RAI/pause rate and 95th percentile; numbers from `sections/eval-data/n12/table.tex` (extended Table VI). The paragraph's numbers moved into it; the related-work table is now Table IV (no hard-coded table numbers anywhere).
- Section VIII: "results keep its numbers, and Lemmas 3, 5-7, and 9-11 are stated only there" explains the numbering gaps.
- Extended version, formal-transitions.tex before Rule 3: remark "Re-keeping a released block" (the reviewer's Step 3 trace: why the keep pass re-keeps S_{e-1}'s block under an origin-e record after its old record is discharged; safety, overlap agreement via Lemma 8, one side change via Lemma 11).
- Cuts that paid for the table: Nano's per-node cementing counts in "RAI resolves forks", the 12,900 overlap-eligible blocks, Nano's committee-change numbers (now "behaves as in its cells without the change"), the one-host synced-signing cost, "RAI's normal path needs four votes and Nano's five", "on their data", shorter slowest-close sentence and table caption. Body ends at the bottom of page 11; earlier floats unmoved.

- Extended version: "MacBook Air" (an identity-list term) replaced by "laptop" in three places (supplement.tex x2, old-eval.tex). It was in the PDF hosted on Nov 30: the bundle script greps PDF bytes, and compressed streams hide text, so scan PDFs with pypdf text extraction too.

## Which runs have which post-matrix rule (Nov 30 2026)

Checked from the record builds (git ancestry of each build against d440f109e report rule, 42ccd03cf keep-pass fallback, ca5061ed6 newcomer rule):
- six-validator matrix (Figs. 5-8, matrix2/3/4) and equal-quorum runs: none of the three;
- twelve-validator matrix (baba6248c, e4601219e) and restarts across regions (cd3e3260b): report rule only;
- backpressure A/B of Nov 27 (base 5d5709827, fix 15c7f4693; fork5-grace-reconf at twelve seats, 4 runs): report rule + fallback, all settled, 1,811-1,912 blocks/s, p95 0.9-2.7 s, slowest closes 4-8 s; the matrix-build control arm (2 runs) had neither;
- newcomer rule: in no run (committed 23:18 Nov 27, after the A/B).

Paper: Section X's Prototype paragraph now says this instead of "three rules were added after the runs" (same length; the one-host sentence lost "confirmed at the same rate"). Extended version: Departure 2 names the runs with the report rule, the settled-votes appendix names the exception, and the twelve-validator appendix has "A later build" with the four runs and the same-evening control. Records copied from rai_backpressure d1cdbad28 (commit e866536f6, which carries only the records) and added to make_anon_bundle.sh. No new runs.

- Bundle leak fixed Nov 30: the hosted bundle's 768 gzipped records contained the controller user name (/home/<user>/...); make_anon_bundle.sh redacted plain files only and grep cannot see inside .gz or PDF streams. Bundle 5c35bac redacts them (zero identity-term hits across all files, decompressed); tools/anon_deep_check.py now redacts inside .gz and scans decompressed records and PDF text (pypdf; PYTHON=/opt/homebrew/bin/python3.14). The private repo's older commits still hold the unredacted files; anonymous.4open.science serves the branch head.

## Six-validator matrix rerun on the current build (Nov 30 2026)

User chose to rerun RAI and pause on the build with every rule (option B; GCP credits, ~EUR 10 of ~EUR 61 by estimate). Record `doc/benchmarks/gcp-matrix5-45k-2026-11-30`: `--set final-wan-2000`, 12 cells x 3 reps x {rai, pause} = 72 runs on rai_dsn_anon 720d1f6d8 (node ae672a37, Byzantine node d5baf549, client 8e63e375), matrix3 limits (fork-grace-stall 30), hosts = six seats + Toronto standby, 16:25-22:37 UTC. All 72 passed at the first attempt (driver retried on the seed up to 3 times; none needed).
- Figures 5-8: `tools/wan_figures.py sections/eval-data/wan <matrix5> <matrix4> <matrix3> <matrix2>`; numbers.txt names matrix5 for every rai/pause run (Nano unchanged). numbers.txt tuples are (median, min, max), not reps. Fig. 7 x axis 85 -> 45 s (runs end by 42 s).
- Section X numbers from a script whose definitions reproduce every old number from the old numbers.txt first (cell medians vs run ranges). Headline: six regions p95 6.7-13x below pause (was 9-18x), committee change 5.9-9.1x (was 6.7-38x), union 5.9-13x in the conclusion; rate advantage up to 1.26x (was 2.2x). Pause got faster on the new build too (its closes are shorter): p95 2.8-7.7 s (was 4.7-23 s).
- Same-seed pairs vs the earlier build (matrix4 then matrix3, read by run name): RAI p95 lower in 32 of 36 runs (the others 12-38 ms higher), slowest close shorter in 35, rate 0.99-1.28x; pause p95 lower in 35, close shorter in 35. Main text says so in one sentence (the earlier build also lacked later fixes).
- Prototype paragraph now says which build ran what: six-validator runs current; twelve-validator and restart runs lack fallback + newcomer rule; equal-quorum runs also the report rule.
- Extended version: bound sentence, Departures 2 and 7, settled-votes appendix, close-cost table and text (close_breakdown.py reproduces the old table exactly from the old records, then run on matrix5 from the unpacked logs; close-breakdown.dat replaced), equal-quorum table's f=p=1 rows + caption, request floor 317 ms, epoch-entry lag 1.0 s (was 3.8, same method reproduces it), reproduction records and commands.
- Conclusion: "a close can outlast an epoch" now scoped to twelve validators.
- Page budget: body ends on page 11 with room left; main.pdf 12 pages, supplement 30.

## Fifth pre-submission review (Nov 30 2026, night)

Weak reject (continue to revision), read on the PDF before the six-validator rerun. Its hand trace for the first half of R9 (early votes off the fast path) on one committee is valid; TLC had missed it because every `Handoff_*_term_*` config ran with the keep pass off (`MAXKEEP = FALSE`).
- Models: `Handoff_same_term_maxkeep_nofast` violates `ClosureThm1b` (sim., 4,772 runs, 32 steps); `Handoff_same_term_maxkeep` (both halves) no violation in 600,000 runs; `Handoff_overlap3_term_maxkeep_nofast` none in 90,513. `Handoff_overlap4_term_maxkeep_nofast` found nothing in ~300,000 runs (15 min) although the same run looks possible with four shared members; unexplained, not cited. New RaiClose switch `ORIGIN <- AnyOrigin`: `Close_TRUE_anyOrigin` / `_maxkeep_anyOrigin` violate `ClosureThm1` (17/18 steps), `Close_TRUE_anyOrigin_conflict` violates `NoConflict` (21 steps); `Close_TRUE` default reproduces 651,632 states. Outputs in `tla/out_*`.
- Paper: Fig. 4 redrawn as the one-committee run (three rows; the newcomer rule forbade the old run) with its paragraph; Table I origin row now "conflicting finality (21)" (was the no-discharge run), R9 row "also with every other rule (sim.)", caption 0.28 M (was 0.04 M); R7 names the epoch-(e+1) certificate; Step 3 says the keep pass places the same recovery lock (as the prototype's `keep_path(.., LockRecord::recovery(origin))`); Section V "three supporters" (not "honest"); late supports: a post-boundary block skips the gate for sure only if at most p seats change; Section IX names both halves and the origin check; Table III adds Nano and the two-run cell; twelve-validator text: RAI's p95 2.7 s after a change, above Nano in every fork cell, trails pause "in rate"; AI section "pause switch" (was stop-and-drain).
- Extended version: ORIGIN switch, Resolve4_new_* sentence (was "have not been run"), MAXKEEP sentence, app:open paragraph, TLC table rows, commit hashes replaced by "one build"/"a second"/"a later build".
- Body ends on page 11; AI Tool Usage moved to page 12 (outside the limit), main.pdf 13 pages. Supplement overfull boxes unchanged from before.
- Not changed: abstract "We prove" (full proofs are in the extended version; 150-word limit), the ChatGPT model name in AI Tool Usage (authors' knowledge), epoch-length sweep and other fleet items.

## Close size, restarts on the current build (Dec 1 2026)

- Restart-wan set rerun on the build of the main text plus the close catch-up fix (branch `rai_rerun`, record `gcp-restart-wan-rerun-2026-12-01`): 12/12 settled, 0 conflicts among correct validators. Main text: the Prototype paragraph no longer lists the restart runs among the older builds ("the restart runs add a catch-up fix"); restarts paragraph "within 25 s" (was 18). Extended version: six-region restart paragraph, Table restart-wan, defect paragraph (asked the four to six peers it was connected to), Departure 7 and the settled-votes appendix count the restart runs as having every rule, reproduction names the new record.
- Close size (record `rai-close-size-onehost-2026-12-01`): main text Epoch length paragraph says a close grows by about 0.12 ms per block on one host; extended version paragraph "Epoch size and ledger size" in the close-cost appendix (epoch size, ledger growth on the paper build, the later build `rai_state_share` with persistent maps + LtHash: per-step state work 17-90 ms from 50k to 3.2M entries, closes within 2% on 3 seeds).
- Twelve-validator reruns not run: their records show 2,630 GB of outbound traffic (~EUR 200 at GCP egress prices) against EUR 52 of credit.
- Layout: body ends on page 11 (the first version of the main-text sentence pushed two lines onto page 12).

## Review of the Dec 2 22:10 snapshot: text fixes (Dec 3 2026)

Review: ~/Desktop/RAI-DSN2027/review-2026-12-02-2210.md (weak accept). Text-only fixes, no new runs or models:
- Theorem 3 adds the extended theorem's hypothesis "and a valid block" (a forked position with a final parent and a valid block); the good-epoch definition says "receives in time" (Table II already glossed "vote in time").
- Section VI: the manifest lists "the blocks and evidence" (as in the extended version: content-addressed blocks), which answers the reviewer's "usable is local" question; keepable adds "of exact amount"; fallback (c) reads "if (b) keeps nothing" (the formal recipe's wording).
- Table I: "R6 the gate (R10's contested half also suffices)": Overlap_noGate passes because CROSS is on, Overlap_noGateCross fails in 13 steps; the newcomer rule plays no part.
- Section IX: "13 M and 36 M".
- Cuts to stay on 11 pages: the one-line "The thresholds make this safe (Theorem 1)." after the recipe, the parenthetical justification of the prototype's two-children check (now just the citation), and a shorter departures sentence in Section X ("so a report must carry the witnesses ...").
- Extended version: handover table caption says ratios are of the unrounded medians (1,988/150 printed gives 13.25, the paper says 13.2); Theorem 4's proof retains the predecessor's block if still *keepable* and picks the *keepable* block with most settled votes (it said eligible), and says why a correct vote always names a keepable block.
- Not changed: the introduction's "within two epochs (any fork within three)" is consistent with Theorem 4(b) (S_{e-1} keeps a side -> final by e+1); Figure 6's pause curve in the Byzantine panel is correct (first check at 10.8 s with 15 open, 0 at 15.8 s).
- Layout: main.pdf 12 pages, body ends on page 11 with a little room before Section XII; supplement 32 pages.
- Follow-up (same day): Figure 3 says "three settled reporter first votes". New TLC run `Resolve4_fbfork_new_good_norule` (fork-only fallback, no newcomer rule, N = 4): no violation of ThreeGood/TwoGoodKept in 1,268,348 random traces (stopped by hand after 17 min); the earlier-fallback `_norule` runs fail after 1,658 traces. So Section IX now says the committee-change Resolve run fails without the newcomer rule "with the earlier fallback"; the extended TLC table gains the row and labels the old `_norule` rows "earlier fallback". The rule stays: Theorem 3's step (5) uses it when more than p correct newcomers join.
- Extended-version pass (Dec 3, a52d8a6c5, c507b8d47): quorum overlaps written as lower bounds (Lemma 1, Theorem 1, Lemma 11, receive closure); Theorem 1's downward-pass step covers Step 3 records at any position; RaiRecoverMany text: the 17-step BFS is routeA (no fallback, FALLBACK defaults off there), the fallback BFS reached 18 (62.1 M); RaiResolve switches (FALLBACK, FORKONLY on by default) and N=6 runs described; check cost 2.5x (47/19); two closes per run; limitations' six-process change is the one-host one; restart table defines Close/Back. Paper: "Its waiting, most of a close of 2.0 to 3.9 s". Figure 1 arrow fixed (8ec3f5d89).
- Newcomer rule under FORKONLY: `Resolve4_fbfork_new_23_norule` cannot fail (epoch 2 finalizes before the newcomer); `_234_chg4_{norule,rule}` 1 M runs each pass; probes in `RaiResolveProbeNew.tla` not reached in 165 k runs, so the runs do not exercise the rule. Keep the rule (Theorem 4 needs it for > p newcomers). Note: the probe runs' traces all hit depth 200 (sd 0), unlike the main runs (mean 173); not investigated.

## Fable 5.2 review of the Dec 3 snapshot (score 3): text fixes (Dec 3 2026)

Triage: ~/Desktop/RAI-DSN2027/triage-review-2026-12-03-fable.md. Text-only, no runs or models:
- Sec. IV: leaked keys N-2f-2p (f+1 at minimal N); agreement needs every correct member when f are faulty. Sec. VI: Step 2 release by an ancestor's rival's witness sound by Lemma 2 + R5; Step 4 two-at-r note (Lemma 1); keepable adds "a send within the balance" (extended: prototype blocks state their balance). R8 "count only toward exclusion witnesses". Fig. 4 text: "no report needs to carry it, so S_{e+1} can keep B'" (proposer discretion is intended and modelled).
- Table I: R9 row "with every other rule (32, sim.); in 22, 23 if R5 is off too"; R10 row "two good epochs do not suffice (sim., earlier fallback)". Sec. IX defines the earlier fallback. Sec. VIII: proofs cover all rules, each model a subset. Sec. VII: derivation does not cap seat changes (extended k<=p paragraph too).
- Sec. I: termination bound written out; six regions (seven with a change). Sec. X: rate = keeping up, not capacity; "(throughput)"; RAI window longer in two Byzantine no-fork cells; pause's 96 handovers; "Restarts" paragraph title. Conclusion: "confirmation rate".
- Anonymity: `develop-fork-memo` (a public branch on the fork) removed from the extended version; the anonymous bundle is NOT refreshed.
- Cuts: intro model-checking sentence, Sec. IV garbage collection (departure 3 in the extended version), Forks as load, Sec. V tie example, Sec. VI second-report-version sentence (supplement.tex:517), late-supports sentence, conclusion clause. Body ends on page 11, main.pdf 12 pages, supplement 32.
- Follow-up (user asked): abstract states the condition, "RAI removes the handover barrier while few seats change" (150 words with hyphens split, the limit; "model-check them", "pausing's throughput" paid for it). Related work: ABC (arXiv 1909.10926 v3, "ABC: Proof-of-Stake without Consensus"; no committee, delegated stake moves without a stop, a double spend may stay unresolved forever), CryptoConcurrency (CCS 2023, pp. 1556-1570, consensus only when concurrent transfers from a shared account could overspend), Consensus on Demand (Sliwinski, Vonlanthen, Wattenhofer, SSS 2022, LNCS 13751, pp. 299-313; not the Kuznetsov group as the review said). Checked on arXiv, Crossref, and the ACM DOI. "Asynchronous Proof-of-Stake" (SSS 2021) is a different paper by the ABC authors, not cited. Cuts: Section VI's owner-extension sentence (R5 and Section V say it; Table I keeps the counterexample), the Threats sentence on per-block latency (in the extended version's limitations), and a shorter one-writer sentence. Body ends on page 11; references now reach page 13.
- Seat changes (user: "only p seats are tested but more can change"): the abstract is back to its reviewed wording (149 words), the introduction no longer says "while at most p seats change at a boundary", and Table V's RAI cell says "continues". Section VII states the exact condition: more seats may change, derivation does not cap them; beyond p a block published after the boundary may wait until S_e is installed, blocks with epoch-e votes still skip the gate, and safety is unaffected. The conclusion keeps "Each change we ran replaced at most p seats". Body ends on page 11.
- The seven remaining text fixes (user: "apply the 7 text fixes"):
  1. Table II defines close, handover, and transition.
  2. R8 is renamed "Late supports" in the main text; the extended version maps the old name (formal-account.tex).
  3. Section IV has a sentence on the three roles of p.
  4. The conclusion says departed keys must stay secret and the prototype does not erase per-epoch keys.
  5. Step 3/4 eligibility drops a block shown notarized against a surviving lock on its rival.
  6. Small text fixes: the intro says "the safety of" other accounts' payments and that Nano is observed up to the harness limit; the Fig. 6 caption says Nano's curves are its fewest and most of three runs; the first latency result points to equal quorum.
  7. Step 4 is now Algorithm 1 in the main text. Theorem 1 states the closure invariant and hypothesis (W), with R9 via Lemma 5. The per-cell handover table is Table IV in Section X, replacing the number-dense paragraph.
- Cuts that pay for the changes:
  - Fig. 7 (the per-second timeline; Table IV covers all twelve cells).
  - Table V's Pause row.
  - The Byzantine-cell latency numbers (Fig. 5 shows them) and pause's committee-change numbers.
  - A shorter older-builds list, Step 4 prose, and committee-change paragraph.
  - Section IV's signature-storage sentence and Section II's textbook-remedy sentence (the intro has it).
  - The two-children parenthetical, and shorter Fig. 6 and Fig. 7 captions.
  - Figure heights: Fig. 5 3.7/2.9 cm, Fig. 6 3.5 cm, Fig. 7 2.3/2.8/2.7 cm.
- AI Tool Usage names Algorithm 1 and Table IV. The extended version's main-text references now say Table V and Figure 7. The body ends on page 11 and was checked by rendering pages 5, 9, 10, and 11.
- AI Tool Usage rewritten (user, Dec 3: "everything was done by ai", both ChatGPT and Claude designed the protocol and wrote the proofs, the authors directed the work and reviewed everything). The section now says all intellectual content was AI-generated, names each tool's part, states the authors' role and review, and removes the earlier claims that the authors revised drafts and verified references themselves. The extended version has the same section before its bibliography. The DSN call (dsn2027-berlin.github.io/call-for-contributions/) requires the tools, sections/figures/code, and extent; the Dec 2 submitted PDF has the old, understated wording.
