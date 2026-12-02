mod active_elections_container;
mod aec_service;
mod apply_vote_helper;
mod checkpoint_state;
mod cooldown_controller;
mod epoch_close;
mod epoch_committees;
mod epoch_states;
mod profiled_lock;
pub(crate) use profiled_lock::{section, take_lock_profile};
mod recently_confirmed_cache;
mod root_container;
mod slot_states;
mod stats;
mod vote_records;
mod vote_router;

pub use active_elections_container::*;
pub use aec_service::{AecService, AecSnapshot, BucketSnapshot};
pub use cooldown_controller::AecCooldownReason;

pub use epoch_close::EpochCloseInfo;
pub use epoch_committees::CommitteeInfo;

use std::{collections::HashMap, isize, sync::Arc, time::Duration};

use rsnano_types::{
    Account, Amount, Block, BlockHash, BlockPriority, ConsensusEpoch, PublicKey, QualifiedRoot,
    SavedBlock, TimePriority, VoteError,
};

use super::{
    ReceivedVote,
    election::{ConfirmedElection, Election, ElectionBehavior, ElectionId},
};
use root_container::{Entry, RootContainer};

#[derive(Clone, Debug, PartialEq)]
pub struct ActiveElectionsConfig {
    /// Maximum number of simultaneous active elections (AEC size)
    pub max_elections: usize,
    /// Maximum cache size for recently_confirmed
    pub confirmation_cache: usize,
    /// RAI: an epoch ends this long after its first election started; zero
    /// never ends an epoch by time
    pub epoch_duration: Duration,
    /// RAI: whether this node casts account votes. A representative that
    /// does not still receives the epoch's votes, signs its report at the
    /// boundary and votes in the close: present for the handoff, absent
    /// from the voting. For the benchmark's silent representative.
    pub account_voting: bool,
    pub committee_model: crate::consensus::election::CommitteeModel,
    /// RAI: Δ_E of a round of an epoch's close election: a replica first
    /// votes the timeout value once it waited this long for a valid
    /// proposal. A round led by a representative which does not propose
    /// costs this long; a leader proposes as soon as it can derive a value
    pub close_round_timeout: Duration,
    /// RAI evaluation: append every vote this node signs to
    /// `signed-votes.log` in the data path before it is sent, for the
    /// equivocation audit of restart runs
    pub signed_vote_log: bool,
    /// RAI: how the durable signing records reach the disk
    pub signing_sync: SigningSync,
    /// RAI evaluation: how the account voting of one epoch overlaps the
    /// close of the epoch before it (see `EpochTransition`)
    pub epoch_transition: EpochTransition,
    /// RAI evaluation, not the protocol: this member leads the first round
    /// of every close, the rotation continuing from it. Set to a Byzantine
    /// member, every close starts with a faulty leader, the worst case of
    /// the round-robin schedule. Every node must use the same value.
    pub close_first_leader: Option<PublicKey>,
    /// RAI evaluation, not the protocol: what this node does as a Byzantine
    /// member; acted on in a `rai_byzantine` build only
    pub byzantine: crate::consensus::byzantine::ByzantineConfig,
    /// RAI: an ended epoch is left only once the checkpoint before it has
    /// been installed here for this long. A contested position takes no
    /// early first vote, and a left epoch signs nothing: were every close
    /// slower than an epoch - an equivocating member can make it so - no
    /// epoch would get a moment in which its contested positions may be
    /// voted, and they would never resolve. With closes faster than an
    /// epoch the predecessor is installed long before the epoch ends and
    /// nothing waits.
    pub epoch_vote_window: Duration,
    /// How soon an election may ask a representative again at the earliest,
    /// whatever its urgency. Zero (the default) keeps the urgency intervals,
    /// tuned to the dev network's 25 ms base latency, which suit replicas on
    /// one host; across wide-area links a request repeated before its reply
    /// could arrive only multiplies the load (a six-region run with a
    /// Byzantine member overfilled the request aggregators by 33 M hashes)
    pub min_request_interval: Duration,
}

