use std::sync::{Arc, Mutex};

use rsnano_ledger::{AnySet, ConfirmedSet, Ledger, LedgerSet};
use rsnano_types::{Account, Amount, Block, BlockHash, SavedBlock};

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

    /// The send a held block receives, at its position, and whether the
    /// block can be inserted on its own parent ("Kept blocks are held and
    /// admissible")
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
        let Some(saved) = any.get_block(&send) else {
            return Receives::Unknown;
        };
        let facts = |hash: &BlockHash| match any.get_block(hash) {
            Some(saved) => Some(BlockFacts::of_saved(&saved)),
            None => self
                .unsaved(source, hash)
                .map(|block| BlockFacts::of_unsaved(&block)),
        };
        let sent = SentFacts {
            to: saved.destination(),
            amount: any.block_amount(&send),
        };
        match check_receive(hash, send, sent, &facts) {
            ReceiveCheck::Valid => {
                Receives::Send(AccountSlot::new(saved.account(), saved.height()), send)
            }
            ReceiveCheck::NotAReceive => Receives::Nothing,
            ReceiveCheck::Invalid => Receives::Invalid,
            ReceiveCheck::Unknown => Receives::Unknown,
        }
    }
}

/// What the receive check reads of a held block's body
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BlockFacts {
    previous: BlockHash,
    /// None: a legacy block not in the ledger, whose body has no balance
    balance: Option<Amount>,
    /// None: a legacy block not in the ledger, whose body names no account
    account: Option<Account>,
    /// The send the block may receive: a saved block's source, an unsaved
    /// block's source or link (the link of a send is an account, so it
    /// never equals a send's hash)
    source: Option<BlockHash>,
    /// Whether the body itself carries the balance it moves (a state block)
    states_balance: bool,
}

impl BlockFacts {
    fn of_saved(block: &SavedBlock) -> Self {
        Self {
            previous: block.previous(),
            balance: Some(block.balance()),
            account: Some(block.account()),
            source: block.source(),
            states_balance: matches!(**block, Block::State(_)),
        }
    }

    fn of_unsaved(block: &Block) -> Self {
        Self {
            previous: block.previous(),
            balance: block.balance_field(),
            account: block.account_field(),
            source: Some(block.source_or_link()),
            states_balance: matches!(block, Block::State(_)),
        }
    }
}

