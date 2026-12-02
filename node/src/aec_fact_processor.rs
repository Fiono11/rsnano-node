use std::{
    collections::HashSet,
    sync::{Arc, Mutex, mpsc::SyncSender},
};

use tracing::debug;

use rsnano_ledger::{BlockSource, Ledger, LedgerSet, RollbackError};
use rsnano_messages::NetworkFilter;
use rsnano_network::ChannelId;
use rsnano_nullable_clock::SteadyClock;
use rsnano_types::{Block, BlockHash, ConsensusEpoch, VoteDelivery};
use rsnano_utils::{
    EventHandlerMut, EventHandlerRegistry,
    stats::{Sample, Stats},
};

use crate::{
    NodeEvent,
    block_processing::{BlockContext, BlockProcessorQueue},
    bootstrap::bootstrapper::Bootstrapper,
    cementation::ConfirmingSet,
    consensus::{
        AecCooldownReason, AecFact, AecForkInserter, AecService, BootstrapElectionActivator,
        LocalVotesRemover, VoteProcessor, VoteRebroadcastQueue, WinnerBlockBroadcaster,
        aggregate_vote_results, election_schedulers::ElectionSchedulers, vote_cache::VoteCache,
    },
    recently_cemented_inserter::RecentlyCementedInserter,
    utils::BackpressureEventProcessor,
};

/// Processes facts from the active election container (AEC)
pub(crate) struct AecFactProcessor {
    pub(crate) vote_processor: Arc<VoteProcessor>,
    pub(crate) node_observer: Option<SyncSender<NodeEvent>>,
    pub(crate) election_schedulers: Arc<ElectionSchedulers>,
    pub(crate) network_filter: Arc<NetworkFilter>,
    pub(crate) bootstrap_election_activator: BootstrapElectionActivator,
    pub(crate) recently_cemented_inserter: RecentlyCementedInserter,
    pub(crate) vote_rebroadcast_queue: Arc<VoteRebroadcastQueue>,
    pub(crate) block_processor_queue: Arc<BlockProcessorQueue>,
    pub(crate) confirming_set: Arc<ConfirmingSet>,
    pub(crate) active_elections: Arc<AecService>,
    pub(crate) clock: Arc<SteadyClock>,
    pub(crate) local_votes_remover: LocalVotesRemover,
    pub(crate) stats: Arc<Stats>,
    pub(crate) aec_fork_inserter: Arc<AecForkInserter>,
    pub(crate) winner_block_broadcaster: Arc<Mutex<WinnerBlockBroadcaster>>,
    pub(crate) bootstrapper: Arc<Bootstrapper>,
    pub(crate) ledger: Arc<Ledger>,
    pub(crate) vote_cache: Arc<VoteCache>,
    /// RAI: fetches and cements the checkpoint-finalized blocks the ledger
    /// lacks or has not cemented
    #[cfg(feature = "rai_protocol")]
    pub(crate) checkpoint_follower: Arc<crate::consensus::CheckpointFollower>,
    /// RAI: the bodies a report may name, kept after their election left
    #[cfg(feature = "rai_protocol")]
    pub(crate) block_bodies: Arc<crate::consensus::reports::BlockBodies>,
    pub(crate) plugins: EventHandlerRegistry<AecFact>,
}

impl BackpressureEventProcessor<AecFact> for AecFactProcessor {
    fn cool_down(&mut self) {
        self.active_elections
            .set_cooldown(true, AecCooldownReason::AecFactQueueFull);
        self.vote_processor.cool_down();
    }

    fn recovered(&mut self) {
        self.active_elections
            .set_cooldown(false, AecCooldownReason::AecFactQueueFull);
        self.vote_processor.recovered();
    }

