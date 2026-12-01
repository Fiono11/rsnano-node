use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

use imbl::OrdMap;

use super::layer_map::TwoLayerMap;
use rsnano_types::{Account, Amount, Blake2HashBuilder, BlockHash, ConsensusEpoch, PublicKey};

use super::{Certification, CertifiedBlock, CertifiedState, ResidualKind, ResidualVotes};

/// A position in an account forest. The slot follows from the parent: a block
/// whose parent sits at slot v-1 is at slot v.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountSlot {
    pub account: Account,
    pub height: u64,
}

impl AccountSlot {
    pub fn new(account: Account, height: u64) -> Self {
        Self { account, height }
    }
}

/// Where a block sits and which block it follows
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockPlacement {
    pub slot: AccountSlot,
    /// The parent account block; zero for the first block of an account
    pub previous: BlockHash,
}

/// A block at a slot with the branch it continues. Two blocks at one account
/// slot conflict, and the parent each names is what says which branch it
/// belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlacedBlock {
    pub hash: BlockHash,
    pub previous: BlockHash,
}

impl PlacedBlock {
    pub fn new(hash: BlockHash, previous: BlockHash) -> Self {
        Self { hash, previous }
    }
}

/// What the derivation needs to know about a block body. Rule 2 of the
/// derivation asks for a full body with valid owner authentication, a valid
/// parent chain and valid external dependencies; a block this can not place
/// is one the deriving validator does not hold, and it is not included.
pub trait BlockIndex {
    fn placement(&self, hash: &BlockHash) -> Option<BlockPlacement>;
}

/// RAI: one of the N-f reports an epoch proposal selects, as the deriving
/// validator reconstructed it
#[derive(Clone, Copy, Debug)]
pub struct SelectedReport<'a> {
    /// The reporting validator. `M_Q` and `FirstCount_Q` count a reporter
    /// once however many votes it recorded, so the identity is needed to
    /// tell two reports apart.
    pub reporter: PublicKey,
    /// Its weight in the committee the reports are counted in. The thresholds
    /// of this implementation are weights rather than validator counts, so
    /// `f + p + 1` is a weight here too.
    pub weight: Amount,
    pub certified: &'a CertifiedState,
    pub residual: &'a ResidualVotes,
}

/// What `BuildState` reads of a selected report: a whole report, or the
/// part of one that names a single account (an account's derivation reads
/// nothing of the others)
pub trait ReportView {
    fn reporter(&self) -> PublicKey;
    fn weight(&self) -> Amount;
    /// The changed entries and the unfinalized entries kept of the
    /// inherited base, in canonical order
    fn derivation_entries(&self) -> impl Iterator<Item = (CertifiedBlock, Certification)> + '_;
    /// The residual records, in canonical order, each with its parent
    fn residual_entries(
        &self,
    ) -> impl Iterator<Item = (CertifiedBlock, ResidualKind, BlockHash)> + '_;
    /// Whether the report's certified state tags the block N or F
    fn summarizes(&self, hash: &BlockHash) -> bool;
}

impl ReportView for SelectedReport<'_> {
    fn reporter(&self) -> PublicKey {
        self.reporter
    }

    fn weight(&self) -> Amount {
        self.weight
    }

    fn derivation_entries(&self) -> impl Iterator<Item = (CertifiedBlock, Certification)> + '_ {
        self.certified
            .changed_or_unfinalized()
            .map(|(block, entry)| (*block, *entry))
    }

    fn residual_entries(
        &self,
    ) -> impl Iterator<Item = (CertifiedBlock, ResidualKind, BlockHash)> + '_ {
        self.residual.entries()
    }

    fn summarizes(&self, hash: &BlockHash) -> bool {
        self.certified.summarizes(hash)
    }
}

/// RAI: the decided state of an epoch, `S_e = (L_e, Sigma_e)`. `L_e` is the
/// checkpoint ledger: the finalized block at each account slot, and the
/// conflicting blocks a slot kept without application effect. `Sigma_e` is
/// the replay of the finalized blocks alone, which here is the finalized
/// frontier of every account: what the committee of the epoch is derived
/// from, and what never rolls back.
/// Checkpoint retention is not a report N/F tag and never implies finality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RetainedKind {
    Ancestor = 0,
    Notarized = 2,
    Recovery = 3,
}

/// The strength of a lock record: a notarization lock (Rule 1, a
/// represented NC) or a recovery record (Rule 2, reporter first votes)
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum LockStrength {
    Notarization = 2,
    Recovery = 3,
}

/// RAI, Section 3.3: a lock record names its block, its strength, and its
/// origin, the epoch whose potential finality it protects. A block may carry
/// several recovery records, at most one per origin; each is discharged
/// separately, and only by evidence of its own origin epoch. The block stays
/// retained while any of its records survives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LockRecord {
    pub strength: LockStrength,
    pub origin: ConsensusEpoch,
}

impl LockRecord {
    pub fn notarization(origin: ConsensusEpoch) -> Self {
        Self {
            strength: LockStrength::Notarization,
            origin,
        }
    }

    pub fn recovery(origin: ConsensusEpoch) -> Self {
        Self {
            strength: LockStrength::Recovery,
            origin,
        }
    }
}

/// RAI: a lock record a block bypasses, and the block whose exclusion
/// witness of the record's origin would discharge it: the bypassing branch's
/// block at the first position where it diverges from the record's block
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BypassedRecord {
    /// The retained block carrying the record
    pub holder: BlockHash,
    pub record: LockRecord,
    /// The bypassing branch's block at the first divergent position
    pub target: BlockHash,
}

/// RAI, "matching-origin discharge": a recovery record of origin `o` on a
/// block `B'` is discharged by an exclusion witness `XW_o(B)` for a block `B`
/// that conflicts with `B'`. Account exclusion then proves that no epoch-`o`
/// final certificate for `B'` can exist. Evidence of any other epoch does not
/// discharge the record, and a notarization lock is never bypassed. The one
/// rule for voting, for rechecking early work at installation, and for
/// BuildState; `witness` tells whether the evidence the caller may use holds
/// an exclusion witness for a block in an epoch.
pub fn discharged(
    bypassed: &BypassedRecord,
    witness: &dyn Fn(ConsensusEpoch, &BlockHash) -> bool,
) -> bool {
    bypassed.record.strength == LockStrength::Recovery
        && witness(bypassed.record.origin, &bypassed.target)
}

/// The blocks of a branch by height, from a block down to finalized history
pub type Branch = BTreeMap<u64, BlockHash>;

/// The maps are persistent: a copy shares what it does not change, so that
/// a derivation, a report base and an installation cost what the epoch
/// changed, not the whole finalized history.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EpochLedger {
    /// The finalized block at a slot, by account finalization or by the
    /// epoch decision
    finalized: TwoLayerMap<AccountSlot, PlacedBlock>,
    /// The conflicting blocks a slot kept: checkpoint-notarized, provisional,
    /// with no application effect
    notarized: BTreeMap<AccountSlot, BTreeSet<PlacedBlock>>,
    /// The lock records of each lock target. A retained block without an
    /// entry is held as an ancestor of one.
    locks: BTreeMap<BlockHash, BTreeSet<LockRecord>>,
    /// The set hash of `finalized`, kept up to date with it
    finalized_hash: SetHash,
    /// The frontier of each account in `finalized`: its highest finalized
    /// height with every height below it finalized, kept up to date with it
    frontiers: OrdMap<Account, (u64, BlockHash)>,
    /// One account's part of a state (`account_part`): a derivation of the
    /// account reads and writes it, and nothing hashes it or counts its
    /// frontiers, so neither is kept
    part: bool,
    /// While a derivation tracks them, the slots it finalized beyond its
    /// predecessor
    fresh: FreshFinals,
}

/// RAI: the slots a derivation finalized beyond the state it started from,
/// in the order it finalized them; None when not tracked, or when a slot
/// changed its finalized block. Not part of the state: two states holding
/// the same blocks are equal, hash and encode alike, whatever each recorded.
#[derive(Clone, Debug, Default)]
struct FreshFinals(Option<Vec<AccountSlot>>);

impl PartialEq for FreshFinals {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for FreshFinals {}

impl EpochLedger {
    /// RAI: what this state finalized beyond `previous`, if it was derived
    /// from it and recorded so: finality only grows, so a record of new
    /// slots none of which `previous` finalized, that accounts for every
    /// finalized slot `previous` does not hold, is exactly the difference
    pub fn finalized_beyond(&self, previous: &EpochLedger) -> Option<&[AccountSlot]> {
        let fresh = self.fresh.0.as_deref()?;
        (previous.finalized.len() + fresh.len() == self.finalized.len()
            && fresh
                .iter()
                .all(|slot| !previous.finalized.contains_key(slot)))
        .then_some(fresh)
    }

    /// RAI: what this state finalized beyond `previous`, whether or not a
    /// derivation recorded it (a state fetched from another replica does
    /// not): the slots finalized here and not there. None if `previous`
    /// finalized anything this state does not hold as it is. A comparison
    /// skips what the two states share.
    pub fn finalized_since(&self, previous: &EpochLedger) -> Option<Vec<AccountSlot>> {
        let mut fresh = Vec::new();
        let mut held = previous.finalized.iter().peekable();
        for (slot, block) in &self.finalized {
            match held.peek() {
                Some((at, placed)) if *at == slot => {
                    if *placed != block {
                        return None;
                    }
                    held.next();
                }
                Some((at, _)) if *at < slot => return None,
                _ => fresh.push(*slot),
            }
        }
        held.peek().is_none().then_some(fresh)
    }

    /// RAI: the report base of the epoch after this state, from the base
    /// of this state's own epoch, the projection of the `previous` state it
    /// was derived from, and the slots it finalized beyond it: the base with
    /// the fresh finalized blocks added and the retained positions restated.
    /// The same base `report_ledger` and `into_report_base` make, in the
    /// time of the changes and one copy of the base's maps.
    pub fn next_report_base(
        &self,
        base: &Arc<CertifiedState>,
        fresh: &[AccountSlot],
    ) -> (CertifiedState, bool) {
        use super::{Certification, CertifiedBlock, CertifiedStatus};
        let mut next = CertifiedState::over(base);
        let inherited: Vec<CertifiedBlock> = base.unfinalized().map(|(block, _)| *block).collect();
        for block in &inherited {
            next.remove(block);
        }
        for slot in fresh {
            let block = self.finalized[slot];
            next.set(
                CertifiedBlock::new(slot.account, slot.height, block.hash),
                Certification {
                    status: CertifiedStatus::Finalized,
                    previous: block.previous,
                },
            );
        }
        for (slot, blocks) in &self.notarized {
            for block in blocks {
                let status = match self.retained_kind(&block.hash) {
                    RetainedKind::Notarized => CertifiedStatus::Notarized,
                    RetainedKind::Recovery | RetainedKind::Ancestor => CertifiedStatus::Recovery,
                };
                next.set(
                    CertifiedBlock::new(slot.account, slot.height, block.hash),
                    Certification {
                        status,
                        previous: block.previous,
                    },
                );
            }
        }
        next.into_flat_base()
    }

    /// Canonical inherited report projection. Uncertified selected ancestors
    /// retain their predecessor protection; they never acquire an NC here.
    pub fn report_ledger(&self) -> CertifiedState {
        use super::{CertifiedBlock, CertifiedStatus};
        let mut report = CertifiedState::new();
        for (slot, block) in &self.finalized {
            report.certify(
                CertifiedBlock::new(slot.account, slot.height, block.hash),
                block.previous,
                CertifiedStatus::Finalized,
            );
        }
        for (slot, blocks) in &self.notarized {
            for block in blocks {
                let status = match self.retained_kind(&block.hash) {
                    RetainedKind::Notarized => CertifiedStatus::Notarized,
                    RetainedKind::Recovery | RetainedKind::Ancestor => CertifiedStatus::Recovery,
                };
                report.certify(
                    CertifiedBlock::new(slot.account, slot.height, block.hash),
                    block.previous,
                    status,
                );
            }
        }
        report
    }

    pub fn retains(&self, slot: &AccountSlot) -> bool {
        self.notarized.contains_key(slot)
    }

    pub fn is_locked(&self, slot: &AccountSlot, hash: &BlockHash) -> bool {
        self.notarized
            .get(slot)
            .is_some_and(|blocks| blocks.iter().any(|b| b.hash == *hash))
    }

    pub fn valid_recovery_entry(
        &self,
        slot: &AccountSlot,
        hash: BlockHash,
        previous: BlockHash,
    ) -> bool {
        self.retained_kind(&hash) != RetainedKind::Notarized
            && self
                .notarized
                .get(slot)
                .is_some_and(|blocks| blocks.contains(&PlacedBlock::new(hash, previous)))
    }

    /// The height of the account's finalized tip
    pub fn finalized_depth(&self, account: Account) -> Option<u64> {
        self.finalized
            .last_in(AccountSlot::new(account, 0)..=AccountSlot::new(account, u64::MAX))
            .map(|(s, _)| s.height)
    }

    pub fn retained_depth(&self, account: Account) -> Option<u64> {
        self.notarized
            .range(AccountSlot::new(account, 0)..=AccountSlot::new(account, u64::MAX))
            .next_back()
            .map(|(s, _)| s.height)
    }