/// What the receive check reads of the send a block names
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SentFacts {
    /// None: the block is not a send
    to: Option<Account>,
    amount: Option<Amount>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReceiveCheck {
    Valid,
    /// The block's balance falls below its parent's: a send, whose link
    /// names an account
    NotAReceive,
    Invalid,
    /// A body the check reads is not held here
    Unknown,
}

/// RAI, "Kept blocks are held and admissible": whether a block that names
/// `send` as its source can be inserted on its own parent. `send` must be a
/// send to the block's account, a state block must receive exactly its
/// amount, and no ancestor of the block may have received it already. The
/// check reads block bodies only, never this node's current chain, so every
/// validator holding them decides the same; the ledger checks the same
/// things against the account's head, which a fork sibling is not built on.
fn check_receive(
    hash: &BlockHash,
    send: BlockHash,
    sent: SentFacts,
    facts: &dyn Fn(&BlockHash) -> Option<BlockFacts>,
) -> ReceiveCheck {
    let Some(block) = facts(hash) else {
        return ReceiveCheck::Unknown;
    };
    let parent = if block.previous.is_zero() {
        None
    } else {
        match facts(&block.previous) {
            Some(parent) => Some(parent),
            None => return ReceiveCheck::Unknown,
        }
    };
    let Some(account) = block.account.or(parent.and_then(|p| p.account)) else {
        return ReceiveCheck::Unknown;
    };
    if block.states_balance {
        let (Some(balance), Some(parent_balance)) = (
            block.balance,
            parent.map_or(Some(Amount::ZERO), |p| p.balance),
        ) else {
            return ReceiveCheck::Unknown;
        };
        if balance < parent_balance {
            return ReceiveCheck::NotAReceive;
        }
        let Some(amount) = sent.amount else {
            return ReceiveCheck::Unknown;
        };
        if balance - parent_balance != amount {
            return ReceiveCheck::Invalid;
        }
    }
    if sent.to != Some(account) {
        return ReceiveCheck::Invalid;
    }
    let mut ancestor = block.previous;
    while !ancestor.is_zero() {
        let Some(below) = facts(&ancestor) else {
            return ReceiveCheck::Unknown;
        };
        if below.source == Some(send) {
            return ReceiveCheck::Invalid;
        }
        ancestor = below.previous;
    }
    ReceiveCheck::Valid
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn a_receive_of_a_send_to_its_account_with_its_amount_is_valid() {
        let chain = Chain::new();
        assert_eq!(chain.check(), ReceiveCheck::Valid);
    }

    #[test]
    fn a_receive_of_another_amount_is_invalid() {
        let mut chain = Chain::new();
        chain.sent.amount = Some(Amount::raw(7));
        assert_eq!(chain.check(), ReceiveCheck::Invalid);
    }

    #[test]
    fn a_receive_of_a_send_to_another_account_is_invalid() {
        let mut chain = Chain::new();
        chain.sent.to = Some(Account::from(9));
        assert_eq!(chain.check(), ReceiveCheck::Invalid);
    }

    #[test]
    fn a_receive_of_a_block_that_is_not_a_send_is_invalid() {
        let mut chain = Chain::new();
        chain.sent.to = None;
        assert_eq!(chain.check(), ReceiveCheck::Invalid);
    }

    #[test]
    fn a_send_already_received_by_an_ancestor_cannot_be_received_again() {
        let mut chain = Chain::new();
        chain.blocks.get_mut(&OPEN).unwrap().source = Some(SEND);
        assert_eq!(chain.check(), ReceiveCheck::Invalid);
    }

    #[test]
    fn a_block_whose_balance_falls_is_a_send_and_receives_nothing() {
        let mut chain = Chain::new();
        chain.blocks.get_mut(&RECEIVE).unwrap().balance = Some(Amount::raw(1));
        assert_eq!(chain.check(), ReceiveCheck::NotAReceive);
    }

    #[test]
    fn a_missing_ancestor_body_leaves_the_check_open() {
        let mut chain = Chain::new();
        chain.blocks.remove(&OPEN);
        assert_eq!(chain.check(), ReceiveCheck::Unknown);
    }

    /* Test helpers */

    const OPEN: BlockHash = BlockHash::from_bytes([1; 32]);
    const PARENT: BlockHash = BlockHash::from_bytes([2; 32]);
    const RECEIVE: BlockHash = BlockHash::from_bytes([3; 32]);
    const SEND: BlockHash = BlockHash::from_bytes([4; 32]);

    /// An account opened by another send, a change on it, and a receive of
    /// 5 raw from `SEND` on the change
    struct Chain {
        blocks: HashMap<BlockHash, BlockFacts>,
        sent: SentFacts,
    }

    impl Chain {
        fn new() -> Self {
            let account = Some(Account::from(1));
            let state = |previous, balance, source| BlockFacts {
                previous,
                balance: Some(Amount::raw(balance)),
                account,
                source,
                states_balance: true,
            };
            let blocks = HashMap::from([
                (OPEN, state(BlockHash::ZERO, 10, Some(BlockHash::from(8)))),
                (PARENT, state(OPEN, 10, None)),
                (RECEIVE, state(PARENT, 15, Some(SEND))),
            ]);
            Self {
                blocks,
                sent: SentFacts {
                    to: account,
                    amount: Some(Amount::raw(5)),
                },
            }
        }

        fn check(&self) -> ReceiveCheck {
            check_receive(&RECEIVE, SEND, self.sent, &|hash| {
                self.blocks.get(hash).copied()
            })
        }
    }
}