/// RAI evaluation: how a validator moves from one epoch to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EpochTransition {
    /// The protocol: epoch e+1 account voting starts at the local boundary,
    /// while epoch e closes; the predecessor gate, the overlap exception,
    /// late notarization and the early-vote rule keep the two apart
    #[default]
    Pipelined,
    /// The stop-and-drain baseline: no instance of epoch e+1 is started
    /// before the checkpoint of epoch e is decided here. Blocks published
    /// in the meantime wait in the scheduler. Nothing is voted early, so
    /// the overlap exception and late notarization never apply.
    Pause,
}

/// RAI, "Correct validators persist their first vote and terminal state
/// before releasing signatures": how far the signing records are written
/// before the votes they record are released. The voter writes one
/// transaction per batch of votes (group commit) in every mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SigningSync {
    /// Written to the operating system only, like the ledger: a killed
    /// process loses nothing, a power loss may
    None,
    /// Every commit is synced by LMDB (fsync). On macOS an fsync reaches
    /// the drive but not necessarily its stable media
    #[default]
    Fsync,
    /// As `Fsync`, and the signing writes are also flushed through the
    /// drive's write cache (F_FULLFSYNC on macOS)
    Full,
}

impl Default for ActiveElectionsConfig {
    fn default() -> Self {
        Self {
            max_elections: 5000,
            confirmation_cache: 65536,
            epoch_duration: Duration::ZERO,
            account_voting: true,
            committee_model: Default::default(),
            close_round_timeout: Duration::from_secs(2),
            signed_vote_log: false,
            signing_sync: SigningSync::default(),
            epoch_transition: EpochTransition::default(),
            close_first_leader: None,
            byzantine: Default::default(),
            epoch_vote_window: Duration::from_secs(2),
            min_request_interval: Duration::ZERO,
        }
    }
}

pub enum AecFact {
    ElectionStarted(BlockHash, QualifiedRoot),
    ElectionConfirmed(ConfirmedElection),

    /// Ended ether confirmed or unconfirmed
    ElectionEnded(Election),

    /// Kudzu: the election holds a certificate and no longer occupies a
    /// slot in its priority bucket
    ElectionTerminated(ElectionId),

    /// RAI: new elections are now started in this epoch, and the report of
    /// the epoch left was taken at the switch, under the same lock that
    /// stopped its signing
    EpochAdvanced(ConsensusEpoch, Option<Arc<EpochReport>>),

    /// RAI evaluation, `EpochTransition::Pause`: the checkpoint the open
    /// epoch waited for is decided; the blocks held back start now
    VotingResumed(ConsensusEpoch),

    /// RAI: the committee of an epoch became known here. The close votes
    /// that waited for it in the vote cache - of the close counted in it as
    /// the new committee and of the one counted in it as the old - count now
    CommitteeDerived(ConsensusEpoch),

    /// RAI: a forked election left the AEC. A correct reporter must still
    /// supply the body of every candidate it voted, which its report may
    /// name ("Usable reports", body condition), and the ledger holds at most
    /// one of them
    ForkCandidatesErased(Vec<Block>),

    /// RAI: instances of a closed epoch opened after its certificate was
    /// seen got notarized: their blocks are not in the value finalized and
    /// are discarded, rolled back from the ledger
    LateBlocksDiscarded {
        epoch: ConsensusEpoch,
        hashes: Vec<BlockHash>,
    },

    /// RAI: the decided checkpoint of an epoch finalized these blocks beyond
    /// its predecessor. Installed: cemented in the ledger, where they are
    /// not already. `hashes` are checked against the ledger at once; `won`,
    /// the blocks an instance of this node finalized before the
    /// checkpoint, are on their way to the ledger already and are left to
    /// the checkpoint follower, which confirms them cemented on its own
    /// thread.
    CheckpointFinalized {
        epoch: ConsensusEpoch,
        hashes: Vec<BlockHash>,
        won: Vec<BlockHash>,
    },