    fn process(&mut self, event: AecFact) {
        self.plugins.handle(&event);
        match event {
            AecFact::ElectionStarted(hash, root) => {
                self.aec_fork_inserter.try_add_cached_forks(&root);
                self.bootstrap_election_activator.election_started(hash);
                if let Some(tx) = &self.node_observer {
                    tx.send(NodeEvent::ElectionStarted(hash)).unwrap();
                }
            }
            AecFact::ElectionConfirmed(election) => {
                self.confirming_set.add(election.clone());
                // We don't rebroadcast winners during bootstrap, because it would just
                // spam the network with blocks that the other nodes already have
                if !self.bootstrapper.is_bootstrapping() {
                    // Ensure election winner is broadcasted
                    self.winner_block_broadcaster
                        .lock()
                        .unwrap()
                        .try_broadcast_winner(&election.winner, &election.votes);
                }
            }
            AecFact::ElectionTerminated(_) => self.election_schedulers.notify(),
            // RAI: the blocks held back while the epoch drained start now
            AecFact::EpochAdvanced(_, _) => self.election_schedulers.notify(),
            // RAI evaluation, pause transition: the predecessor is decided
            AecFact::VotingResumed(_) => self.election_schedulers.notify(),
            // RAI: replayed by the vote cache, which handles it on its own
            AecFact::CommitteeDerived(_) => {}
            #[cfg(feature = "rai_protocol")]
            AecFact::ForkCandidatesErased(blocks) => self.block_bodies.keep_erased(blocks),
            #[cfg(not(feature = "rai_protocol"))]
            AecFact::ForkCandidatesErased(_) => {}
            AecFact::LateBlocksDiscarded { epoch, hashes } => {
                self.discard_late_blocks(epoch, hashes)
            }
            AecFact::CheckpointFinalized { epoch, hashes, won } => {
                self.install_checkpoint_blocks(epoch, hashes);
                #[cfg(feature = "rai_protocol")]
                self.checkpoint_follower.add(won);
                #[cfg(not(feature = "rai_protocol"))]
                let _ = won;
            }
            AecFact::CheckpointRetained {
                epoch,
                retained,
                bodies,
            } => self.follow_retained_branches(epoch, retained, bodies),
            AecFact::ElectionEnded(election) => {
                self.election_schedulers.notify();

                let now = self.clock.now();
                let elapsed = election.start().elapsed(now);
                // Track election duration
                self.stats.sample(
                    Sample::ActiveElectionDuration,
                    elapsed.as_millis() as i64,
                    (0, 1000 * 60 * 10),
                ); // 0-10 minutes range

                for (hash, block) in election.candidate_blocks() {
                    // Notify observers about dropped elections & blocks lost confirmed elections
                    if (!election.is_confirmed() || *hash != election.winner().hash())
                        && let Some(tx) = &self.node_observer
                    {
                        tx.send(NodeEvent::ElectionStopped(*hash)).unwrap();
                    }

                    if !election.is_confirmed() {
                        self.clear_network_filter(block);
                    }
                }
            }
            AecFact::BlockAddedToElection(_) => {}
            AecFact::BlockDiscarded(block) => {
                self.clear_network_filter(&block);
            }
            AecFact::WinnerChanged(previous_winner, new_winner) => {
                debug!(from = ?previous_winner, to = ?new_winner.hash(), "Winning fork changed");
                // Kudzu: our statements are immutable and stay in the election;
                // legacy withdraws its votes for the previous winner to vote again
                if !cfg!(feature = "rai_protocol") {
                    self.local_votes_remover
                        .remove_local_votes(&previous_winner, &new_winner.qualified_root());
                }

                // Roll back the previous winner and add the new winner to the ledger
                self.block_processor_queue.push(BlockContext::new(
                    new_winner.clone(),
                    BlockSource::Forced,
                    ChannelId::LOOPBACK,
                ));
            }
            AecFact::VoteProcessed(vote, _weight, results) => {
                // Certificate evidence was requested by this node, it is not gossip
                if vote.delivery != VoteDelivery::Evidence {
                    self.vote_rebroadcast_queue
                        .try_enqueue(&vote.vote, &results);
                }

                let result = aggregate_vote_results(&results);

                if let Some(tx) = &self.node_observer {
                    tx.send(NodeEvent::VoteProcessed(vote.vote, result))
                        .unwrap();
                }
            }
            AecFact::BlockConfirmed(block, election) => {
                if let Some(tx) = &self.node_observer {
                    tx.send(NodeEvent::BlockConfirmed(block, election.clone()))
                        .unwrap();
                }
                self.recently_cemented_inserter.insert(election);
            }
            AecFact::Recovered => self.election_schedulers.notify(),
        }
    }
}