    /// Only maximum-depth retained tips may receive a fresh resolving child.
    pub fn locks(&self) -> impl Iterator<Item = (&AccountSlot, BlockHash)> {
        self.notarized
            .iter()
            .filter(|(slot, _)| self.retained_depth(slot.account) == Some(slot.height))
            .flat_map(|(slot, blocks)| blocks.iter().map(move |b| (slot, b.hash)))
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// The strongest lock a block carries: a notarization lock if any record
    /// is one, a recovery lock if it carries recovery records only
    pub fn retained_kind(&self, hash: &BlockHash) -> RetainedKind {
        let Some(records) = self.locks.get(hash) else {
            return RetainedKind::Ancestor;
        };
        if records
            .iter()
            .any(|record| record.strength == LockStrength::Notarization)
        {
            RetainedKind::Notarized
        } else if records.is_empty() {
            RetainedKind::Ancestor
        } else {
            RetainedKind::Recovery
        }
    }

    /// The branch a retained block continues: the block and its retained
    /// ancestors, down to the finalized history the branches share
    fn retained_branch(&self, slot: AccountSlot, hash: BlockHash) -> Branch {
        let mut branch = Branch::new();
        let (mut at, mut hash) = (slot, hash);
        loop {
            branch.insert(at.height, hash);
            let Some(block) = self
                .notarized
                .get(&at)
                .and_then(|blocks| blocks.iter().find(|block| block.hash == hash))
            else {
                break;
            };
            if at.height <= 1 || block.previous.is_zero() {
                break;
            }
            at = AccountSlot::new(at.account, at.height - 1);
            if self.finalized(&at).is_some() {
                break;
            }
            hash = block.previous;
        }
        branch
    }

    /// The branch a block placed at a position continues, as far as this
    /// state can tell: the block, its parent, and below a retained parent
    /// the parent's retained branch
    pub fn branch_of(&self, slot: AccountSlot, hash: BlockHash, previous: BlockHash) -> Branch {
        let mut branch = Branch::new();
        branch.insert(slot.height, hash);
        if slot.height > 1 && !previous.is_zero() {
            let parent = AccountSlot::new(slot.account, slot.height - 1);
            if self.finalized(&parent).is_none() {
                if self.is_locked(&parent, &previous) {
                    branch.extend(self.retained_branch(parent, previous));
                } else {
                    branch.insert(parent.height, previous);
                }
            }
        }
        branch
    }

    /// RAI: the lock records a branch of an account bypasses: those on every
    /// retained block whose own branch diverges from it, each with the
    /// branch's block at the first divergent position. A branch that runs
    /// through a retained block, or that a retained block continues, is
    /// compatible with its records.
    pub fn bypassed_records(&self, account: Account, branch: &Branch) -> Vec<BypassedRecord> {
        let mut bypassed = Vec::new();
        if branch.is_empty() {
            return bypassed;
        }
        let range = AccountSlot::new(account, 0)..=AccountSlot::new(account, u64::MAX);
        for (slot, blocks) in self.notarized.range(range) {
            for block in blocks {
                let Some(records) = self.locks.get(&block.hash).filter(|r| !r.is_empty()) else {
                    continue;
                };
                let held = self.retained_branch(*slot, block.hash);
                let divergent = held
                    .iter()
                    .find_map(|(height, hash)| branch.get(height).filter(|mine| *mine != hash));
                if let Some(target) = divergent {
                    bypassed.extend(records.iter().map(|record| BypassedRecord {
                        holder: block.hash,
                        record: *record,
                        target: *target,
                    }));
                }
            }
        }
        bypassed
    }

    /// RAI, "a rival at a retained position is refused while any record on
    /// the retained block survives": whether a block placed at a position may
    /// be voted on, given the exclusion witnesses the caller holds
    pub fn admits(
        &self,
        slot: AccountSlot,
        hash: BlockHash,
        previous: BlockHash,
        witness: &dyn Fn(ConsensusEpoch, &BlockHash) -> bool,
    ) -> bool {
        if self.retained_depth(slot.account).is_none() {
            return true;
        }
        self.bypassed_records(slot.account, &self.branch_of(slot, hash, previous))
            .iter()
            .all(|bypassed| discharged(bypassed, witness))
    }

    /// Whether a block placed by the parent it names bypasses a lock record
    /// of this state: no vote for it is admitted without an exclusion
    /// witness
    pub fn bypasses_record(&self, block: &CertifiedBlock, previous: &BlockHash) -> bool {
        !self.admits(
            AccountSlot::new(block.account, block.height),
            block.hash,
            *previous,
            &|_, _| false,
        )
    }

    /// Drops one lock record of a block; true if it was the block's last
    fn discharge(&mut self, holder: &BlockHash, record: &LockRecord) -> bool {
        let Some(records) = self.locks.get_mut(holder) else {
            return false;
        };
        if !records.remove(record) || !records.is_empty() {
            return false;
        }
        self.locks.remove(holder);
        true
    }

    /// "A block leaves R_Q only when none of its records survives and it is
    /// not an ancestor of a block with a surviving record": the retained
    /// blocks of an account that carry no record and continue no branch a
    /// record holder runs through go
    fn release_unlocked(&mut self, account: Account) {
        let range = AccountSlot::new(account, 0)..=AccountSlot::new(account, u64::MAX);
        let mut kept: BTreeSet<BlockHash> = BTreeSet::new();
        for (slot, blocks) in self.notarized.range(range.clone()) {
            for block in blocks {
                if self.locks.contains_key(&block.hash) {
                    kept.extend(self.retained_branch(*slot, block.hash).values().copied());
                }
            }
        }
        let slots: Vec<AccountSlot> = self.notarized.range(range).map(|(slot, _)| *slot).collect();
        for slot in slots {
            let blocks = self.notarized.get_mut(&slot).expect("listed above");
            blocks.retain(|block| kept.contains(&block.hash));
            if blocks.is_empty() {
                self.notarized.remove(&slot);
            }
        }
    }

    /// Drops the slots left with no retained block
    fn drop_empty_retained(&mut self) {
        let empty: Vec<AccountSlot> = self
            .notarized
            .iter()
            .filter(|(_, blocks)| blocks.is_empty())
            .map(|(slot, _)| *slot)
            .collect();
        for slot in empty {
            self.notarized.remove(&slot);
        }
    }

    /// Whether a block retained at a position carries a recovery record of
    /// the given origin: evidence of that epoch for a rival at the position
    /// may discharge it
    pub fn carries_recovery_record(&self, slot: &AccountSlot, origin: ConsensusEpoch) -> bool {
        self.notarized.get(slot).is_some_and(|blocks| {
            blocks.iter().any(|block| {
                self.lock_records(&block.hash).any(|record| {
                    record.strength == LockStrength::Recovery && record.origin == origin
                })
            })
        })
    }

    /// The lock records a block carries, in canonical order
    pub fn lock_records(&self, hash: &BlockHash) -> impl Iterator<Item = LockRecord> + '_ {
        self.locks.get(hash).into_iter().flatten().copied()
    }

    /// Adds a lock record to a block. A record of a given strength and
    /// origin is held once.
    fn add_lock(&mut self, hash: BlockHash, record: LockRecord) {
        self.locks.entry(hash).or_default().insert(record);
    }

    pub fn finalized(&self, slot: &AccountSlot) -> Option<BlockHash> {
        self.finalized.get(slot).map(|block| block.hash)
    }

    pub fn is_finalized(&self, slot: &AccountSlot, hash: &BlockHash) -> bool {
        self.finalized(slot) == Some(*hash)
    }

    /// The blocks a slot kept without deciding between them
    pub fn notarized(&self, slot: &AccountSlot) -> Vec<BlockHash> {
        self.notarized
            .get(slot)
            .map(|blocks| blocks.iter().map(|block| block.hash).collect())
            .unwrap_or_default()
    }

    pub fn finalized_slots(&self) -> impl Iterator<Item = (&AccountSlot, &PlacedBlock)> {
        self.finalized.iter()
    }

    /// Where every block this state holds sits: what places an inherited
    /// provisional block, which the current reports need not mention at all
    pub fn placements(&self) -> impl Iterator<Item = (BlockHash, BlockPlacement)> + '_ {
        let finalized = self.finalized.iter().map(|(slot, block)| (slot, block));
        let notarized = self
            .notarized
            .iter()
            .flat_map(|(slot, blocks)| blocks.iter().map(move |block| (slot, block)));
        finalized.chain(notarized).map(|(slot, block)| {
            (
                block.hash,
                BlockPlacement {
                    slot: *slot,
                    previous: block.previous,
                },
            )
        })
    }

    pub fn finalized_count(&self) -> usize {
        self.finalized.len()
    }