    /// RAI: the retained blocks of a decided checkpoint the ledger follows,
    /// with their positions: "Recovery through a fresh child" extends them,
    /// so the ledger must hold them. A superseded recovery lock is left out.
    CheckpointRetained {
        epoch: ConsensusEpoch,
        retained: Vec<(Account, u64, BlockHash)>,
        /// The retained blocks the elections hold as fork candidates the
        /// ledger has not taken
        bodies: Vec<Block>,
    },

    BlockAddedToElection(BlockHash),
    BlockDiscarded(Block),
    BlockConfirmed(SavedBlock, ConfirmedElection),
    /// old winner + new winner block
    WinnerChanged(BlockHash, Block),

    VoteProcessed(
        ReceivedVote,
        Amount,
        HashMap<BlockHash, Result<(), VoteError>>,
    ),
    Recovered,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum AecInsertError {
    Stopped,
    Duplicate,
    /// RAI: the current epoch has ended and drains; new elections start
    /// once the next epoch has started
    Draining,
    /// RAI: the block's position is held as a retained fork by the decided
    /// checkpoint; "a checkpoint never reopens a retained position", the
    /// owner resolves it with a child
    Retained,

    /// This block or a fork got recently confirmed, so there is no need for a new election.
    RecentlyConfirmed,
}

#[derive(Default)]
pub struct ActiveElectionsInfo {
    pub max_elections: usize,
    pub total: usize,
    pub stale: usize,
    pub priority: usize,
    pub hinted: usize,
    pub optimistic: usize,
}

pub struct AecInsertRequest {
    pub block: SavedBlock,
    pub behavior: ElectionBehavior,
    pub priority: BlockPriority,
}

impl AecInsertRequest {
    pub fn new_hinted(block: SavedBlock, priority: BlockPriority) -> Self {
        Self {
            block,
            behavior: ElectionBehavior::Hinted,
            priority,
        }
    }

    pub fn new_optimistic(block: SavedBlock, priority: BlockPriority) -> Self {
        Self {
            block,
            behavior: ElectionBehavior::Optimistic,
            priority,
        }
    }

    pub fn new_manual(block: SavedBlock, priority: BlockPriority) -> Self {
        Self {
            block,
            behavior: ElectionBehavior::Manual,
            priority,
        }
    }

    pub fn new_priority(block: SavedBlock, priority: BlockPriority) -> Self {
        Self {
            block,
            behavior: ElectionBehavior::Priority,
            priority,
        }
    }
}

const AEC_STAT_KEY: &str = "active_elections";

/// Provides blocks for which an election should be scheduled
pub trait ElectionCandidateSource {
    fn should_schedule(&self, buckets: &[BucketInfo]) -> bool;

    fn next_candidate(
        &mut self,
        bucket_id: usize,
        vacancy: isize,
        lowest_priority: TimePriority,
    ) -> Option<ElectionCandidate>;
}

#[derive(Clone, PartialEq, Eq)]
pub struct BucketInfo {
    /// The lowest priority of all the elections which are currently in the bucket
    pub lowest_priority: BlockPriority,

    /// Number of elections which are currently in this bucket
    pub election_count: usize,

    /// Maximum number of elections in that bucket
    pub max_elections: usize,
}

impl BucketInfo {
    pub fn new(max_elections: usize) -> Self {
        Self {
            lowest_priority: BlockPriority::MIN,
            election_count: 0,
            max_elections,
        }
    }

    pub fn vacancy(&self) -> isize {
        self.max_elections as isize - self.election_count as isize
    }
}

pub struct ElectionCandidate {
    pub bucket_id: usize,
    pub block: SavedBlock,
    pub priority: BlockPriority,
}
