use std::sync::Arc;

use rsnano_ledger::{AnySet, Ledger};
use rsnano_types::{Account, Block, BlockHash};

use crate::consensus::{
    AecService, CheckpointFollower,
    election::{AccountSlot, CertifiedBlock, Receives},
};

/// RAI, "Usable reports", body condition: the owner-signed block bodies held
/// here, in the ledger, as an election's candidate, or rolled back by a late
/// instance's discard. Blocks reach these only through the block processor,
/// which checks the owner's signature.
pub struct BlockBodies {
    source: Option<BodySource>,
}

struct BodySource {
    ledger: Arc<Ledger>,
    active_elections: Arc<AecService>,
    discarded: Arc<CheckpointFollower>,
}

impl BodySource {
    /// A held block the ledger does not have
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
        }
    }

    /// Holds every block a report names, none of them a receive
    pub fn new_null() -> Self {
        Self { source: None }
    }

    /// A block held here
    pub fn block(&self, hash: &BlockHash) -> Option<Block> {
        let source = self.source.as_ref()?;
        if let Some(saved) = source.ledger.any().get_block(hash) {
            return Some((*saved).clone());
        }
        source.unsaved(hash)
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
        let Some(block) = source.unsaved(&named.hash) else {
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

    /// The send a held block receives, at its position
    pub fn receives(&self, hash: &BlockHash) -> Receives {
        let Some(source) = &self.source else {
            return Receives::Nothing;
        };
        let any = source.ledger.any();
        let link = match any.get_block(hash) {
            Some(saved) => any.block_dependencies(&saved).link(),
            None => match source.unsaved(hash) {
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