    /// The blocks retained at one position, with the parents they were
    /// placed on
    pub fn placed_at(&self, slot: &AccountSlot) -> Vec<PlacedBlock> {
        self.notarized
            .get(slot)
            .map(|blocks| blocks.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Every retained (unresolved) block with its position, parents before
    /// children: the branches a ledger must hold to follow this checkpoint
    pub fn retained_blocks(&self) -> Vec<(AccountSlot, PlacedBlock)> {
        self.notarized
            .iter()
            .flat_map(|(slot, blocks)| blocks.iter().map(move |block| (*slot, *block)))
            .collect()
    }

    /// Whether the checkpoint retains this block on an unresolved branch
    /// Whether the checkpoint retains this block as a lock target. Called
    /// per evidence block on the network path, so a map lookup: retained
    /// ancestors without a lock of their own are not followed individually.
    pub fn retains_block(&self, hash: &BlockHash) -> bool {
        self.locks.contains_key(hash)
    }

    pub fn notarized_count(&self) -> usize {
        self.notarized.values().map(|hashes| hashes.len()).sum()
    }

    /// Sigma_e: the finalized frontier of every account, which is the replay
    /// of its finalized blocks in parent order.
    ///
    /// The frontier is the top of the account's *contiguous* finalized chain,
    /// so it stops below the first slot the epoch did not decide. Taking the
    /// highest finalized slot instead would skip over an undecided one and
    /// count a balance the account reached through blocks the state does not
    /// hold: the account's sends below the gap would not have reduced it
    /// while the receivers of those sends counted the coins, which is the
    /// same money counted twice. Weights are derived from this, and they sum
    /// to the whole supply when every account is counted once, so there is no
    /// headroom for counting anything twice.
    pub fn frontiers(&self) -> BTreeMap<Account, (u64, BlockHash)> {
        self.frontier_entries().collect()
    }

    /// `frontiers`, read from the map kept with the finalized blocks
    pub fn frontier_entries(&self) -> impl Iterator<Item = (Account, (u64, BlockHash))> + '_ {
        self.frontiers
            .iter()
            .map(|(account, frontier)| (*account, *frontier))
    }

    /// A whole finalized history at once, as read back from bytes: the set
    /// hash is summed on every core and the frontiers found in one pass
    fn set_finalized(&mut self, blocks: Vec<(AccountSlot, PlacedBlock)>) {
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let chunk = blocks.len().div_ceil(threads).max(1);
        let sums: Vec<SetHash> = std::thread::scope(|scope| {
            let workers: Vec<_> = blocks
                .chunks(chunk)
                .map(|part| {
                    scope.spawn(move || {
                        let mut sum = SetHash::default();
                        for (slot, block) in part {
                            sum.add(&finalized_item(slot, block));
                        }
                        sum
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|w| w.join().expect("set hash worker"))
                .collect()
        });
        for sum in sums {
            self.finalized_hash.combine(&sum);
        }
        self.finalized = blocks.into_iter().collect();
        // Each account's slots come in height order: its frontier advances
        // while the chain has no gap
        self.frontiers = OrdMap::new();
        let mut walk: Option<(Account, u64, BlockHash)> = None;
        for (slot, block) in &self.finalized {
            match &mut walk {
                Some((account, height, hash)) if *account == slot.account => {
                    if slot.height == *height + 1 {
                        (*height, *hash) = (slot.height, block.hash);
                    }
                }
                _ => {
                    if let Some((account, height, hash)) = walk.take()
                        && height > 0
                    {
                        self.frontiers.insert(account, (height, hash));
                    }
                    walk = Some(if slot.height == 1 {
                        (slot.account, 1, block.hash)
                    } else {
                        (slot.account, 0, BlockHash::ZERO)
                    });
                }
            }
        }
        if let Some((account, height, hash)) = walk
            && height > 0
        {
            self.frontiers.insert(account, (height, hash));
        }
    }

    /// Finalizes a block at a slot and keeps the set hash and the account's
    /// frontier up to date. The block held at the slot before, if any.
    fn insert_finalized(&mut self, slot: AccountSlot, block: PlacedBlock) -> Option<PlacedBlock> {
        let held = self.finalized.insert(slot, block);
        if held == Some(block) || self.part {
            return held;
        }
        if let Some(held) = held {
            self.finalized_hash.remove(&finalized_item(&slot, &held));
        }
        self.finalized_hash.add(&finalized_item(&slot, &block));
        self.refresh_frontier(slot, held.is_some());
        held
    }

    /// The frontier of `slot.account` after its slot changed: it advances
    /// while the chain has no gap, and a replaced block is walked again from
    /// the account's first height
    fn refresh_frontier(&mut self, slot: AccountSlot, replaced: bool) {
        let account = slot.account;
        let (mut height, mut hash) = self
            .frontiers
            .get(&account)
            .copied()
            .unwrap_or((0, BlockHash::ZERO));
        if replaced || slot.height <= height {
            (height, hash) = (0, BlockHash::ZERO);
        } else if slot.height != height + 1 {
            return;
        }
        let above = AccountSlot::new(account, height + 1)..=AccountSlot::new(account, u64::MAX);
        for (at, block) in self.finalized.range(above) {
            if at.height != height + 1 {
                break;
            }
            (height, hash) = (at.height, block.hash);
        }
        if height > 0 {
            self.frontiers.insert(account, (height, hash));
        } else {
            self.frontiers.remove(&account);
        }
    }

    /// `d_e`: the hash an epoch proposal carries. Two validators that derived
    /// the same state from the same reports obtain the same hash.
    pub fn state_hash(&self) -> BlockHash {
        debug_assert!(!self.part, "an account part keeps no set hash");
        // The finalized blocks enter by their set hash, kept with them: the
        // hash costs the retained positions, not the finalized history
        let mut builder = Blake2HashBuilder::new()
            .update(b"RAI epoch state v4 set hash")
            .update((self.finalized.len() as u64).to_le_bytes())
            .update(self.finalized_hash.to_bytes());
        for (slot, blocks) in &self.notarized {
            for block in blocks {
                builder = builder
                    .update([self.retained_kind(&block.hash) as u8])
                    .update(slot.account.as_bytes())
                    .update(slot.height.to_le_bytes())
                    .update(block.hash.as_bytes())
                    .update(block.previous.as_bytes());
                // The lock records are part of S_e: two states that retain
                // the same block under records of different origins differ
                for record in self.lock_records(&block.hash) {
                    builder = builder
                        .update([record.strength as u8])
                        .update(record.origin.as_u64().to_le_bytes());
                }
            }
        }
        builder.build()
    }

    /// The whole state as bytes, for the durable epoch records of a restart:
    /// the finalized blocks, the retained ones and every lock record, each
    /// section a count and its entries
    pub fn to_bytes(&self) -> Vec<u8> {
        const PLACED: usize = 32 + 8 + 32 + 32;
        let retained: usize = self.notarized.values().map(|blocks| blocks.len()).sum();
        let records: usize = self.locks.values().map(|records| records.len()).sum();
        let mut bytes =
            Vec::with_capacity(12 + PLACED * (self.finalized.len() + retained) + 41 * records);
        let placed = |bytes: &mut Vec<u8>, slot: &AccountSlot, block: &PlacedBlock| {
            bytes.extend_from_slice(slot.account.as_bytes());
            bytes.extend_from_slice(&slot.height.to_be_bytes());
            bytes.extend_from_slice(block.hash.as_bytes());
            bytes.extend_from_slice(block.previous.as_bytes());
        };
        bytes.extend_from_slice(&(self.finalized.len() as u32).to_be_bytes());
        for (slot, block) in &self.finalized {
            placed(&mut bytes, slot, block);
        }
        bytes.extend_from_slice(&(retained as u32).to_be_bytes());
        for (slot, blocks) in &self.notarized {
            for block in blocks {
                placed(&mut bytes, slot, block);
            }
        }
        bytes.extend_from_slice(&(records as u32).to_be_bytes());
        for (hash, records) in &self.locks {
            for record in records {
                bytes.extend_from_slice(hash.as_bytes());
                bytes.push(record.strength as u8);
                bytes.extend_from_slice(&record.origin.as_u64().to_be_bytes());
            }
        }
        bytes
    }

    /// RAI: this state as its change over `previous`, for the durable
    /// record: the slots finalized beyond it and the whole retained part,
    /// in the format of `to_bytes`. None if this state is not `previous`
    /// with finalized slots added.
    pub fn delta_bytes(&self, previous: &EpochLedger) -> Option<Vec<u8>> {
        let fresh = self
            .finalized_beyond(previous)
            .map(<[AccountSlot]>::to_vec)
            .or_else(|| self.finalized_since(previous))?;
        let mut delta = EpochLedger {
            part: true,
            ..EpochLedger::new()
        };
        for slot in fresh {
            delta.insert_finalized(slot, self.finalized[&slot]);
        }
        delta.notarized = self.notarized.clone();
        delta.locks = self.locks.clone();
        Some(delta.to_bytes())
    }

    /// The state `delta_bytes` described over `previous`; None for bytes it
    /// did not write or that finalize a slot `previous` already holds
    pub fn with_delta(previous: &EpochLedger, bytes: &[u8]) -> Option<EpochLedger> {
        let delta = Self::from_bytes(bytes)?;
        let mut state = previous.clone();
        state.fresh = FreshFinals::default();
        for (slot, block) in &delta.finalized {
            if state.finalized.contains_key(slot) {
                return None;
            }
            state.insert_finalized(*slot, *block);
        }
        state.notarized = delta.notarized;
        state.locks = delta.locks;
        Some(state)
    }

    /// The state `to_bytes` wrote; None for bytes it did not write
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mut reader = ByteReader(bytes);
        let mut state = Self::new();
        let mut finalized = Vec::new();
        for _ in 0..reader.u32()? {
            finalized.push(reader.placed()?);
        }
        state.set_finalized(finalized);
        for _ in 0..reader.u32()? {
            let (slot, block) = reader.placed()?;
            state.notarized.entry(slot).or_default().insert(block);
        }
        for _ in 0..reader.u32()? {
            let hash = reader.hash()?;
            let strength = match reader.take(1)?[0] {
                2 => LockStrength::Notarization,
                3 => LockStrength::Recovery,
                _ => return None,
            };
            let origin = ConsensusEpoch::new(reader.u64()?);
            state
                .locks
                .entry(hash)
                .or_default()
                .insert(LockRecord { strength, origin });
        }
        reader.0.is_empty().then_some(state)
    }

    /// A slot the checkpoint kept as a notarized fork, for tests
    #[cfg(test)]
    pub fn retain_for_test(&mut self, slot: AccountSlot, hash: BlockHash, previous: BlockHash) {
        self.keep_for_test(slot, hash, previous, RetainedKind::Notarized);
    }

    /// A slot the checkpoint kept as a recovery-only lock, for tests
    #[cfg(test)]
    pub fn retain_recovery_for_test(
        &mut self,
        slot: AccountSlot,
        hash: BlockHash,
        previous: BlockHash,
    ) {
        self.keep_for_test(slot, hash, previous, RetainedKind::Recovery);
    }

    /// A slot the checkpoint kept with a lock of the given kind, for tests
    #[cfg(test)]
    pub fn keep_for_test(
        &mut self,
        slot: AccountSlot,
        hash: BlockHash,
        previous: BlockHash,
        kind: RetainedKind,
    ) {
        self.keep(slot, PlacedBlock::new(hash, previous));
        self.set_lock_for_test(hash, kind);
    }

    /// Replaces a block's lock records with one of the given kind, of origin
    /// epoch zero, for tests
    #[cfg(test)]
    pub fn set_lock_for_test(&mut self, hash: BlockHash, kind: RetainedKind) {
        let record = match kind {
            RetainedKind::Ancestor => {
                self.locks.remove(&hash);
                return;
            }
            RetainedKind::Notarized => LockRecord::notarization(ConsensusEpoch::ZERO),
            RetainedKind::Recovery => LockRecord::recovery(ConsensusEpoch::ZERO),
        };
        self.locks.insert(hash, BTreeSet::from([record]));
    }

    /// RAI: seeds the closed genesis state `S_G`: every account at the
    /// block it stood at when the epochs started. Those positions are
    /// finalized, and rule 1 never rolls them back.
    pub fn finalize_genesis(&mut self, slot: AccountSlot, hash: BlockHash) {
        self.finalize(slot, PlacedBlock::new(hash, BlockHash::ZERO));
    }

    /// Trusted genesis contains the complete finalized prefix, not synthetic
    /// frontier records with missing parents. Closure may encounter its blocks
    /// again in reports collected during benchmark setup.
    pub fn finalize_genesis_block(&mut self, slot: AccountSlot, block: PlacedBlock) {
        self.finalize(slot, block);
    }

    fn finalize(&mut self, slot: AccountSlot, block: PlacedBlock) {
        let held = self.insert_finalized(slot, block);
        if self.fresh.0.is_some() {
            match held {
                None => self.fresh.0.as_mut().unwrap().push(slot),
                Some(held) if held != block => self.fresh.0 = None,
                Some(_) => {}
            }
        }
        // A finalized position keeps no conflicting survivor
        if let Some(blocks) = self.notarized.remove(&slot) {
            for block in blocks {
                self.locks.remove(&block.hash);
            }
        }
    }

    fn keep(&mut self, slot: AccountSlot, block: PlacedBlock) {
        self.notarized.entry(slot).or_default().insert(block);
    }

    /// The accounts this state retains a position of
    pub fn retained_accounts(&self) -> BTreeSet<Account> {
        self.notarized.keys().map(|slot| slot.account).collect()
    }

    /// The part of this state naming one account: its finalized and retained
    /// positions and the lock records of its retained blocks. A derivation of
    /// the account reads and writes nothing else (see `build_state_of`).
    pub fn account_part(&self, account: Account) -> EpochLedger {
        let range = AccountSlot::new(account, 0)..=AccountSlot::new(account, u64::MAX);
        let mut part = EpochLedger {
            part: true,
            ..EpochLedger::new()
        };
        for (slot, block) in self.finalized.range(range.clone()) {
            part.insert_finalized(*slot, *block);
        }
        let notarized: BTreeMap<AccountSlot, BTreeSet<PlacedBlock>> = self
            .notarized
            .range(range)
            .map(|(slot, blocks)| (*slot, blocks.clone()))
            .collect();
        let locks = notarized
            .values()
            .flatten()
            .filter_map(|block| Some((block.hash, self.locks.get(&block.hash)?.clone())))
            .collect();
        part.notarized = notarized;
        part.locks = locks;
        part
    }

    /// A digest of `account_part(account)`: two states whose parts for the
    /// account are equal derive the account alike
    pub fn account_digest(&self, account: Account) -> BlockHash {
        let range = AccountSlot::new(account, 0)..=AccountSlot::new(account, u64::MAX);
        let mut builder = Blake2HashBuilder::new().update(b"RAI account part");
        for (slot, block) in self.finalized.range(range.clone()) {
            builder = builder
                .update(b"f")
                .update(slot.height.to_le_bytes())
                .update(block.hash.as_bytes())
                .update(block.previous.as_bytes());
        }
        for (slot, blocks) in self.notarized.range(range) {
            for block in blocks {
                builder = builder
                    .update(b"n")
                    .update(slot.height.to_le_bytes())
                    .update(block.hash.as_bytes())
                    .update(block.previous.as_bytes());
                for record in self.lock_records(&block.hash) {
                    builder = builder
                        .update([record.strength as u8])
                        .update(record.origin.as_u64().to_le_bytes());
                }
            }
        }
        builder.build()
    }

    /// What a derivation over an `account_part` left of the account: the
    /// positions it finalized beyond the part, in the order it finalized
    /// them, and the retained blocks and lock records it holds. None if the
    /// derivation did not record what it finalized.
    pub fn account_outcome(&self) -> Option<AccountOutcome> {
        let fresh = self
            .fresh
            .0
            .as_ref()?
            .iter()
            .map(|slot| (*slot, self.finalized[slot]))
            .collect();
        Some(AccountOutcome {
            fresh,
            notarized: self
                .notarized
                .iter()
                .map(|(slot, blocks)| (*slot, blocks.clone()))
                .collect(),
            locks: self
                .locks
                .iter()
                .map(|(hash, records)| (*hash, records.clone()))
                .collect(),
        })
    }

    /// Lays an account's derivation outcome over this state, which holds
    /// the predecessor's part of the account (`part`): the fresh finalized
    /// positions are added and the retained blocks and their records
    /// replaced. Finality only grows, so the predecessor's finalized
    /// positions stay as they are.
    pub fn apply_account_outcome(&mut self, part: &EpochLedger, outcome: &AccountOutcome) {
        for (slot, blocks) in &part.notarized {
            self.notarized.remove(slot);
            for block in blocks {
                self.locks.remove(&block.hash);
            }
        }
        for (slot, blocks) in &outcome.notarized {
            self.notarized.insert(*slot, blocks.clone());
        }
        for (hash, records) in &outcome.locks {
            self.locks.insert(*hash, records.clone());
        }
        for (slot, block) in &outcome.fresh {
            self.insert_finalized(*slot, *block);
            if let Some(fresh) = self.fresh.0.as_mut() {
                fresh.push(*slot);
            }
        }
    }

    /// The predecessor a derivation starts from: this state, recording what
    /// is finalized beyond it
    pub fn derivation_start(&self) -> EpochLedger {
        let mut ledger = self.clone();
        ledger.fresh = FreshFinals(Some(Vec::new()));
        ledger
    }
}

/// RAI: what deriving one account's part of a checkpoint produced (see
/// `EpochLedger::account_outcome`)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountOutcome {
    fresh: Vec<(AccountSlot, PlacedBlock)>,
    notarized: Vec<(AccountSlot, BTreeSet<PlacedBlock>)>,
    locks: Vec<(BlockHash, BTreeSet<LockRecord>)>,
}

impl AccountOutcome {
    /// The positions finalized beyond the predecessor
    pub fn fresh(&self) -> &[(AccountSlot, PlacedBlock)] {
        &self.fresh
    }
}

/// RAI: where every candidate of an epoch derivation sits. A report's
/// certified inventory and its residual object carry the account, the height
/// and the parent of every block they name - "The inventory includes the
/// required account ancestry" - so two validators that reconstructed the
/// same reports place the same blocks whether or not each holds every body.
/// That is what makes `BuildState` a function of `(S_{e-1}, Q_e)` alone, as
/// the derivation requires: a validator that happened to be missing a body
/// would otherwise derive a different state and be unable to vote.
///
/// The predecessor's own blocks are placed too: an inherited provisional
/// fork is a candidate whether or not the current reports mention it.
pub struct ReportIndex {
    /// The report base of the epoch, which holds every block of the
    /// predecessor at its position: what places them without a copy
    inherited: Option<Arc<CertifiedState>>,
    placements: BTreeMap<BlockHash, BlockPlacement>,
}

impl ReportIndex {
    pub fn new(previous: &EpochLedger, selection: &[SelectedReport]) -> Self {
        let mut placements: BTreeMap<BlockHash, BlockPlacement> = BTreeMap::new();
        for (hash, placement) in previous.placements() {
            placements.insert(hash, placement);
        }
        Self::with_reports(None, placements, selection)
    }

    /// The same index, the predecessor's blocks placed by the epoch's report
    /// base: its report ledger, which names exactly the predecessor's
    /// finalized and retained blocks with their parents
    pub fn over_base(base: &Arc<CertifiedState>, selection: &[SelectedReport]) -> Self {
        Self::with_reports(Some(Arc::clone(base)), BTreeMap::new(), selection)
    }

    fn with_reports(
        inherited: Option<Arc<CertifiedState>>,
        mut placements: BTreeMap<BlockHash, BlockPlacement>,
        selection: &[SelectedReport],
    ) -> Self {
        let inherited_placement = |hash: &BlockHash| {
            inherited
                .as_ref()
                .is_some_and(|base| base.entry_of_hash(hash).is_some())
        };
        for report in selection {
            // The inherited base's entries are placed as the predecessor's
            for (block, entry) in report.certified.changed_entries() {
                if inherited_placement(&block.hash) {
                    continue;
                }
                placements.entry(block.hash).or_insert(BlockPlacement {
                    slot: AccountSlot::new(block.account, block.height),
                    previous: entry.previous,
                });
            }
            for (block, _, previous) in report.residual.entries() {
                if inherited_placement(&block.hash) {
                    continue;
                }
                placements.entry(block.hash).or_insert(BlockPlacement {
                    slot: AccountSlot::new(block.account, block.height),
                    previous,
                });
            }
        }
        Self {
            inherited,
            placements,
        }
    }
}

impl BlockIndex for ReportIndex {
    fn placement(&self, hash: &BlockHash) -> Option<BlockPlacement> {
        // The predecessor's placement comes first, as it was inserted first
        if let Some(base) = &self.inherited
            && let Some((block, entry)) = base.entry_of_hash(hash)
        {
            return Some(BlockPlacement {
                slot: AccountSlot::new(block.account, block.height),
                previous: entry.previous,
            });
        }
        self.placements.get(hash).copied()
    }
}

/// Structural errors in closure inputs. Cryptographic evidence and application
/// validity must be checked by the caller before a selected report is usable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildStateError {
    /// No placement for the block a selected path needs at this position
    MissingAncestry(AccountSlot, BlockHash),
    InvalidAncestry,
    ConflictingFinality,
    ConflictingNotarizations,
    RepeatedReporter,
    InvalidRecoveryEntry,
}

/// What BuildState needs besides the predecessor and the selected reports
#[derive(Clone, Copy)]
pub struct BuildRules {
    /// The closing epoch: the origin of every lock record Rules 1 and 2 add
    pub epoch: ConsensusEpoch,
    /// r = f + p + 1 as weight: the settled reporter first votes with which
    /// Rule 2's threshold pass keeps a block
    pub many: Amount,
}

/// Revised BuildState: explicit F entries extend finality, and so does Rule 3
/// promotion of a unique retained child with a closing-epoch NC at the
/// finalized tip. A represented NC or enough reporter first votes otherwise
/// retain a parent-closed lock, without any application effect. Inherited
/// unresolved branches survive report omission. No sole-survivor
/// finalization without an NC is performed: the unique-branch variant of
/// rai-cross-epoch-minimal is not ported, it is unsafe with the overlap
/// exceptions.
///
/// Algorithm 1 line 6, matching-origin discharge: every inherited recovery
/// record that a selected claim bypasses is discharged if `witness` (the
/// candidate's manifest) holds an exclusion witness of the record's origin
/// for the claim's block at the divergent position; that record only. A
/// selected claim - an F or N entry, or a first vote in G - that still
/// bypasses a surviving record is not eligible. A block whose records are all
/// discharged leaves R_Q unless it is an ancestor of a record holder.
pub fn build_state(
    previous: &EpochLedger,
    selection: &[SelectedReport],
    index: &dyn BlockIndex,
    rules: BuildRules,
    witness: &dyn Fn(ConsensusEpoch, &BlockHash) -> bool,
) -> Result<EpochLedger, BuildStateError> {
    build_state_of(previous, selection, index, rules, witness)
}

/// `build_state` over any view of the selected reports. Every rule of it
/// reads and writes the positions of one account at a time, so the state of
/// an account derives from the predecessor's part for that account and the
/// reports' entries naming it, whatever the other accounts hold.
pub fn build_state_of<R: ReportView>(
    previous: &EpochLedger,
    selection: &[R],
    index: &dyn BlockIndex,
    rules: BuildRules,
    witness: &dyn Fn(ConsensusEpoch, &BlockHash) -> bool,
) -> Result<EpochLedger, BuildStateError> {
    #[derive(Default)]
    struct Evidence {
        notarized: BTreeSet<BlockHash>,
        finalized: BTreeSet<BlockHash>,
        /// settled reporter first-vote weight per block
        first: BTreeMap<BlockHash, Amount>,
        /// early reporter first-vote weight per block, for the keep pass's
        /// fallback only
        early: BTreeMap<BlockHash, Amount>,
    }
    let mut reporters = BTreeSet::new();
    for report in selection {
        if !reporters.insert(report.reporter()) {
            return Err(BuildStateError::RepeatedReporter);
        }
    }
    let mut ledger = previous.derivation_start();
    let mut released = BTreeSet::new();
    let named = named_blocks(selection);
    let mut inherited = BypassCache::new(previous, index);
    for (slot, hash) in &named {
        for bypassed in inherited.bypassed(*slot, *hash) {
            if discharged(&bypassed, witness) {
                ledger.discharge(&bypassed.holder, &bypassed.record);
                released.insert(slot.account);
            }
        }
    }
    for account in released {
        ledger.release_unlocked(account);
    }
    // A claim is eligible unless it still bypasses a surviving record
    let mut surviving = BypassCache::new(&ledger, index);
    let ineligible: BTreeSet<BlockHash> = named
        .iter()
        .filter(|(slot, hash)| !surviving.bypassed(*slot, *hash).is_empty())
        .map(|(_, hash)| *hash)
        .collect();
    let eligible = |_: AccountSlot, hash: BlockHash| !ineligible.contains(&hash);
    let mut evidence: BTreeMap<AccountSlot, Evidence> = BTreeMap::new();
    for report in selection {
        // Of the inherited base only the locks take part: its finalized
        // entries restate finality `ledger` starts from
        for (block, entry) in report.derivation_entries() {
            let slot = AccountSlot::new(block.account, block.height);
            if index.placement(&block.hash)
                != Some(BlockPlacement {
                    slot,
                    previous: entry.previous,
                })
            {
                return Err(BuildStateError::InvalidAncestry);
            }
            let at = evidence.entry(slot).or_default();
            match entry.status {
                super::CertifiedStatus::Finalized => {
                    if eligible(slot, block.hash) {
                        at.finalized.insert(block.hash);
                    }
                }
                super::CertifiedStatus::Notarized => {
                    if eligible(slot, block.hash) {
                        at.notarized.insert(block.hash);
                    }
                }
                super::CertifiedStatus::Recovery => {
                    if !previous.valid_recovery_entry(&slot, block.hash, entry.previous) {
                        return Err(BuildStateError::InvalidRecoveryEntry);
                    }
                    // Already carried by `previous`: an inherited R entry is
                    // not itself support. An epoch-e first vote for the block
                    // is, and reaches U_Q through G_i below.
                }
            }
        }
        // A reporter is counted only for its own settled first vote that
        // T_i does not tag N or F (Fix B): an R tag exposes no vote, so a
        // first vote for an R-tagged block counts. An early first vote is
        // counted apart: only the keep pass's fallback reads it. The
        // residual set is canonical, and the identity is counted once.
        for (block, kind, _) in report.residual_entries() {
            let slot = AccountSlot::new(block.account, block.height);
            if report.summarizes(&block.hash) || !eligible(slot, block.hash) {
                continue;
            }
            let at = evidence.entry(slot).or_default();
            let weights = match kind {
                ResidualKind::First => &mut at.first,
                ResidualKind::EarlyFirst => &mut at.early,
                ResidualKind::Final => continue,
            };
            let weight = weights.entry(block.hash).or_insert(Amount::ZERO);
            *weight = weight.checked_add(report.weight()).unwrap_or(Amount::MAX);
        }
    }
    for (slot, at) in &evidence {
        for hash in &at.finalized {
            let path = selected_path(&ledger, index, *slot, *hash)?;
            for (slot, block) in path.into_iter().rev() {
                ledger.finalize(slot, block);
            }
        }
    }
    // Rule 1 at every position before Rule 2: the unique represented NC.
    // "Inherited state and discharge": a represented NC for a block that
    // bypasses a surviving record is ineligible early work and was left out
    // above; the inherited lock is retained
    let origin = rules.epoch;
    let mut placed: BTreeSet<(AccountSlot, BlockHash)> = BTreeSet::new();
    for (slot, at) in &evidence {
        if ledger.finalized(slot).is_some() {
            continue;
        }
        let hash = match at.notarized.iter().copied().collect::<Vec<_>>()[..] {
            [] => continue,
            [hash] => hash,
            _ => return Err(BuildStateError::ConflictingNotarizations),
        };
        let Some(path) = finality_compatible(selected_path(&ledger, index, *slot, hash))? else {
            continue;
        };
        // Rule 1 stamps the closing epoch. An inherited notarization lock is
        // re-tagged N by every report and keeps its own record
        let record = (previous.retained_kind(&hash) != RetainedKind::Notarized)
            .then(|| LockRecord::notarization(origin));
        placed.extend(keep_path(&mut ledger, &path, hash, record));
    }
    // Rule 2, threshold pass, from each account's highest position down:
    // the one eligible block with r of settled reporter first-vote weight,
    // where no NC is represented and no record placed by Rule 1 or by this
    // pass holds a block. A block that may be fast-final, or a descendant
    // of it, is kept here; going up instead lets a rival of its parent with
    // r votes take the position first (Theorem 1, supplement Appendix
    // "Rule 2 from the lowest position"). A record of an earlier origin
    // does not stop the pass: the block gets one of origin e as well.
    for (slot, at) in evidence.iter().rev() {
        let held = |slot: &AccountSlot| {
            placed
                .range((*slot, BlockHash::ZERO)..)
                .next()
                .is_some_and(|(at, _)| at == slot)
        };
        if ledger.finalized(slot).is_some() || !at.notarized.is_empty() || held(slot) {
            continue;
        }
        let mut reached = Vec::new();
        for (hash, weight) in &at.first {
            if *weight < rules.many {
                continue;
            }
            if let Some(path) = keepable(&ledger, selected_path(&ledger, index, *slot, *hash))? {
                reached.push((*hash, path));
            }
        }
        if let [(hash, path)] = &reached[..] {
            let record = LockRecord::recovery(origin);
            placed.extend(keep_path(&mut ledger, path, *hash, Some(record)));
        }
    }
    // Rule 2, keep pass, from each account's lowest position up: where
    // nothing is final or retained, the block the predecessor retained there
    // if it is still eligible, otherwise the eligible block with the most
    // settled reporter first-vote weight, ties broken by the smallest hash.
    // Where no eligible block has a settled vote and the predecessor holds
    // nothing at the position, the same choice by early first-vote weight:
    // a fork first-voted only before the predecessor was installed is then
    // kept at once instead of being voted afresh. Keeping a side even below
    // r lets the next epoch converge, and keeping the predecessor's side
    // keeps it from changing more than once.
    let positions: BTreeSet<AccountSlot> = evidence
        .keys()
        .chain(previous.notarized.keys())
        .copied()
        .collect();
    for slot in positions {
        if ledger.finalized(&slot).is_some() || ledger.retains(&slot) {
            continue;
        }
        let mut kept = None;
        for block in previous.notarized.get(&slot).into_iter().flatten() {
            let path = retained_path(&ledger, previous, slot, *block);
            if let Some(path) = keepable(&ledger, path)? {
                kept = Some((block.hash, path));
                break;
            }
        }
        let predecessor_empty = previous
            .notarized
            .get(&slot)
            .is_none_or(|blocks| blocks.is_empty());
        if let Some(at) = evidence.get(&slot) {
            if kept.is_none() {
                kept = most_supported(&ledger, index, slot, &at.first)?;
            }
            if kept.is_none() && predecessor_empty {
                kept = most_supported(&ledger, index, slot, &at.early)?;
            }
        }
        if let Some((hash, path)) = kept {
            keep_path(&mut ledger, &path, hash, Some(LockRecord::recovery(origin)));
        }
    }
    // Prune the full incompatible branch, including descendants several
    // positions beyond the finalized fork; checking only its parent is unsafe.
    let retained: Vec<_> = ledger
        .notarized
        .iter()
        .flat_map(|(slot, blocks)| blocks.iter().map(move |b| (*slot, *b)))
        .collect();
    for (slot, block) in retained {
        if let Err(error) = selected_path(&ledger, index, slot, block.hash) {
            if error != BuildStateError::ConflictingFinality {
                return Err(error);
            }
            ledger.notarized.get_mut(&slot).unwrap().remove(&block);
            ledger.locks.remove(&block.hash);
        }
    }
    ledger.drop_empty_retained();
    // Rule 3, checkpoint promotion: the notarized blocks a selected report
    // represents in this epoch
    let represented: BTreeSet<BlockHash> = evidence
        .values()
        .flat_map(|at| at.notarized.iter().copied())
        .collect();
    promote_unique_notarized_prefixes(&mut ledger, previous, &represented);
    Ok(ledger)
}

/// Every block a selected report names, certified or in G, at its position
fn named_blocks<R: ReportView>(selection: &[R]) -> BTreeSet<(AccountSlot, BlockHash)> {
    let mut named = BTreeSet::new();
    for report in selection {
        // An inherited finalized block bypasses no record: the predecessor
        // keeps no branch incompatible with its finality
        for (block, _) in report.derivation_entries() {
            named.insert((AccountSlot::new(block.account, block.height), block.hash));
        }
        for (block, _, _) in report.residual_entries() {
            named.insert((AccountSlot::new(block.account, block.height), block.hash));
        }
    }
    named
}

/// RAI: the lock records the named blocks of a derivation bypass, each block
/// computed once. A record holder's branch spans the retained positions of
/// its account only, so a block above every one of them bypasses exactly
/// what its parent does, and a branch is never walked below the lowest. A
/// long unfinalized chain would otherwise be walked once per block in it.
struct BypassCache<'a> {
    state: &'a EpochLedger,
    index: &'a dyn BlockIndex,
    /// Per account: the lowest and highest retained heights, and every
    /// record holder with its records and its branch
    holders: HashMap<Account, Option<Holders>>,
    memo: HashMap<BlockHash, Vec<BypassedRecord>>,
}

