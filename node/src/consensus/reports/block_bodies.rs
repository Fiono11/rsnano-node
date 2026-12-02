use std::sync::{Arc, Mutex};

use rsnano_ledger::{AnySet, ConfirmedSet, Ledger, LedgerSet};
use rsnano_types::{Account, Block, BlockHash};

use crate::consensus::{
    AecService, CheckpointFollower,
    bounded_hash_map::BoundedHashMap,
    election::{AccountSlot, CertifiedBlock, Receives},
};

/// RAI, "Usable reports", body condition: the owner-signed block bodies held
/// here, in the ledger, as an election's candidate, rolled back by a late
/// instance's discard, or kept from a forked election that left the AEC.
/// Blocks reach these only through the block processor, which checks the
/// owner's signature.
pub struct BlockBodies {
    source: Option<BodySource>,
    /// The candidates of forked elections that left the AEC, which the
    /// ledger does not hold: kept to report and serve them, never forced in
    erased: Mutex<BoundedHashMap<BlockHash, Block>>,
}

struct BodySource {
    ledger: Arc<Ledger>,
    active_elections: Arc<AecService>,
    discarded: Arc<CheckpointFollower>,
}

impl BodySource {
    /// A held block neither the ledger nor this store has
    fn unsaved(&self, hash: &BlockHash) -> Option<Block> {
        self.active_elections
            .candidate_block(hash)
            .or_else(|| self.discarded.discarded_body(hash))
    }
}

impl BlockBodies {
    pub fn new(
        ledger: Arc<Ledger>,
        active_elections: Arc<AecService>,
        discarded: Arc<CheckpointFollower>,
    ) -> Self {
        Self {
            source: Some(BodySource {
                ledger,
                active_elections,
                discarded,
            }),
            erased: Mutex::new(BoundedHashMap::new(Self::MAX_ERASED)),
        }
    }

    /// Holds every block a report names, none of them a receive
    pub fn new_null() -> Self {
        Self {
            source: None,
            erased: Mutex::new(BoundedHashMap::new(Self::MAX_ERASED)),
        }
    }

    /// The fork candidates kept after their elections left
    const MAX_ERASED: usize = 64 * 1024;

    /// Keeps the bodies of a forked election's candidates that the ledger
    /// does not hold
    pub fn keep_erased(&self, blocks: impl IntoIterator<Item = Block>) {
        let Some(source) = &self.source else {
            return;
        };
        let any = source.ledger.any();
        let mut erased = self.erased.lock().unwrap();
        for block in blocks {
            if !any.block_exists(&block.hash()) {
                erased.insert(block.hash(), block);
            }
        }
    }

    /// A held block the ledger does not have
    fn unsaved(&self, source: &BodySource, hash: &BlockHash) -> Option<Block> {
        source
            .unsaved(hash)
            .or_else(|| self.erased.lock().unwrap().get(hash).cloned())
    }

    /// A block held here
    pub fn block(&self, hash: &BlockHash) -> Option<Block> {
        let source = self.source.as_ref()?;
        if let Some(saved) = source.ledger.any().get_block(hash) {
            return Some((*saved).clone());
        }
        self.unsaved(source, hash)
    }

    /// Whether the block a report names is held here at the account, height
    /// and parent the report names
    pub fn holds(&self, named: &CertifiedBlock, parent: &BlockHash) -> bool {
        let Some(source) = &self.source else {
            return true;
        };
        let any = source.ledger.any();
        if let Some(saved) = any.get_block(&named.hash) {
            return saved.account() == named.account
                && saved.height() == named.height
                && saved.previous() == *parent;
        }
        let Some(block) = self.unsaved(source, &named.hash) else {
            return false;
        };
        if block.previous() != *parent {
            return false;
        }
        // An open block names its account; any other sits one above its
        // parent, on the parent's account
        if parent.is_zero() {
            return named.height == 1 && block.account_field() == Some(named.account);
        }
        let placed =
            |account: Account, height: u64| account == named.account && height + 1 == named.height;
        match any.get_block(parent) {
            Some(parent) => placed(parent.account(), parent.height()),
            None => false,
        }
    }

    /// Whether the block a report names, at the parent named, conflicts with
    /// this node's final chain of its account: at its own height, or at its
    /// parent's. No checkpoint keeps such a block, so its body is not needed.
    pub fn excluded(&self, named: &CertifiedBlock, parent: &BlockHash) -> bool {
        let Some(source) = &self.source else {
            return false;
        };
        let confirmed = source.ledger.confirmed();
        let Some(info) = confirmed.get_conf_info(&named.account) else {
            return false;
        };
        if info.height + 1 < named.height {
            return false;
        }
        // Down the final chain to the named block's height, or its parent's
        let mut hash = info.frontier;
        let mut height = info.height;
        while height > named.height {
            if info.height - height >= Self::EXCLUSION_WALK {
                return false;
            }
            let Some(block) = confirmed.get_block(&hash) else {
                return false;
            };
            hash = block.previous();
            height -= 1;
        }
        if height == named.height {
            hash != named.hash
        } else {
            hash != *parent
        }
    }

    /// How far below the final frontier the exclusion check looks
    const EXCLUSION_WALK: u64 = 1024;

    /// The send a held block receives, at its position
    pub fn receives(&self, hash: &BlockHash) -> Receives {
        let Some(source) = &self.source else {
            return Receives::Nothing;
        };
        let any = source.ledger.any();
        let link = match any.get_block(hash) {
            Some(saved) => any.block_dependencies(&saved).link(),
            None => match self.unsaved(source, hash) {
                Some(block) => any.dependencies_of_unsaved_block(&block).link(),
                None => return Receives::Unknown,
            },
        };
        let Some(send) = link else {
            return Receives::Nothing;
        };
        match any.get_block(&send) {
            Some(saved) => Receives::Send(AccountSlot::new(saved.account(), saved.height()), send),
            None => Receives::Unknown,
        }
    }
}