impl AecFactProcessor {
    const ROLLBACK_BATCH: usize = 16;

    /// RAI: blocks notarized in a closed epoch after its certificate was
    /// seen are not in the value finalized: rolled back from the ledger,
    /// together with what was built on them
    fn discard_late_blocks(&mut self, epoch: ConsensusEpoch, hashes: Vec<BlockHash>) {
        // What is cemented is finalized: never rolled back, whatever a late
        // instance of an earlier epoch notarized
        let confirmed = self.ledger.confirmed();
        let (cemented, hashes): (Vec<BlockHash>, Vec<BlockHash>) = hashes
            .into_iter()
            .partition(|hash| confirmed.block_exists(hash));
        drop(confirmed);
        // The backlog scan re-queues an unconfirmed block without an election
        // for a new election: taken out before it is proposed again
        for hash in &hashes {
            self.vote_cache.remove(hash);
            self.election_schedulers.remove(hash);
        }
        // In small transactions: the block processor keeps its turns in between
        let mut rolled_back = 0;
        // The other candidate of a fork was never in this ledger
        let mut not_held = 0;
        let mut failed: Vec<String> = Vec::new();
        for chunk in hashes.chunks(Self::ROLLBACK_BATCH) {
            // Unchecked: the votes for the block still arriving fill the vote
            // cache again in between, and the ledger would refuse
            let results = self.ledger.roll_back_batch_unchecked(chunk, usize::MAX);
            for result in results.iter() {
                rolled_back += result.rolled_back.len();
                // A later checkpoint can retain a discarded block, and no
                // election holds it any more
                #[cfg(feature = "rai_protocol")]
                self.checkpoint_follower
                    .discarded(result.rolled_back.iter().map(|block| Block::clone(block)));
                match &result.error {
                    None => {}
                    Some(RollbackError::BlockNotFound) => not_held += 1,
                    Some(error) => failed.push(format!("{:?}", error)),
                }
            }
        }
        // The hashes are listed: the run's safety check reads them to prove
        // that nothing discarded was ever finalized
        crate::utils::diagnostic!(
            "EPOCH_DISCARDED epoch={} candidates={} rolled_back={} not_held={} cemented_kept={} failed={} {:?} hashes={:?}",
            epoch,
            hashes.len(),
            rolled_back,
            not_held,
            cemented.len(),
            failed.len(),
            failed.iter().take(3).collect::<Vec<_>>(),
            hashes.iter().map(|h| h.to_string()).collect::<Vec<_>>()
        );
    }