struct Holders {
    lowest: u64,
    highest: u64,
    held: Vec<(BlockHash, Vec<LockRecord>, Branch)>,
}

impl<'a> BypassCache<'a> {
    fn new(state: &'a EpochLedger, index: &'a dyn BlockIndex) -> Self {
        Self {
            state,
            index,
            holders: HashMap::new(),
            memo: HashMap::new(),
        }
    }

    fn holders(&mut self, account: Account) -> Option<&Holders> {
        let state = self.state;
        self.holders
            .entry(account)
            .or_insert_with(|| {
                let range = AccountSlot::new(account, 0)..=AccountSlot::new(account, u64::MAX);
                let mut retained = state.notarized.range(range).peekable();
                let lowest = retained.peek()?.0.height;
                let mut highest = lowest;
                let mut held = Vec::new();
                for (slot, blocks) in retained {
                    highest = slot.height;
                    for block in blocks {
                        let records: Vec<LockRecord> = state.lock_records(&block.hash).collect();
                        if !records.is_empty() {
                            held.push((
                                block.hash,
                                records,
                                state.retained_branch(*slot, block.hash),
                            ));
                        }
                    }
                }
                Some(Holders {
                    lowest,
                    highest,
                    held,
                })
            })
            .as_ref()
    }

    /// The records a named block bypasses (see `EpochLedger::bypassed_records`)
    fn bypassed(&mut self, slot: AccountSlot, hash: BlockHash) -> Vec<BypassedRecord> {
        let Some(holders) = self.holders(slot.account) else {
            return Vec::new();
        };
        let (lowest, highest) = (holders.lowest, holders.highest);
        // Up the chain: the blocks above the retained positions share the
        // verdict of the first ancestor at or below them
        let mut above = Vec::new();
        let (mut at, mut current) = (slot, hash);
        let verdict = loop {
            if let Some(held) = self.memo.get(&current) {
                break held.clone();
            }
            if at.height <= highest {
                break self.compute(at, current, lowest);
            }
            above.push(current);
            let Some(placement) = self.index.placement(&current) else {
                break Vec::new();
            };
            if at.height <= 1 || placement.previous.is_zero() {
                break Vec::new();
            }
            at = AccountSlot::new(at.account, at.height - 1);
            if self.state.finalized(&at).is_some() {
                break Vec::new();
            }
            current = placement.previous;
        };
        self.memo.insert(current, verdict.clone());
        for block in above {
            self.memo.insert(block, verdict.clone());
        }
        verdict
    }

    /// The branch from a block down to the lowest retained position,
    /// compared with every record holder's
    fn compute(&mut self, slot: AccountSlot, hash: BlockHash, lowest: u64) -> Vec<BypassedRecord> {
        let mut branch = Branch::new();
        let (mut at, mut current) = (slot, hash);
        loop {
            branch.insert(at.height, current);
            let Some(placement) = self.index.placement(&current) else {
                break;
            };
            if at.height <= lowest.max(1) || placement.previous.is_zero() {
                break;
            }
            at = AccountSlot::new(at.account, at.height - 1);
            if self.state.finalized(&at).is_some() {
                break;
            }
            current = placement.previous;
        }
        let holders = self
            .holders
            .get(&slot.account)
            .and_then(Option::as_ref)
            .expect("holders computed");
        let mut bypassed = Vec::new();
        for (holder, records, held) in &holders.held {
            let divergent = held
                .iter()
                .find_map(|(height, hash)| branch.get(height).filter(|mine| *mine != hash));
            if let Some(target) = divergent {
                bypassed.extend(records.iter().map(|record| BypassedRecord {
                    holder: *holder,
                    record: *record,
                    target: *target,
                }));
            }
        }
        bypassed
    }
}

/// RAI: the exclusion witnesses a candidate's manifest must carry for the
/// selected reports: for every inherited recovery record a named block
/// bypasses, the record's origin and the named branch's block at the
/// divergent position. They are what BuildState discharges records by.
pub fn witness_claims(
    previous: &EpochLedger,
    selection: &[SelectedReport],
    index: &dyn BlockIndex,
) -> Vec<(ConsensusEpoch, BlockHash)> {
    witness_claims_of(previous, selection, index)
}

/// `witness_claims` over any view of the selected reports
pub fn witness_claims_of<R: ReportView>(
    previous: &EpochLedger,
    selection: &[R],
    index: &dyn BlockIndex,
) -> Vec<(ConsensusEpoch, BlockHash)> {
    let mut claims = BTreeSet::new();
    let mut cache = BypassCache::new(previous, index);
    for (slot, hash) in named_blocks(selection) {
        for bypassed in cache.bypassed(slot, hash) {
            if bypassed.record.strength == LockStrength::Recovery {
                claims.insert((bypassed.record.origin, bypassed.target));
            }
        }
    }
    claims.into_iter().collect()
}

/// RAI, Rule 3 (checkpoint promotion): "For each account, starting at the tip
/// of F*, repeatedly promote the next block only while (i) it is the unique
/// child retained in R_Q and (ii) the manifest verifies a closing-epoch NC
/// for that block. Stop at the first fork or block without such an NC."
/// A recovery-only block is never promoted, nor is a notarization lock the
/// predecessor carried: its NC is of an earlier epoch. The promotion takes
/// effect only if the candidate is decided, which is when a derived state
/// is installed.
fn promote_unique_notarized_prefixes(
    ledger: &mut EpochLedger,
    previous: &EpochLedger,
    represented: &BTreeSet<BlockHash>,
) {
    let accounts: BTreeSet<Account> = ledger.notarized.keys().map(|slot| slot.account).collect();
    for account in accounts {
        loop {
            let (height, parent) = match ledger.finalized_depth(account) {
                Some(depth) => (
                    depth + 1,
                    ledger
                        .finalized(&AccountSlot::new(account, depth))
                        .expect("finalized depth names a finalized slot"),
                ),
                None => (1, BlockHash::ZERO),
            };
            let slot = AccountSlot::new(account, height);
            let Some(children) = ledger.notarized.get(&slot) else {
                break;
            };
            let [child] = children.iter().copied().collect::<Vec<_>>()[..] else {
                break;
            };
            let inherited = previous.is_locked(&slot, &child.hash)
                && previous.retained_kind(&child.hash) == RetainedKind::Notarized;
            if child.previous != parent
                || ledger.retained_kind(&child.hash) != RetainedKind::Notarized
                || !represented.contains(&child.hash)
                || inherited
            {
                break;
            }
            ledger.finalize(slot, child);
        }
    }
}

/// Return a complete selected prefix ending at already-final history or an
/// account open. Strictly decreasing heights bound traversal and reject cycles.
fn selected_path(
    ledger: &EpochLedger,
    index: &dyn BlockIndex,
    slot: AccountSlot,
    hash: BlockHash,
) -> Result<Vec<(AccountSlot, PlacedBlock)>, BuildStateError> {
    let mut path = Vec::new();
    let (mut at, mut hash) = (slot, hash);
    loop {
        if let Some(finalized) = ledger.finalized(&at) {
            return if finalized == hash {
                Ok(path)
            } else {
                Err(BuildStateError::ConflictingFinality)
            };
        }
        let placement = index
            .placement(&hash)
            .ok_or(BuildStateError::MissingAncestry(at, hash))?;
        if placement.slot != at || at.height == 0 || hash.is_zero() {
            return Err(BuildStateError::InvalidAncestry);
        }
        path.push((at, PlacedBlock::new(hash, placement.previous)));
        if at.height == 1 {
            return if placement.previous.is_zero() {
                Ok(path)
            } else {
                Err(BuildStateError::InvalidAncestry)
            };
        }
        if placement.previous.is_zero() {
            return Err(BuildStateError::MissingAncestry(at, hash));
        }
        at = AccountSlot::new(at.account, at.height - 1);
        hash = placement.previous;
    }
}

/// A selected path, or None where explicit finality excludes the block's
/// branch: an incompatible nonfinal branch is not kept
fn finality_compatible(
    path: Result<Vec<(AccountSlot, PlacedBlock)>, BuildStateError>,
) -> Result<Option<Vec<(AccountSlot, PlacedBlock)>>, BuildStateError> {
    match path {
        Ok(path) => Ok(Some(path)),
        Err(BuildStateError::ConflictingFinality) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Rule 2 eligibility: a path compatible with explicit finality whose
/// branch bypasses no record the state holds, inherited or placed by this
/// derivation
/// Rule 2's keep pass: the keepable block with the most reporter
/// first-vote weight among `weights`, ties broken by the smallest hash
fn most_supported(
    ledger: &EpochLedger,
    index: &dyn BlockIndex,
    slot: AccountSlot,
    weights: &BTreeMap<BlockHash, Amount>,
) -> Result<Option<(BlockHash, Vec<(AccountSlot, PlacedBlock)>)>, BuildStateError> {
    let mut voted: Vec<_> = weights
        .iter()
        .filter(|(_, weight)| !weight.is_zero())
        .collect();
    voted.sort_by(|(a, weight_a), (b, weight_b)| weight_b.cmp(weight_a).then(a.cmp(b)));
    for (hash, _) in voted {
        if let Some(path) = keepable(ledger, selected_path(ledger, index, slot, *hash))? {
            return Ok(Some((*hash, path)));
        }
    }
    Ok(None)
}

fn keepable(
    ledger: &EpochLedger,
    path: Result<Vec<(AccountSlot, PlacedBlock)>, BuildStateError>,
) -> Result<Option<Vec<(AccountSlot, PlacedBlock)>>, BuildStateError> {
    let Some(path) = finality_compatible(path)? else {
        return Ok(None);
    };
    let Some((slot, _)) = path.first() else {
        return Ok(Some(path));
    };
    let branch: Branch = path
        .iter()
        .map(|(slot, block)| (slot.height, block.hash))
        .collect();
    if ledger.bypassed_records(slot.account, &branch).is_empty() {
        Ok(Some(path))
    } else {
        Ok(None)
    }
}

/// Keeps a path, adding `record` to the block at its top; returns the
/// positions and blocks it holds
fn keep_path(
    ledger: &mut EpochLedger,
    path: &[(AccountSlot, PlacedBlock)],
    hash: BlockHash,
    record: Option<LockRecord>,
) -> Vec<(AccountSlot, BlockHash)> {
    for (slot, block) in path.iter().rev() {
        ledger.keep(*slot, *block);
    }
    if let Some(record) = record {
        ledger.add_lock(hash, record);
    }
    path.iter()
        .map(|(slot, block)| (*slot, block.hash))
        .collect()
}

/// The path of a block the predecessor retained, read from its retained
/// ancestry down to the state's finalized history
fn retained_path(
    ledger: &EpochLedger,
    previous: &EpochLedger,
    slot: AccountSlot,
    block: PlacedBlock,
) -> Result<Vec<(AccountSlot, PlacedBlock)>, BuildStateError> {
    let mut path = Vec::new();
    let (mut at, mut hash, mut placed) = (slot, block.hash, Some(block));
    loop {
        if let Some(finalized) = ledger.finalized(&at) {
            return if finalized == hash {
                Ok(path)
            } else {
                Err(BuildStateError::ConflictingFinality)
            };
        }
        let block = match placed.take() {
            Some(block) => block,
            None => previous
                .notarized
                .get(&at)
                .and_then(|blocks| blocks.iter().find(|held| held.hash == hash))
                .copied()
                .ok_or(BuildStateError::MissingAncestry(at, hash))?,
        };
        path.push((at, block));
        if at.height <= 1 || block.previous.is_zero() {
            return Ok(path);
        }
        at = AccountSlot::new(at.account, at.height - 1);
        hash = block.previous;
    }
}

/// Reads the fixed-size fields of `EpochLedger::to_bytes`
struct ByteReader<'a>(&'a [u8]);

impl<'a> ByteReader<'a> {
    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        if self.0.len() < len {
            return None;
        }
        let (head, tail) = self.0.split_at(len);
        self.0 = tail;
        Some(head)
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_be_bytes(self.take(4)?.try_into().ok()?))
    }

    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_be_bytes(self.take(8)?.try_into().ok()?))
    }

    fn hash(&mut self) -> Option<BlockHash> {
        BlockHash::from_slice(self.take(32)?)
    }

    fn placed(&mut self) -> Option<(AccountSlot, PlacedBlock)> {
        let account = Account::from_slice(self.take(32)?)?;
        let height = self.u64()?;
        let hash = self.hash()?;
        let previous = self.hash()?;
        Some((
            AccountSlot::new(account, height),
            PlacedBlock::new(hash, previous),
        ))
    }
}

/// The bytes a finalized block enters the set hash with
fn finalized_item(slot: &AccountSlot, block: &PlacedBlock) -> [u8; 104] {
    let mut item = [0u8; 104];
    item[..32].copy_from_slice(slot.account.as_bytes());
    item[32..40].copy_from_slice(&slot.height.to_le_bytes());
    item[40..72].copy_from_slice(block.hash.as_bytes());
    item[72..].copy_from_slice(block.previous.as_bytes());
    item
}

const SET_HASH_LANES: usize = 1024;

/// RAI: an incremental hash of a set, the lattice hash LtHash16 (1024
/// lanes of 16 bits, Bellare-Micciancio / Lewi et al.): each element is
/// expanded to a vector of lanes and the set hashes to their sum modulo
/// 2^16, so adding or removing an element costs one expansion whatever the
/// size of the set. A plain XOR of digests would not do: linear algebra
/// finds colliding sets for it.
#[derive(Clone, PartialEq, Eq)]
struct SetHash(Box<[u16; SET_HASH_LANES]>);

impl Default for SetHash {
    fn default() -> Self {
        Self(Box::new([0; SET_HASH_LANES]))
    }
}

impl std::fmt::Debug for SetHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let digest = Blake2HashBuilder::new().update(self.to_bytes()).build();
        write!(f, "SetHash({digest})")
    }
}

impl SetHash {
    fn add(&mut self, item: &[u8]) {
        for (lane, value) in self.0.iter_mut().zip(Self::expand(item)) {
            *lane = lane.wrapping_add(value);
        }
    }

    /// The sum of two sets' hashes: the hash of their union, for disjoint
    /// sets
    fn combine(&mut self, other: &SetHash) {
        for (lane, value) in self.0.iter_mut().zip(other.0.iter()) {
            *lane = lane.wrapping_add(*value);
        }
    }

    fn remove(&mut self, item: &[u8]) {
        for (lane, value) in self.0.iter_mut().zip(Self::expand(item)) {
            *lane = lane.wrapping_sub(value);
        }
    }