    /// RAI: the blocks a decided checkpoint finalized are cemented. One the
    /// ledger already cemented is left alone; one it holds unconfirmed is
    /// handed to the confirming set, which cements it with its ancestors;
    /// one it does not hold at all is reported, and the finality stands in
    /// the decided state until the block arrives.
    fn install_checkpoint_blocks(&mut self, epoch: ConsensusEpoch, hashes: Vec<BlockHash>) {
        let started = std::time::Instant::now();
        let mut cemented = 0;
        let mut queued = 0;
        let mut missing = 0;
        let mut absent = Vec::new();
        let mut follow = Vec::new();
        {
            let any = self.ledger.any();
            let confirmed = self.ledger.confirmed();
            for hash in &hashes {
                if confirmed.block_exists(hash) {
                    cemented += 1;
                } else if any.block_exists(hash) {
                    self.confirming_set.add_block(*hash);
                    queued += 1;
                    follow.push(*hash);
                } else {
                    missing += 1;
                    absent.push(hash.to_string()[..8].to_string());
                    follow.push(*hash);
                }
            }
        }
        // Cementing can fail on an ancestor not held yet, and a missing block
        // never arrives by itself if this ledger holds its rival: both are
        // followed until cemented
        #[cfg(feature = "rai_protocol")]
        self.checkpoint_follower.add(follow);
        #[cfg(not(feature = "rai_protocol"))]
        let _ = follow;
        crate::utils::diagnostic!(
            "EPOCH_INSTALLED epoch={} finalized={} cemented={} queued={} missing={} ms={} absent={:?}",
            epoch,
            hashes.len(),
            cemented,
            queued,
            missing,
            started.elapsed().as_millis(),
            absent.iter().take(8).collect::<Vec<_>>()
        );
    }

    /// RAI: the ledger holds the retained branches of a decided checkpoint.
    /// A retained block it lacks is asked for and forced in on arrival,
    /// which rolls back an unconfirmed rival; cemented blocks never are.
    fn follow_retained_branches(
        &mut self,
        epoch: ConsensusEpoch,
        retained: Vec<(rsnano_types::Account, u64, BlockHash)>,
        bodies: Vec<Block>,
    ) {
        let (held, absent): (Vec<_>, Vec<_>) = {
            let any = self.ledger.any();
            retained
                .into_iter()
                .partition(|(_, _, hash)| any.block_exists(hash))
        };
        let missing = absent.len();
        // The bodies the elections hold are forced in now; the follower asks
        // the network only for those still absent a retry later
        let absent_hashes: HashSet<BlockHash> = absent.iter().map(|(_, _, hash)| *hash).collect();
        // A block every node rolled back as late is held by no election: its
        // body was kept at the discard
        #[cfg(feature = "rai_protocol")]
        let bodies = {
            let mut bodies = bodies;
            let from_elections: HashSet<BlockHash> = bodies.iter().map(|b| b.hash()).collect();
            bodies.extend(
                absent_hashes
                    .iter()
                    .filter(|hash| !from_elections.contains(hash))
                    .filter_map(|hash| self.checkpoint_follower.discarded_body(hash)),
            );
            bodies
        };
        let mut supplied = Vec::new();
        for block in bodies {
            let hash = block.hash();
            if absent_hashes.contains(&hash)
                && self.block_processor_queue.push(BlockContext::new(
                    block,
                    BlockSource::Forced,
                    ChannelId::LOOPBACK,
                ))
            {
                supplied.push(hash);
            }
        }
        #[cfg(feature = "rai_protocol")]
        {
            self.checkpoint_follower.hold(absent);
            self.checkpoint_follower.supplied(&supplied);
        }
        #[cfg(not(feature = "rai_protocol"))]
        let _ = absent;
        let supplied_set: HashSet<&BlockHash> = supplied.iter().collect();
        let unsupplied: Vec<String> = absent_hashes
            .iter()
            .filter(|hash| !supplied_set.contains(hash))
            .take(40)
            .map(|hash| hash.to_string()[..8].to_string())
            .collect();
        crate::utils::diagnostic!(
            "EPOCH_RETAINED epoch={} retained={} held={} missing={} supplied={} unsupplied={:?}",
            epoch,
            held.len() + missing,
            held.len(),
            missing,
            supplied.len(),
            unsupplied
        );
    }

    fn clear_network_filter(&mut self, block: &Block) {
        let mut buffer = Vec::new();
        block
            .serialize_without_block_type(&mut buffer)
            .expect("Should serialize block successfully");
        self.network_filter.clear_bytes(&buffer);
    }
}