    /// An element as lanes: a ChaCha8 keystream keyed by the element's
    /// Blake2b digest
    fn expand(item: &[u8]) -> impl Iterator<Item = u16> {
        use chacha20::rand_core::{Rng, SeedableRng};
        let seed = Blake2HashBuilder::new()
            .update(b"RAI set hash element")
            .update(item)
            .build();
        let mut bytes = [0u8; 2 * SET_HASH_LANES];
        chacha20::ChaCha8Rng::from_seed(*seed.as_bytes()).fill_bytes(&mut bytes);
        (0..SET_HASH_LANES).map(move |i| u16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]]))
    }

    fn to_bytes(&self) -> Vec<u8> {
        self.0.iter().flat_map(|lane| lane.to_le_bytes()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consensus::election::{CertifiedBlock, CertifiedStatus, ResidualKind};
    use rsnano_types::PrivateKey;
    use std::collections::HashMap;

    /// RAI, Rule 3: a unique represented closing-epoch NC at the finalized
    /// tip is promoted by the checkpoint; the lock becomes finality
    #[test]
    fn a_state_survives_its_byte_encoding() {
        let mut state = EpochLedger::new();
        state.finalize_genesis(AccountSlot::new(Account::from(1), 1), BlockHash::from(10));
        state.retain_for_test(
            AccountSlot::new(Account::from(2), 3),
            BlockHash::from(20),
            BlockHash::from(19),
        );
        state.set_lock_for_test(BlockHash::from(30), RetainedKind::Recovery);

        let bytes = state.to_bytes();
        let decoded = EpochLedger::from_bytes(&bytes).unwrap();

        assert_eq!(decoded, state);
        assert_eq!(decoded.state_hash(), state.state_hash());
        assert!(EpochLedger::from_bytes(&bytes[..bytes.len() - 1]).is_none());
        assert!(EpochLedger::from_bytes(&[bytes.as_slice(), &[0]].concat()).is_none());
    }

    #[test]
    fn a_unique_notarization_at_the_finalized_tip_is_promoted() {
        let mut index = StubIndex::default();
        let block = index.add(1, 1, BlockHash::ZERO);
        let child = index.add(1, 2, block);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, block, CertifiedStatus::Notarized);
        certify(&mut certified, &index, child, CertifiedStatus::Notarized);
        let residual = ResidualVotes::new();

        let ledger = derive(
            &EpochLedger::new(),
            &[report(&certified, &residual)],
            &index,
        );

        assert_eq!(ledger.finalized(&slot(1, 1)), Some(block));
        assert_eq!(ledger.finalized(&slot(1, 2)), Some(child));
        assert_eq!(ledger.notarized_count(), 0);
        assert!(ledger.locks.is_empty());
        assert_eq!(ledger.finalized_count(), 2);
    }

    /// RAI, Rule 3: promotion stops at the first fork, at a block that is
    /// not notarization-locked, and at a block that does not continue the
    /// finalized tip. The notarized grandchild holds `recovered` from above,
    /// so Rule 2's threshold pass, working down, skips its position and
    /// `recovered` is kept as an ancestor only.
    #[test]
    fn promotion_stops_at_a_fork_a_recovery_lock_or_a_gap() {
        let mut index = StubIndex::default();
        let block = index.add(1, 1, BlockHash::ZERO);
        let recovered = index.add(1, 2, block);
        let grandchild = index.add(1, 3, recovered);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, block, CertifiedStatus::Notarized);
        certify(
            &mut certified,
            &index,
            grandchild,
            CertifiedStatus::Notarized,
        );
        let mut votes = ResidualVotes::new();
        record(&mut votes, &index, recovered, ResidualKind::First);
        let selected: Vec<_> = (1..=3)
            .map(|i| reported_by(i, &certified, &votes))
            .collect();

        let ledger = derive(&EpochLedger::new(), &selected, &index);

        assert_eq!(ledger.finalized(&slot(1, 1)), Some(block));
        assert_eq!(ledger.retained_kind(&recovered), RetainedKind::Ancestor);
        assert_eq!(ledger.notarized(&slot(1, 2)), vec![recovered]);
        // Notarized, but above an unpromoted block: not promoted
        assert_eq!(ledger.notarized(&slot(1, 3)), vec![grandchild]);
        assert_eq!(ledger.finalized_count(), 1);

        // A fork of two inherited survivors at the tip stops promotion too
        let other = index.add(2, 1, BlockHash::ZERO);
        let rival = index.add(2, 1, BlockHash::ZERO);
        let mut previous = EpochLedger::new();
        for hash in [other, rival] {
            previous.keep(slot(2, 1), placed(&index, hash));
            previous.set_lock_for_test(hash, RetainedKind::Recovery);
        }
        let forked = derive(&previous, &[], &index);
        assert_eq!(forked.finalized(&slot(2, 1)), None);
        assert_eq!(forked.notarized(&slot(2, 1)).len(), 2);
    }

    /// RAI, Rule 3: the NC must be of the closing epoch; a notarization lock
    /// the predecessor carried is re-reported under N without a new NC and is
    /// not promoted
    #[test]
    fn an_inherited_notarization_lock_is_not_promoted() {
        let mut index = StubIndex::default();
        let block = index.add(1, 1, BlockHash::ZERO);
        let mut previous = EpochLedger::new();
        previous.keep(slot(1, 1), placed(&index, block));
        previous.set_lock_for_test(block, RetainedKind::Notarized);
        let base = previous.report_ledger();
        assert_eq!(
            base.certification(&certified_at(&index, block))
                .unwrap()
                .status,
            CertifiedStatus::Notarized
        );

        let ledger = derive(&previous, &[report(&base, &ResidualVotes::new())], &index);

        assert_eq!(ledger, previous);
        assert_eq!(ledger.finalized(&slot(1, 1)), None);
    }

    #[test]
    fn conflicting_new_notarizations_are_rejected() {
        let mut index = StubIndex::default();
        let one = index.add(1, 1, BlockHash::ZERO);
        let other = index.add(1, 1, BlockHash::ZERO);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, one, CertifiedStatus::Notarized);
        certify(&mut certified, &index, other, CertifiedStatus::Notarized);
        assert_eq!(
            build(
                &EpochLedger::new(),
                &[report(&certified, &ResidualVotes::new())],
                &index,
                certificate_rules()
            ),
            Err(BuildStateError::ConflictingNotarizations)
        );
    }

    /// Represented notarization outranks weaker residual support.
    #[test]
    fn a_unique_certified_block_outranks_a_residual_conflict() {
        let mut index = StubIndex::default();
        let certified_block = index.add(1, 1, BlockHash::ZERO);
        let supported = index.add(1, 1, BlockHash::ZERO);
        let mut certified = CertifiedState::new();
        certify(
            &mut certified,
            &index,
            certified_block,
            CertifiedStatus::Notarized,
        );
        let mut residual = ResidualVotes::new();
        record(&mut residual, &index, supported, ResidualKind::First);

        let ledger = derive(
            &EpochLedger::new(),
            &[report(&certified, &residual)],
            &index,
        );

        // Unique at the tip with a closing-epoch NC: promoted (Rule 3); the
        // supported rival is not retained
        assert_eq!(ledger.finalized(&slot(1, 1)), Some(certified_block));
        assert!(ledger.notarized(&slot(1, 1)).is_empty());
        assert!(!ledger.locks.contains_key(&supported));
    }

    /// Recovery preserves the branch of a possible latent FF, not finality.
    #[test]
    fn a_hidden_fast_certificate_is_recovered_from_first_votes() {
        let mut index = StubIndex::default();
        let hidden = index.add(1, 1, BlockHash::ZERO);
        let other = index.add(1, 1, BlockHash::ZERO);
        let certified = CertifiedState::new();
        let mut for_hidden = ResidualVotes::new();
        record(&mut for_hidden, &index, hidden, ResidualKind::First);
        let mut for_other = ResidualVotes::new();
        record(&mut for_other, &index, other, ResidualKind::First);

        // Three reporters of REPORTER_WEIGHT reach MANY for `hidden`
        let ledger = derive(
            &EpochLedger::new(),
            &[
                reported_by(1, &certified, &for_hidden),
                reported_by(2, &certified, &for_hidden),
                reported_by(3, &certified, &for_hidden),
                reported_by(4, &certified, &for_other),
            ],
            &index,
        );

        assert_eq!(ledger.finalized(&slot(1, 1)), None);
        assert_eq!(ledger.notarized(&slot(1, 1)), vec![hidden]);
        assert_eq!(ledger.retained_kind(&hidden), RetainedKind::Recovery);
        assert!(ledger.frontiers().is_empty());
    }

    /// RAI, Rule 2, "always pick a side": below the old threshold r the
    /// block with the most reporter first votes is still kept, under a
    /// recovery record, so the next epoch votes it
    #[test]
    fn the_block_with_most_reporter_first_votes_is_kept_below_the_threshold() {
        let mut index = StubIndex::default();
        let one = index.add(1, 1, BlockHash::ZERO);
        let other = index.add(1, 1, BlockHash::ZERO);
        let certified = CertifiedState::new();
        let mut for_one = ResidualVotes::new();
        record(&mut for_one, &index, one, ResidualKind::First);
        let mut for_other = ResidualVotes::new();
        record(&mut for_other, &index, other, ResidualKind::First);

        let ledger = derive(
            &EpochLedger::new(),
            &[
                reported_by(1, &certified, &for_one),
                reported_by(2, &certified, &for_one),
                reported_by(3, &certified, &for_other),
            ],
            &index,
        );

        assert_eq!(ledger.finalized(&slot(1, 1)), None);
        assert_eq!(ledger.notarized(&slot(1, 1)), vec![one]);
        assert_eq!(ledger.retained_kind(&one), RetainedKind::Recovery);
    }

    /// RAI, Rule 2: equal reporter first votes are broken by the smaller
    /// hash, the same at every validator
    #[test]
    fn equal_reporter_first_votes_keep_the_smaller_hash() {
        let mut index = StubIndex::default();
        let one = index.add(1, 1, BlockHash::ZERO);
        let other = index.add(1, 1, BlockHash::ZERO);
        let certified = CertifiedState::new();
        let mut for_one = ResidualVotes::new();
        record(&mut for_one, &index, one, ResidualKind::First);
        let mut for_other = ResidualVotes::new();
        record(&mut for_other, &index, other, ResidualKind::First);

        let ledger = derive(
            &EpochLedger::new(),
            &[
                reported_by(1, &certified, &for_one),
                reported_by(2, &certified, &for_other),
            ],
            &index,
        );

        assert_eq!(ledger.notarized(&slot(1, 1)), vec![one.min(other)]);
    }

    /// RAI, Rule 2, threshold pass from the highest position down (Case 7):
    /// the child `child` of `notarized` has r settled reporter votes, and so
    /// has `rival`, a rival of its parent. Going up, Rule 2 kept `rival` and
    /// dropped the child, which may be fast-final; going down, the child is
    /// kept with its parent and Rule 2 skips the parent's position
    #[test]
    fn the_threshold_pass_keeps_a_child_before_a_rival_of_its_parent() {
        let mut index = StubIndex::default();
        let notarized = index.add(1, 1, BlockHash::ZERO);
        let rival = index.add(1, 1, BlockHash::ZERO);
        let child = index.add(1, 2, notarized);
        let certified = CertifiedState::new();
        let votes_for = |hashes: &[BlockHash]| {
            let mut votes = ResidualVotes::new();
            for hash in hashes {
                record(&mut votes, &index, *hash, ResidualKind::First);
            }
            votes
        };
        let both = votes_for(&[rival, child]);
        let parent_and_child = votes_for(&[notarized, child]);
        let parent_only = votes_for(&[notarized]);

        let ledger = derive(
            &EpochLedger::new(),
            &[
                reported_by(1, &certified, &both),
                reported_by(2, &certified, &parent_and_child),
                reported_by(3, &certified, &parent_only),
                reported_by(5, &certified, &both),
                reported_by(6, &certified, &both),
            ],
            &index,
        );

        assert_eq!(ledger.notarized(&slot(1, 2)), vec![child]);
        assert_eq!(ledger.notarized(&slot(1, 1)), vec![notarized]);
        assert_eq!(ledger.retained_kind(&child), RetainedKind::Recovery);
        assert_eq!(ledger.retained_kind(&notarized), RetainedKind::Ancestor);
    }

    /// RAI, Rule 2 counts settled first votes only: three early first votes
    /// for one block lose to one settled vote for its rival
    #[test]
    fn early_first_votes_are_listed_but_not_counted() {
        let mut index = StubIndex::default();
        let early = index.add(1, 1, BlockHash::ZERO);
        let settled = index.add(1, 1, BlockHash::ZERO);
        let certified = CertifiedState::new();
        let mut for_early = ResidualVotes::new();
        record(&mut for_early, &index, early, ResidualKind::EarlyFirst);
        let mut for_settled = ResidualVotes::new();
        record(&mut for_settled, &index, settled, ResidualKind::First);

        let ledger = derive(
            &EpochLedger::new(),
            &[
                reported_by(1, &certified, &for_early),
                reported_by(2, &certified, &for_early),
                reported_by(3, &certified, &for_early),
                reported_by(4, &certified, &for_settled),
            ],
            &index,
        );

        assert_eq!(ledger.notarized(&slot(1, 1)), vec![settled]);
        assert_eq!(ledger.retained_kind(&settled), RetainedKind::Recovery);
    }

    /// RAI, Rule 2, keep pass: where no block has a settled vote and the
    /// predecessor holds nothing, the block with the most early first votes
    /// is kept, so a fork first-voted only early is not voted afresh
    #[test]
    fn without_settled_votes_the_keep_pass_counts_early_votes() {
        let mut index = StubIndex::default();
        let more = index.add(1, 1, BlockHash::ZERO);
        let fewer = index.add(1, 1, BlockHash::ZERO);
        let certified = CertifiedState::new();
        let mut for_more = ResidualVotes::new();
        record(&mut for_more, &index, more, ResidualKind::EarlyFirst);
        let mut for_fewer = ResidualVotes::new();
        record(&mut for_fewer, &index, fewer, ResidualKind::EarlyFirst);

        let ledger = derive(
            &EpochLedger::new(),
            &[
                reported_by(1, &certified, &for_more),
                reported_by(2, &certified, &for_more),
                reported_by(3, &certified, &for_fewer),
            ],
            &index,
        );

        assert_eq!(ledger.notarized(&slot(1, 1)), vec![more]);
        assert_eq!(
            ledger.lock_records(&more).collect::<Vec<_>>(),
            vec![LockRecord::recovery(ConsensusEpoch::new(1))]
        );
    }

    /// RAI, Rule 2, keep pass: where an exclusion witness of its origin
    /// discharged the predecessor's record, the predecessor's block is kept
    /// again, under a record of the closing epoch, though its rival has
    /// more settled reporter votes
    #[test]
    fn the_keep_pass_prefers_the_predecessors_block() {
        let mut index = StubIndex::default();
        let kept = index.add(1, 1, BlockHash::ZERO);
        let rival = index.add(1, 1, BlockHash::ZERO);
        let mut previous = EpochLedger::new();
        previous.keep(slot(1, 1), placed(&index, kept));
        previous.add_lock(kept, LockRecord::recovery(ConsensusEpoch::new(1)));
        let certified = CertifiedState::new();
        let mut for_rival = ResidualVotes::new();
        record(&mut for_rival, &index, rival, ResidualKind::First);
        let reports = [
            reported_by(1, &certified, &for_rival),
            reported_by(2, &certified, &for_rival),
        ];
        let witness = |origin: ConsensusEpoch, hash: &BlockHash| {
            origin == ConsensusEpoch::new(1) && *hash == rival
        };

        let ledger = build_state(&previous, &reports, &index, rules_of(2), &witness).unwrap();

        assert_eq!(ledger.notarized(&slot(1, 1)), vec![kept]);
        assert_eq!(
            ledger.lock_records(&kept).collect::<Vec<_>>(),
            vec![LockRecord::recovery(ConsensusEpoch::new(2))]
        );
    }

    /// Rule 3: a block the reports show finalized is finalized, and the
    /// conflicting sibling is excluded rather than kept
    #[test]
    fn a_final_visible_block_excludes_its_sibling() {
        let mut index = StubIndex::default();
        let winner = index.add(1, 1, BlockHash::ZERO);
        let loser = index.add(1, 1, BlockHash::ZERO);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, winner, CertifiedStatus::Finalized);
        certify(&mut certified, &index, loser, CertifiedStatus::Notarized);
        let residual = ResidualVotes::new();

        let ledger = derive(
            &EpochLedger::new(),
            &[report(&certified, &residual)],
            &index,
        );

        assert_eq!(ledger.finalized(&slot(1, 1)), Some(winner));
        assert!(ledger.notarized(&slot(1, 1)).is_empty());
    }

    #[test]
    fn a_notarized_child_retains_ancestry_but_does_not_finalize_it() {
        let mut index = StubIndex::default();
        let parent = index.add(1, 1, BlockHash::ZERO);
        let child = index.add(1, 2, parent);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, child, CertifiedStatus::Notarized);
        let ledger = derive(
            &EpochLedger::new(),
            &[report(&certified, &ResidualVotes::new())],
            &index,
        );
        assert_eq!(ledger.notarized(&slot(1, 1)), vec![parent]);
        assert_eq!(ledger.notarized(&slot(1, 2)), vec![child]);
        assert_eq!(ledger.retained_kind(&parent), RetainedKind::Ancestor);
        assert_eq!(ledger.retained_kind(&child), RetainedKind::Notarized);
        assert!(ledger.frontiers().is_empty());
    }

    #[test]
    fn an_explicitly_final_child_finalizes_its_selected_prefix() {
        let mut index = StubIndex::default();
        let parent = index.add(1, 1, BlockHash::ZERO);
        let child = index.add(1, 2, parent);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, child, CertifiedStatus::Finalized);
        let ledger = derive(
            &EpochLedger::new(),
            &[report(&certified, &ResidualVotes::new())],
            &index,
        );
        assert_eq!(ledger.finalized(&slot(1, 1)), Some(parent));
        assert_eq!(ledger.finalized(&slot(1, 2)), Some(child));
        assert_eq!(ledger.frontiers()[&Account::from(1)], (2, child));
    }

    /// Rule 1: the predecessor's finalized state is carried forward and a
    /// block conflicting with it is excluded
    #[test]
    fn the_predecessor_finalized_state_is_never_rolled_back() {
        let mut index = StubIndex::default();
        let finalized = index.add(1, 1, BlockHash::ZERO);
        let conflicting = index.add(1, 1, BlockHash::ZERO);
        let mut previous = EpochLedger::new();
        previous.finalize(slot(1, 1), placed(&index, finalized));

        let mut certified = CertifiedState::new();
        certify(
            &mut certified,
            &index,
            conflicting,
            CertifiedStatus::Notarized,
        );
        let residual = ResidualVotes::new();

        let ledger = derive(&previous, &[report(&certified, &residual)], &index);

        assert_eq!(ledger.finalized(&slot(1, 1)), Some(finalized));
        assert!(ledger.notarized(&slot(1, 1)).is_empty());
    }

    /// Rule 5: "Remove inherited provisional blocks only when they conflict
    /// with the selected finalized branch." An inherited fork whose sibling
    /// the reports show finalized goes; one with no finalized branch against
    /// it stays, whatever the reports say about it.
    #[test]
    fn an_inherited_fork_goes_only_against_a_finalized_branch() {
        let mut index = StubIndex::default();
        let loser = index.add(1, 1, BlockHash::ZERO);
        let winner = index.add(1, 1, BlockHash::ZERO);
        let unresolved_one = index.add(2, 1, BlockHash::ZERO);
        let unresolved_other = index.add(2, 1, BlockHash::ZERO);
        let mut previous = EpochLedger::new();
        previous.keep(slot(1, 1), placed(&index, loser));
        previous.keep(slot(1, 1), placed(&index, winner));
        previous.keep(slot(2, 1), placed(&index, unresolved_one));
        previous.keep(slot(2, 1), placed(&index, unresolved_other));

        // The reports finalize one of the two at the first slot and say
        // nothing at all about the second slot
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, winner, CertifiedStatus::Finalized);
        let residual = ResidualVotes::new();

        let ledger = derive(&previous, &[report(&certified, &residual)], &index);

        assert_eq!(ledger.finalized(&slot(1, 1)), Some(winner));
        assert!(ledger.notarized(&slot(1, 1)).is_empty());
        assert_eq!(
            ledger.notarized(&slot(2, 1)),
            vec_sorted(&[unresolved_one, unresolved_other])
        );
    }

    /// The frontier stops below a slot the epoch did not decide. Counting
    /// the highest finalized slot instead would credit the account with a
    /// balance it reached through blocks the state does not hold, which is
    /// the same money counted twice once the receivers are counted too.
    #[test]
    fn a_frontier_stops_below_an_undecided_slot() {
        let mut index = StubIndex::default();
        let first = index.add(1, 1, BlockHash::ZERO);
        let second = index.add(1, 2, first);
        let conflicting = index.add(1, 3, second);
        let sibling = index.add(1, 3, second);
        let later = index.add(1, 4, conflicting);

        let mut ledger = EpochLedger::new();
        ledger.finalize(slot(1, 1), placed(&index, first));
        ledger.finalize(slot(1, 2), placed(&index, second));
        ledger.keep(slot(1, 3), placed(&index, conflicting));
        ledger.keep(slot(1, 3), placed(&index, sibling));
        ledger.finalize(slot(1, 4), placed(&index, later));

        let frontiers = ledger.frontiers();
        assert_eq!(frontiers[&Account::from(1)], (2, second));
    }

    /// Two validators deriving from the same reports obtain the same hash,
    /// and a different state gives a different one
    #[test]
    fn the_state_hash_is_the_derived_state() {
        let mut index = StubIndex::default();
        let one = index.add(1, 1, BlockHash::ZERO);
        let other = index.add(2, 1, BlockHash::ZERO);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, one, CertifiedStatus::Notarized);
        certify(&mut certified, &index, other, CertifiedStatus::Notarized);
        let residual = ResidualVotes::new();
        let selection = [report(&certified, &residual)];

        let first = derive(&EpochLedger::new(), &selection, &index);
        let second = derive(&EpochLedger::new(), &selection, &index);
        assert_eq!(first.state_hash(), second.state_hash());

        let mut fewer = CertifiedState::new();
        certify(&mut fewer, &index, one, CertifiedStatus::Notarized);
        let third = derive(&EpochLedger::new(), &[report(&fewer, &residual)], &index);
        assert_ne!(first.state_hash(), third.state_hash());
    }

    #[test]
    fn a_block_without_a_placement_is_rejected() {
        let index = StubIndex::default();
        let mut certified = CertifiedState::new();
        certified.certify(
            CertifiedBlock::new(Account::from(1), 1, BlockHash::from(999)),
            BlockHash::ZERO,
            CertifiedStatus::Notarized,
        );
        assert_eq!(
            build(
                &EpochLedger::new(),
                &[report(&certified, &ResidualVotes::new())],
                &index,
                certificate_rules()
            ),
            Err(BuildStateError::InvalidAncestry)
        );
    }

    /// RAI: the reports themselves place every block they name, so a
    /// validator derives the same state whether or not it holds the bodies.
    /// This is what `ReportIndex` is for; without it two validators holding
    /// different bodies would derive different states from one selection.
    #[test]
    fn r_reports_carry_protection_without_notarization_or_fresh_support() {
        let mut index = StubIndex::default();
        let hash = index.add(1, 1, BlockHash::ZERO);
        let mut previous = EpochLedger::new();
        previous.keep(slot(1, 1), PlacedBlock::new(hash, BlockHash::ZERO));
        previous.set_lock_for_test(hash, RetainedKind::Recovery);
        let t = previous.report_ledger();
        let g = ResidualVotes::new();
        let reports: Vec<_> = (1..=6)
            .map(|i| SelectedReport {
                reporter: PublicKey::from(i),
                weight: MANY,
                certified: &t,
                residual: &g,
            })
            .collect();
        let next = build(&previous, &reports, &index, certificate_rules()).unwrap();
        assert_eq!(next, previous);
        assert_eq!(next.retained_kind(&hash), RetainedKind::Recovery);
        assert_eq!(
            build(&EpochLedger::new(), &reports, &index, certificate_rules()),
            Err(BuildStateError::InvalidRecoveryEntry)
        );
        let t2 = next.report_ledger();
        assert_eq!(
            build(&next, &[report(&t2, &g)], &index, certificate_rules()).unwrap(),
            previous
        );
    }

    #[test]
    fn the_reports_place_the_blocks_they_name() {
        let mut index = StubIndex::default();
        let block = index.add(1, 1, BlockHash::ZERO);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, block, CertifiedStatus::Notarized);
        let residual = ResidualVotes::new();
        let selection = [report(&certified, &residual)];

        let from_reports = ReportIndex::new(&EpochLedger::new(), &selection);
        let ledger = derive(&EpochLedger::new(), &selection, &from_reports);
        assert_eq!(ledger.finalized(&slot(1, 1)), Some(block));
    }

    /// Rule 1: "Inherited provisional forks are not omitted merely because
    /// the current reports contain no new vote for them." A promised
    /// recovery tip can not disappear through report omission.
    #[test]
    fn an_inherited_fork_survives_reports_that_do_not_mention_it() {
        let mut index = StubIndex::default();
        let one = index.add(1, 1, BlockHash::ZERO);
        let other = index.add(1, 1, BlockHash::ZERO);
        let mut inherited = EpochLedger::new();
        inherited.keep(slot(1, 1), PlacedBlock::new(one, BlockHash::ZERO));
        inherited.keep(slot(1, 1), PlacedBlock::new(other, BlockHash::ZERO));

        // Reports of the next epoch that say nothing about either block
        let certified = CertifiedState::new();
        let residual = ResidualVotes::new();
        let selection = [report(&certified, &residual)];
        let ledger = derive(
            &inherited,
            &selection,
            &ReportIndex::new(&inherited, &selection),
        );

        assert_eq!(ledger.notarized(&slot(1, 1)), vec_sorted(&[one, other]));
        assert_eq!(ledger.finalized(&slot(1, 1)), None);
    }

    /// Lock records with an origin, and Fix B: a block recovery-locked by
    /// closure 1 and re-voted, but not finalized, in epoch 2 is reported R
    /// in T and first-voted in G. Closure 2 counts those first votes and
    /// adds a record of origin 2 next to the inherited one of origin 1.
    #[test]
    fn two_closures_over_a_re_voted_block_carry_two_records() {
        let mut index = StubIndex::default();
        let block = index.add(1, 1, BlockHash::ZERO);
        let empty = CertifiedState::new();
        let mut votes = ResidualVotes::new();
        record(&mut votes, &index, block, ResidualKind::First);
        let selected: Vec<_> = (1..=3).map(|i| reported_by(i, &empty, &votes)).collect();
        let first = build(&EpochLedger::new(), &selected, &index, rules_of(1)).unwrap();
        assert_eq!(
            first.lock_records(&block).collect::<Vec<_>>(),
            vec![LockRecord::recovery(ConsensusEpoch::new(1))]
        );

        // Epoch 2: the frozen reports tag the block R and hold the re-vote
        let t = first.report_ledger();
        assert_eq!(
            t.status(&certified_at(&index, block)),
            Some(CertifiedStatus::Recovery)
        );
        let g = ResidualVotes::derive(&t, votes.entries());
        assert!(g.contains(&certified_at(&index, block), ResidualKind::First));
        let selected: Vec<_> = (1..=3).map(|i| reported_by(i, &t, &g)).collect();
        let second = build(&first, &selected, &index, rules_of(2)).unwrap();
        assert_eq!(
            second.lock_records(&block).collect::<Vec<_>>(),
            vec![
                LockRecord::recovery(ConsensusEpoch::new(1)),
                LockRecord::recovery(ConsensusEpoch::new(2)),
            ]
        );
        assert_eq!(second.retained_kind(&block), RetainedKind::Recovery);
        assert_ne!(second.state_hash(), first.state_hash());

        // Without the re-vote the inherited record is carried alone
        let no_votes = ResidualVotes::new();
        let silent: Vec<_> = (1..=3).map(|i| reported_by(i, &t, &no_votes)).collect();
        let carried = build(&first, &silent, &index, rules_of(2)).unwrap();
        assert_eq!(carried, first);
    }

    /// An inherited notarization lock, re-tagged N by every report, keeps the
    /// origin of the closure that created it. The block sits above an
    /// unfinalized parent, so Rule 3 does not promote it.
    #[test]
    fn an_inherited_notarization_keeps_its_origin() {
        let mut index = StubIndex::default();
        let parent = index.add(1, 1, BlockHash::ZERO);
        let block = index.add(1, 2, parent);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, block, CertifiedStatus::Notarized);
        let no_votes = ResidualVotes::new();
        let first = build(
            &EpochLedger::new(),
            &[report(&certified, &no_votes)],
            &index,
            rules_of(1),
        )
        .unwrap();
        let t = first.report_ledger();
        let second = build(&first, &[report(&t, &no_votes)], &index, rules_of(2)).unwrap();
        assert_eq!(
            second.lock_records(&block).collect::<Vec<_>>(),
            vec![LockRecord::notarization(ConsensusEpoch::new(1))]
        );
        assert_eq!(second, first);
    }

    /// Case 1 of the repairs (`RaiClose.tla`, FIXB = FALSE), scripted. N = 6,
    /// validator 6 Byzantine, conflicting B and B'. Epoch 1: 1, 2, 3 vote
    /// B'; 4, 5 vote B; 6 reports B only; 3's report is not selected, so
    /// Rule 2 retains B with a record of origin 1. Epoch 2: 1 to 4 first-
    /// vote the retained B and nobody assembles the NC; with Fix B their
    /// re-votes reach U_Q and closure 2 adds a record of origin 2. The
    /// epoch-1 NC for B' (1, 2, 3 and 6) is released after the second
    /// close: it discharges the origin-1 record only, so a claim for B' is
    /// still not eligible, and B' never finalizes; B does.
    #[test]
    fn case_1_a_released_old_nc_cannot_finalize_the_rival_of_a_re_voted_block() {
        let mut index = StubIndex::default();
        let b = index.add(1, 1, BlockHash::ZERO);
        let b_rival = index.add(1, 1, BlockHash::ZERO);
        let empty = CertifiedState::new();
        let first_vote = |hash: BlockHash| {
            let mut votes = ResidualVotes::new();
            record(&mut votes, &index, hash, ResidualKind::First);
            votes
        };
        let (votes_rival, votes_b) = (first_vote(b_rival), first_vote(b));
        // Closure 1: reports of 1, 2 (B'), 4, 5 (B) and the Byzantine 6 (B)
        let mut epoch1: Vec<_> = (1..=2)
            .map(|i| reported_by(i, &empty, &votes_rival))
            .collect();
        epoch1.extend([4, 5, 6].map(|i| reported_by(i, &empty, &votes_b)));
        let s1 = build(&EpochLedger::new(), &epoch1, &index, rules_of(1)).unwrap();
        assert_eq!(
            s1.lock_records(&b).collect::<Vec<_>>(),
            vec![LockRecord::recovery(ConsensusEpoch::new(1))]
        );
        assert!(s1.notarized(&slot(1, 1)) == vec![b]);

        // Closure 2: 1 to 4 re-voted B, reported R in T and in G
        let t = s1.report_ledger();
        let g = ResidualVotes::derive(&t, votes_b.entries());
        let no_votes = ResidualVotes::new();
        let mut epoch2: Vec<_> = (1..=4).map(|i| reported_by(i, &t, &g)).collect();
        epoch2.push(reported_by(5, &t, &no_votes));
        let s2 = build(&s1, &epoch2, &index, rules_of(2)).unwrap();
        assert_eq!(
            s2.lock_records(&b).collect::<Vec<_>>(),
            vec![
                LockRecord::recovery(ConsensusEpoch::new(1)),
                LockRecord::recovery(ConsensusEpoch::new(2)),
            ]
        );

        // Closure 3: the released epoch-1 NC for B' is in the manifest; a
        // report claims B' final
        let mut claim = CertifiedState::new();
        certify(&mut claim, &index, b_rival, CertifiedStatus::Finalized);
        let epoch3: Vec<_> = (1..=5).map(|i| reported_by(i, &claim, &no_votes)).collect();
        let released = |origin: ConsensusEpoch, hash: &BlockHash| {
            origin == ConsensusEpoch::new(1) && *hash == b_rival
        };
        let s3 = build_state(&s2, &epoch3, &index, rules_of(3), &released).unwrap();
        assert_eq!(s3.finalized(&slot(1, 1)), None);
        assert_eq!(
            s3.lock_records(&b).collect::<Vec<_>>(),
            vec![LockRecord::recovery(ConsensusEpoch::new(2))]
        );
        // B finalizes on its own certificate
        let mut final_b = CertifiedState::new();
        certify(&mut final_b, &index, b, CertifiedStatus::Finalized);
        let s4 = build(
            &s3,
            &[reported_by(1, &final_b, &no_votes)],
            &index,
            rules_of(4),
        )
        .unwrap();
        assert_eq!(s4.finalized(&slot(1, 1)), Some(b));
    }

    #[test]
    fn recovery_lock_survives_omission_and_later_explicit_finality_promotes_it() {
        let mut index = StubIndex::default();
        let block = index.add(1, 1, BlockHash::ZERO);
        let empty = CertifiedState::new();
        let mut votes = ResidualVotes::new();
        record(&mut votes, &index, block, ResidualKind::First);
        let selected: Vec<_> = (1..=3).map(|i| reported_by(i, &empty, &votes)).collect();
        let locked = derive(&EpochLedger::new(), &selected, &index);
        let carried = derive(&locked, &[], &index);
        assert_eq!(locked, carried);
        assert_eq!(carried.retained_kind(&block), RetainedKind::Recovery);
        let mut finalized = CertifiedState::new();
        certify(&mut finalized, &index, block, CertifiedStatus::Finalized);
        let promoted = derive(
            &carried,
            &[report(&finalized, &ResidualVotes::new())],
            &index,
        );
        assert_eq!(promoted.finalized(&slot(1, 1)), Some(block));
        assert!(promoted.notarized(&slot(1, 1)).is_empty());
        assert!(promoted.locks.is_empty());
        assert_eq!(derive(&promoted, &[], &index), promoted);
    }

    /// "Inherited state and discharge": a represented NC for a different
    /// block does not supersede an inherited recovery-only lock without an
    /// exclusion witness of the lock's origin; the lock and its retained
    /// descendants stay, and the new block is ineligible early work. A
    /// notarization lock is never bypassed: a new NC at its position is
    /// ineligible as well.
    #[test]
    fn a_represented_notarization_never_supersedes_an_inherited_recovery_lock() {
        let mut index = StubIndex::default();
        let base = index.add(1, 1, BlockHash::ZERO);
        let carried = index.add(1, 2, base);
        let child = index.add(1, 3, carried);
        let fresh = index.add(1, 2, base);
        let mut previous = EpochLedger::new();
        previous.finalize_genesis_block(slot(1, 1), PlacedBlock::new(base, BlockHash::ZERO));
        previous.keep(slot(1, 2), PlacedBlock::new(carried, base));
        previous.keep(slot(1, 3), PlacedBlock::new(child, carried));
        previous.set_lock_for_test(carried, RetainedKind::Recovery);
        previous.set_lock_for_test(child, RetainedKind::Recovery);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, fresh, CertifiedStatus::Notarized);
        let no_votes = ResidualVotes::new();
        let reports = [report(&certified, &no_votes)];

        let kept = build(&previous, &reports, &index, certificate_rules()).unwrap();
        assert_eq!(kept.notarized(&slot(1, 2)), vec![carried]);
        assert_eq!(kept.notarized(&slot(1, 3)), vec![child]);
        assert_eq!(kept.retained_kind(&carried), RetainedKind::Recovery);
        assert!(kept.finalized(&slot(1, 2)).is_none());

        previous.set_lock_for_test(carried, RetainedKind::Notarized);
        let every_witness = |_: ConsensusEpoch, _: &BlockHash| true;
        let notarized = build_state(
            &previous,
            &reports,
            &index,
            certificate_rules(),
            &every_witness,
        )
        .unwrap();
        assert_eq!(notarized.notarized(&slot(1, 2)), vec![carried]);
        assert_eq!(notarized.retained_kind(&fresh), RetainedKind::Ancestor);
        assert_eq!(notarized.retained_kind(&carried), RetainedKind::Notarized);
    }

    /// Matching-origin discharge: a recovery record of origin 1 is
    /// discharged by an exclusion witness of epoch 1 for the rival at its
    /// position, and by nothing of another epoch. Every record the rival
    /// bypasses, on the retained block and on its retained child, is
    /// discharged by the witness for the rival; the discharged branch leaves
    /// the state, and the rival's closing-epoch NC is eligible: the unique
    /// notarized child of the finalized tip, Rule 3 promotes it.
    #[test]
    fn a_recovery_record_is_discharged_by_a_witness_of_its_own_origin_only() {
        let mut index = StubIndex::default();
        let base = index.add(1, 1, BlockHash::ZERO);
        let carried = index.add(1, 2, base);
        let child = index.add(1, 3, carried);
        let rival = index.add(1, 2, base);
        let mut previous = EpochLedger::new();
        previous.finalize_genesis_block(slot(1, 1), PlacedBlock::new(base, BlockHash::ZERO));
        previous.keep(slot(1, 2), PlacedBlock::new(carried, base));
        previous.keep(slot(1, 3), PlacedBlock::new(child, carried));
        previous.add_lock(carried, LockRecord::recovery(ConsensusEpoch::new(1)));
        previous.add_lock(child, LockRecord::recovery(ConsensusEpoch::new(1)));
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, rival, CertifiedStatus::Notarized);
        let no_votes = ResidualVotes::new();
        let reports = [report(&certified, &no_votes)];
        let witness_in = |epoch: u64| {
            move |origin: ConsensusEpoch, hash: &BlockHash| {
                origin == ConsensusEpoch::new(epoch) && *hash == rival
            }
        };

        assert_eq!(
            witness_claims(&previous, &reports, &index),
            vec![(ConsensusEpoch::new(1), rival)]
        );
        let other_epoch =
            build_state(&previous, &reports, &index, rules_of(2), &witness_in(2)).unwrap();
        assert_eq!(other_epoch.notarized(&slot(1, 2)), vec![carried]);
        assert_eq!(other_epoch.retained_kind(&child), RetainedKind::Recovery);

        let discharged =
            build_state(&previous, &reports, &index, rules_of(2), &witness_in(1)).unwrap();
        assert_eq!(discharged.finalized(&slot(1, 2)), Some(rival));
        assert_eq!(discharged.notarized_count(), 0);
        assert!(discharged.locks.is_empty());
    }

    /// A block with records of two origins is released only when each is
    /// discharged by a witness of its own origin
    #[test]
    fn a_block_with_two_records_needs_a_witness_for_each() {
        let mut index = StubIndex::default();
        let carried = index.add(1, 1, BlockHash::ZERO);
        let rival = index.add(1, 1, BlockHash::ZERO);
        let mut previous = EpochLedger::new();
        previous.keep(slot(1, 1), placed(&index, carried));
        previous.add_lock(carried, LockRecord::recovery(ConsensusEpoch::new(1)));
        previous.add_lock(carried, LockRecord::recovery(ConsensusEpoch::new(2)));
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, rival, CertifiedStatus::Finalized);
        let no_votes = ResidualVotes::new();
        let reports = [report(&certified, &no_votes)];

        let one = |origin: ConsensusEpoch, _: &BlockHash| origin == ConsensusEpoch::new(1);
        let partly = build_state(&previous, &reports, &index, rules_of(3), &one).unwrap();
        assert_eq!(partly.finalized(&slot(1, 1)), None);
        assert_eq!(
            partly.lock_records(&carried).collect::<Vec<_>>(),
            vec![LockRecord::recovery(ConsensusEpoch::new(2))]
        );

        let both = |origin: ConsensusEpoch, _: &BlockHash| origin.as_u64() <= 2;
        let released = build_state(&previous, &reports, &index, rules_of(3), &both).unwrap();
        assert_eq!(released.finalized(&slot(1, 1)), Some(rival));
        assert!(released.locks.is_empty());
        assert_eq!(released.notarized_count(), 0);
    }

    /// The unique-branch variant: a sole preserved block is finalized with
    /// origin Derived, the walk continues up a unique prefix and stops at a
    /// position with two preserved rivals; a preserved rival at the same
    /// position prevents finalization even for a one-block branch. The
    /// certificate-only control carries the same blocks as locks, and the
    /// two states never hash alike.
    #[test]
    fn duplicate_reporter_cannot_create_recovery_support() {
        let mut index = StubIndex::default();
        let block = index.add(1, 1, BlockHash::ZERO);
        let certified = CertifiedState::new();
        let mut votes = ResidualVotes::new();
        record(&mut votes, &index, block, ResidualKind::First);
        assert_eq!(
            build(
                &EpochLedger::new(),
                &[report(&certified, &votes); 3],
                &index,
                certificate_rules()
            ),
            Err(BuildStateError::RepeatedReporter)
        );
    }

    #[test]
    fn missing_or_wrong_account_ancestry_never_finalizes_a_prefix() {
        let mut index = StubIndex::default();
        let parent = index.add(2, 1, BlockHash::ZERO);
        let child = index.add(1, 2, parent);
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, child, CertifiedStatus::Finalized);
        let residual = ResidualVotes::new();
        assert_eq!(
            build(
                &EpochLedger::new(),
                &[report(&certified, &residual)],
                &index,
                certificate_rules()
            ),
            Err(BuildStateError::InvalidAncestry)
        );
        index.blocks.remove(&parent);
        assert!(matches!(
            build(
                &EpochLedger::new(),
                &[report(&certified, &residual)],
                &index,
                certificate_rules()
            ),
            Err(BuildStateError::MissingAncestry(_, missing)) if missing == parent
        ));
    }

    #[test]
    fn conflicting_explicit_finality_is_rejected() {
        let mut index = StubIndex::default();
        let a = index.add(1, 1, BlockHash::ZERO);
        let b = index.add(1, 1, BlockHash::ZERO);
        let mut certified = CertifiedState::new();
        for hash in [a, b] {
            certify(&mut certified, &index, hash, CertifiedStatus::Finalized);
        }
        assert_eq!(
            build(
                &EpochLedger::new(),
                &[report(&certified, &ResidualVotes::new())],
                &index,
                certificate_rules()
            ),
            Err(BuildStateError::ConflictingFinality)
        );
    }

    #[test]
    fn explicit_finality_prunes_all_descendants_of_an_inherited_conflict() {
        let mut index = StubIndex::default();
        let winner = index.add(1, 1, BlockHash::ZERO);
        let loser = index.add(1, 1, BlockHash::ZERO);
        let child = index.add(1, 2, loser);
        let grandchild = index.add(1, 3, child);
        let mut previous = EpochLedger::new();
        for hash in [loser, child, grandchild] {
            previous.keep(index.placement(&hash).unwrap().slot, placed(&index, hash));
            previous.set_lock_for_test(hash, RetainedKind::Recovery);
        }
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, winner, CertifiedStatus::Finalized);
        let no_votes = ResidualVotes::new();
        let reports = [report(&certified, &no_votes)];
        // Without the matching-origin witness the claim is not eligible
        assert_eq!(derive(&previous, &reports, &index), previous);
        let witness = |_: ConsensusEpoch, hash: &BlockHash| *hash == winner;
        let ledger =
            build_state(&previous, &reports, &index, certificate_rules(), &witness).unwrap();
        assert_eq!(ledger.finalized(&slot(1, 1)), Some(winner));
        assert_eq!(ledger.notarized_count(), 0);
        assert!(ledger.locks.is_empty());
    }

    #[test]
    fn lock_kind_is_committed_and_report_order_does_not_change_state() {
        let mut index = StubIndex::default();
        let block = index.add(1, 1, BlockHash::ZERO);
        let empty = CertifiedState::new();
        let mut votes = ResidualVotes::new();
        record(&mut votes, &index, block, ResidualKind::First);
        let mut selected: Vec<_> = (1..=3).map(|i| reported_by(i, &empty, &votes)).collect();
        let recovered = derive(&EpochLedger::new(), &selected, &index);
        selected.reverse();
        assert_eq!(recovered, derive(&EpochLedger::new(), &selected, &index));
        let mut certified = CertifiedState::new();
        certify(&mut certified, &index, block, CertifiedStatus::Notarized);
        let notarized = derive(
            &EpochLedger::new(),
            &[report(&certified, &ResidualVotes::new())],
            &index,
        );
        assert_ne!(recovered.state_hash(), notarized.state_hash());
        assert_eq!(recovered.notarized(&slot(1, 1)), vec![block]);
        assert_eq!(notarized.finalized(&slot(1, 1)), Some(block));
    }

    #[test]
    fn genesis_setup_reports_require_complete_history_not_synthetic_frontiers() {
        let mut index = StubIndex::default();
        let open = index.add(1, 1, BlockHash::ZERO);
        let second = index.add(1, 2, open);
        let frontier = index.add(1, 3, second);
        let mut certified = CertifiedState::new();
        for hash in [second, frontier] {
            certify(&mut certified, &index, hash, CertifiedStatus::Finalized);
        }
        let residual = ResidualVotes::new();
        let selection = [report(&certified, &residual)];
        let mut sparse = EpochLedger::new();
        sparse.finalize_genesis(slot(1, 3), frontier);
        assert!(
            build(
                &sparse,
                &selection,
                &ReportIndex::new(&sparse, &selection),
                certificate_rules()
            )
            .is_err()
        );
        let mut complete = EpochLedger::new();
        for hash in [open, second, frontier] {
            complete
                .finalize_genesis_block(index.placement(&hash).unwrap().slot, placed(&index, hash));
        }
        assert_eq!(
            derive(
                &complete,
                &selection,
                &ReportIndex::new(&complete, &selection)
            ),
            complete
        );
    }

    /// Case 8 (manifest omission), scripted. N = 6, validator 6 Byzantine,
    /// conflicting B and B'. Epoch 1: 4, 5, 6 first-vote B'; 1, 2, 3 do not
    /// vote there; closure 1 keeps B' under a recovery record of origin 1.
    /// Before installing S1, 1, 2, 3 first-vote B early in epoch 2 and
    /// late-notarize it in epoch 1, so with 6 there is XW_1(B) and NC_2(B),
    /// and they final-vote B under the overlap rule; 6 withholds its final
    /// vote, so FC_2(B) can still complete. Their reports tag B N.
    ///
    /// Without the final-vote report rule a manifest that lacks XW_1(B) is
    /// accepted and closure 2 keeps B' and drops B, whose final certificate
    /// can still form. With it, each of 1, 2, 3 lists its final vote for B,
    /// a report is justified only with XW_1(B), and the checkpoint built
    /// with the witness finalizes B (Rule 3).
    #[test]
    #[cfg(feature = "rai_protocol")]
    fn case_8_a_listed_final_vote_keeps_a_block_a_manifest_could_drop() {
        use crate::consensus::election::CertificateKinds;
        use crate::consensus::reports::unjustified;

        let mut index = StubIndex::default();
        let b = index.add(1, 1, BlockHash::ZERO);
        let b_rival = index.add(1, 1, BlockHash::ZERO);
        let at = slot(1, 1);
        let empty = CertifiedState::new();
        let mut rival_votes = ResidualVotes::new();
        record(&mut rival_votes, &index, b_rival, ResidualKind::First);
        let no_votes = ResidualVotes::new();

        // Closure 1: reports of 1, 2 (nothing) and 4, 5, 6 (B')
        let mut epoch1: Vec<_> = (1..=2).map(|i| reported_by(i, &empty, &no_votes)).collect();
        epoch1.extend([4, 5, 6].map(|i| reported_by(i, &empty, &rival_votes)));
        let s1 = build(&EpochLedger::new(), &epoch1, &index, rules_of(1)).unwrap();
        assert_eq!(
            s1.lock_records(&b_rival).collect::<Vec<_>>(),
            vec![LockRecord::recovery(ConsensusEpoch::new(1))]
        );
        assert!(s1.bypasses_record(&certified_at(&index, b), &BlockHash::ZERO));

        // Closure 2: 1, 2, 3 tag B N; their early first vote is summarized
        // by the tag, their final vote is listed only under the rule
        let mut tagged = s1.report_ledger();
        certify(&mut tagged, &index, b, CertifiedStatus::Notarized);
        let mut own = ResidualVotes::new();
        record(&mut own, &index, b, ResidualKind::EarlyFirst);
        record(&mut own, &index, b, ResidualKind::Final);
        let unlisted = ResidualVotes::derive(&tagged, own.entries());
        let listed = ResidualVotes::derive_with(&tagged, own.entries(), &|block, parent| {
            s1.bypasses_record(block, parent)
        });
        assert!(unlisted.is_empty());
        assert!(listed.contains(&certified_at(&index, b), ResidualKind::Final));
        let base = s1.report_ledger();
        let selection = |residual| -> Vec<SelectedReport> {
            let mut reports: Vec<_> = (1..=3).map(|i| reported_by(i, &tagged, residual)).collect();
            reports.extend([4, 5].map(|i| reported_by(i, &base, &no_votes)));
            reports
        };
        let witness = |origin: ConsensusEpoch, hash: &BlockHash| {
            origin == ConsensusEpoch::new(1) && *hash == b
        };

        // Before the rule: no witness in the manifest, B dropped, B' kept
        let dropped = build(&s1, &selection(&unlisted), &index, rules_of(2)).unwrap();
        assert!(dropped.notarized(&at).contains(&b_rival));
        assert!(!dropped.notarized(&at).contains(&b));
        assert_eq!(dropped.finalized(&at), None);

        // Under the rule: a report listing the final vote is justified only
        // with the witness, which then keeps B
        let notarized = |_: ConsensusEpoch, hashes: &[BlockHash]| {
            Some(vec![
                CertificateKinds {
                    notarization: true,
                    finalization: false,
                    fast: false,
                };
                hashes.len()
            ])
        };
        let justified = |held: &dyn Fn(ConsensusEpoch, &BlockHash) -> bool| {
            unjustified(
                ConsensusEpoch::new(2),
                &tagged,
                &listed,
                None,
                &notarized,
                // The R tag of B' is what S1 carries
                &|_, entry| entry.status == CertifiedStatus::Recovery,
                &|votes| vec![true; votes.len()],
                &|block, parent| {
                    s1.admits(
                        AccountSlot::new(block.account, block.height),
                        block.hash,
                        *parent,
                        held,
                    )
                },
            )
        };
        assert_eq!(justified(&|_, _| false), Some(vec![b]));
        assert_eq!(justified(&witness), Some(vec![]));
        let kept = build_state(&s1, &selection(&listed), &index, rules_of(2), &witness).unwrap();
        // B is the unique retained child with a closing-epoch NC, so Rule 3
        // promotes it; B' leaves the state
        assert_eq!(kept.finalized(&at), Some(b));
        assert!(kept.lock_records(&b_rival).next().is_none());
    }

    #[test]
    fn the_state_hash_does_not_depend_on_the_order_blocks_were_finalized() {
        let blocks: Vec<(AccountSlot, PlacedBlock)> = (1..=4u64)
            .flat_map(|account| {
                (1..=3u64).map(move |height| {
                    (
                        AccountSlot::new(Account::from(account), height),
                        PlacedBlock::new(
                            BlockHash::from(account * 10 + height),
                            BlockHash::from(account * 10 + height - 1),
                        ),
                    )
                })
            })
            .collect();
        let mut forward = EpochLedger::new();
        for (slot, block) in &blocks {
            forward.finalize_genesis_block(*slot, *block);
        }
        let mut backward = EpochLedger::new();
        for (slot, block) in blocks.iter().rev() {
            backward.finalize_genesis_block(*slot, *block);
        }
        assert_eq!(forward.state_hash(), backward.state_hash());
        let mut fewer = EpochLedger::new();
        for (slot, block) in &blocks[1..] {
            fewer.finalize_genesis_block(*slot, *block);
        }
        assert_ne!(forward.state_hash(), fewer.state_hash());
    }

    #[test]
    fn a_replaced_finalized_block_hashes_as_if_finalized_directly() {
        let slot = AccountSlot::new(Account::from(1), 1);
        let mut replaced = EpochLedger::new();
        replaced.finalize_genesis(slot, BlockHash::from(10));
        replaced.finalize_genesis(slot, BlockHash::from(11));
        let mut direct = EpochLedger::new();
        direct.finalize_genesis(slot, BlockHash::from(11));
        assert_eq!(replaced.state_hash(), direct.state_hash());
        assert_eq!(replaced.frontiers(), direct.frontiers());
    }

    #[test]
    fn the_kept_frontiers_advance_only_over_a_chain_without_gaps() {
        let account = Account::from(1);
        let at = |height: u64| {
            (
                AccountSlot::new(account, height),
                PlacedBlock::new(BlockHash::from(height), BlockHash::from(height - 1)),
            )
        };
        let mut state = EpochLedger::new();
        for height in [1, 2, 4, 5] {
            let (slot, block) = at(height);
            state.finalize_genesis_block(slot, block);
        }
        assert_eq!(state.frontiers()[&account], (2, BlockHash::from(2)));
        let (slot, block) = at(3);
        state.finalize_genesis_block(slot, block);
        assert_eq!(state.frontiers()[&account], (5, BlockHash::from(5)));
        let mut only_above_a_gap = EpochLedger::new();
        let (slot, block) = at(2);
        only_above_a_gap.finalize_genesis_block(slot, block);
        assert!(only_above_a_gap.frontiers().is_empty());
    }

    #[test]
    fn a_state_read_back_from_bytes_keeps_its_hash_and_frontiers() {
        let mut state = EpochLedger::new();
        for account in 1..=3u64 {
            for height in 1..=2u64 {
                state.finalize_genesis_block(
                    AccountSlot::new(Account::from(account), height),
                    PlacedBlock::new(
                        BlockHash::from(account * 10 + height),
                        BlockHash::from(account * 10 + height - 1),
                    ),
                );
            }
        }
        // An account with a gap, and one whose history starts above one
        for height in [1, 2, 4] {
            state.finalize_genesis_block(
                AccountSlot::new(Account::from(7), height),
                PlacedBlock::new(BlockHash::from(70 + height), BlockHash::from(69 + height)),
            );
        }
        state.finalize_genesis_block(
            AccountSlot::new(Account::from(8), 2),
            PlacedBlock::new(BlockHash::from(82), BlockHash::from(81)),
        );
        let read = EpochLedger::from_bytes(&state.to_bytes()).unwrap();
        assert_eq!(
            read.frontiers()[&Account::from(7)],
            (2, BlockHash::from(72))
        );
        assert!(!read.frontiers().contains_key(&Account::from(8)));
        assert_eq!(read.state_hash(), state.state_hash());
        assert_eq!(read.frontiers(), state.frontiers());
    }

    #[test]
    fn a_fetched_state_makes_the_same_report_base_as_one_built_afresh() {
        let block = |account: u64, height: u64| {
            (
                AccountSlot::new(Account::from(account), height),
                PlacedBlock::new(
                    BlockHash::from(account * 10 + height),
                    BlockHash::from(account * 10 + height - 1),
                ),
            )
        };
        let mut previous = EpochLedger::new();
        for account in 1..=4 {
            let (slot, placed) = block(account, 1);
            previous.finalize_genesis_block(slot, placed);
        }
        previous.retain_for_test(
            AccountSlot::new(Account::from(5), 1),
            BlockHash::from(51),
            BlockHash::ZERO,
        );
        let base = Arc::new(previous.report_ledger().into_report_base().0);
        let mut next = previous.derivation_start();
        for account in [1, 3] {
            let (slot, placed) = block(account, 2);
            next.finalize_genesis_block(slot, placed);
        }
        let fetched = EpochLedger::from_bytes(&next.to_bytes()).unwrap();
        assert!(fetched.finalized_beyond(&previous).is_none());
        let fresh = fetched.finalized_since(&previous).unwrap();
        assert_eq!(fresh.len(), 2);
        assert_eq!(
            fetched.next_report_base(&base, &fresh),
            fetched.report_ledger().into_report_base()
        );
    }

    /* Test helpers */

    /// f + p + 1 for the tests. A reporter weighs `REPORTER_WEIGHT`, so one
    /// report never reaches the recovery threshold and three do: a test that
    /// means to exercise `A_Q` has to say so by selecting three reporters.
    const MANY: Amount = Amount::raw(25);
    const REPORTER_WEIGHT: Amount = Amount::raw(10);

    fn derive(
        previous: &EpochLedger,
        selection: &[SelectedReport],
        index: &dyn BlockIndex,
    ) -> EpochLedger {
        build(previous, selection, index, certificate_rules()).unwrap()
    }

    /// BuildState with a manifest holding no exclusion witness
    fn build(
        previous: &EpochLedger,
        selection: &[SelectedReport],
        index: &dyn BlockIndex,
        rules: BuildRules,
    ) -> Result<EpochLedger, BuildStateError> {
        build_state(previous, selection, index, rules, &|_, _| false)
    }

    /// The paper's rules, with no represented NC predecessor-backed
    fn certificate_rules() -> BuildRules {
        rules_of(1)
    }

    /// The rules of the closure of an epoch
    fn rules_of(epoch: u64) -> BuildRules {
        BuildRules {
            epoch: ConsensusEpoch::new(epoch),
            many: MANY,
        }
    }

    fn report<'a>(
        certified: &'a CertifiedState,
        residual: &'a ResidualVotes,
    ) -> SelectedReport<'a> {
        reported_by(1, certified, residual)
    }

    fn reported_by<'a>(
        key: u64,
        certified: &'a CertifiedState,
        residual: &'a ResidualVotes,
    ) -> SelectedReport<'a> {
        SelectedReport {
            reporter: PrivateKey::from(key).public_key(),
            weight: REPORTER_WEIGHT,
            certified,
            residual,
        }
    }

    fn slot(account: u64, height: u64) -> AccountSlot {
        AccountSlot::new(Account::from(account), height)
    }

    fn vec_sorted(hashes: &[BlockHash]) -> Vec<BlockHash> {
        let mut sorted = hashes.to_vec();
        sorted.sort();
        sorted
    }

    /// A block of the stub index with the branch it continues
    fn placed(index: &StubIndex, hash: BlockHash) -> PlacedBlock {
        PlacedBlock::new(hash, index.placement(&hash).unwrap().previous)
    }

    fn certified_at(index: &StubIndex, hash: BlockHash) -> CertifiedBlock {
        let placement = index.placement(&hash).unwrap();
        CertifiedBlock::new(placement.slot.account, placement.slot.height, hash)
    }

    /// Certifies a block of the stub index, with the branch it continues
    fn certify(
        state: &mut CertifiedState,
        index: &StubIndex,
        hash: BlockHash,
        status: CertifiedStatus,
    ) {
        let placement = index.placement(&hash).unwrap();
        state.certify(certified_at(index, hash), placement.previous, status);
    }

    /// Records a residual vote for a block of the stub index
    fn record(votes: &mut ResidualVotes, index: &StubIndex, hash: BlockHash, kind: ResidualKind) {
        let placement = index.placement(&hash).unwrap();
        votes.record(certified_at(index, hash), placement.previous, kind);
    }

    /// The blocks the deriving validator holds, as a stub of the ledger
    #[derive(Default)]
    struct StubIndex {
        blocks: HashMap<BlockHash, BlockPlacement>,
    }

    impl StubIndex {
        /// A block of an account at a height, following the given parent.
        /// The hash is made unique so that siblings differ.
        fn add(&mut self, account: u64, height: u64, previous: BlockHash) -> BlockHash {
            let hash = BlockHash::from(1000 + self.blocks.len() as u64);
            self.blocks.insert(
                hash,
                BlockPlacement {
                    slot: AccountSlot::new(Account::from(account), height),
                    previous,
                },
            );
            hash
        }
    }

    impl BlockIndex for StubIndex {
        fn placement(&self, hash: &BlockHash) -> Option<BlockPlacement> {
            self.blocks.get(hash).copied()
        }
    }
}
