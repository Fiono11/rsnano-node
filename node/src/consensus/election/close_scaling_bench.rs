//! How the per-close work of a validator grows with the decided state: one
//! epoch of fresh finalized blocks over states of growing size, each step of
//! a close timed on its own. Run with
//! `cargo test --release -p rsnano_node --features rai_protocol --lib close_scaling -- --ignored --nocapture`
//! (`CLOSE_SCALING_SIZES=100000,400000` and `CLOSE_SCALING_EPOCH=8000` change the sizes).

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use rsnano_types::{Account, BlockHash};

use super::*;
use crate::consensus::{ActiveElectionsContainer, EpochCertifiedParts};

#[test]
#[ignore = "benchmark: run explicitly with --ignored --nocapture"]
fn close_scaling() {
    let sizes = env_list("CLOSE_SCALING_SIZES", &[50_000, 200_000, 800_000]);
    let epoch = env_list("CLOSE_SCALING_EPOCH", &[8_000])[0];
    println!("state_entries,epoch_blocks,step,ms");
    for &size in &sizes {
        for (step, time) in close_steps(size, epoch) {
            println!("{size},{epoch},{step},{:.1}", time.as_secs_f64() * 1000.0);
        }
    }
}

/// The steps of one close at a validator, over a decided predecessor of
/// `size` finalized blocks (two per account) and an epoch finalizing
/// `epoch` blocks, each the third block of an account
fn close_steps(size: usize, epoch: usize) -> Vec<(&'static str, Duration)> {
    let accounts = size / 2;
    let mut steps = Vec::new();
    let mut timed = |name: &'static str, steps: &mut Vec<_>, f: &mut dyn FnMut()| {
        let started = Instant::now();
        f();
        steps.push((name, started.elapsed()));
    };

    let mut previous = EpochLedger::new();
    for account in 1..=accounts as u64 {
        previous.finalize_genesis_block(slot(account, 1), placed(account, 1));
        previous.finalize_genesis_block(slot(account, 2), placed(account, 2));
    }
    let base = Arc::new(previous.report_ledger().into_report_base().0);
    // The epoch's fresh blocks, spread over the accounts
    let stride = (accounts / epoch).max(1) as u64;
    let fresh: Vec<u64> = (0..epoch as u64).map(|i| 1 + i * stride).collect();

    // Freeze: the live certified state and the signed report
    let mut certified = CertifiedState::new();
    timed("certified_parts_build", &mut steps, &mut || {
        let finalized = fresh
            .iter()
            .map(|&account| (block(account, 3), hash(account, 2)))
            .collect();
        certified =
            EpochCertifiedParts::finalized_only_for_test(Some(base.clone()), finalized).build();
    });
    let mut report = CertifiedState::new();
    timed("complete_report", &mut steps, &mut || {
        report = ActiveElectionsContainer::complete_report_on(
            Some(&base),
            Some(&previous),
            &certified,
            &ResidualVotes::new(),
        )
        .0;
    });
    timed("report_root", &mut steps, &mut || {
        std::hint::black_box(report.root());
    });
    timed("changed_items", &mut steps, &mut || {
        std::hint::black_box(report.changed_items(&base));
    });

    // Derivation: the decided state of the epoch
    let mut next = EpochLedger::new();
    timed("derivation_start", &mut steps, &mut || {
        next = previous.derivation_start();
    });
    timed("finalize_epoch_blocks", &mut steps, &mut || {
        for &account in &fresh {
            next.finalize_genesis_block(slot(account, 3), placed(account, 3));
        }
    });
    timed("state_hash", &mut steps, &mut || {
        std::hint::black_box(next.state_hash());
    });

    // Installation
    timed("next_report_base", &mut steps, &mut || {
        let fresh = next
            .finalized_beyond(&previous)
            .expect("fresh slots tracked");
        std::hint::black_box(next.next_report_base(&base, fresh));
    });
    timed("report_base_afresh", &mut steps, &mut || {
        std::hint::black_box(next.report_ledger().into_report_base());
    });
    timed("frontier_scan", &mut steps, &mut || {
        std::hint::black_box(next.frontier_entries().filter(|(_, (h, _))| *h > 2).count());
    });
    timed("durable_delta", &mut steps, &mut || {
        std::hint::black_box(next.delta_bytes(&previous));
    });
    timed("to_bytes", &mut steps, &mut || {
        std::hint::black_box(next.to_bytes());
    });
    steps
}

/* Test helpers */

fn env_list(name: &str, default: &[usize]) -> Vec<usize> {
    std::env::var(name)
        .ok()
        .map(|value| {
            value
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect()
        })
        .filter(|values: &Vec<usize>| !values.is_empty())
        .unwrap_or_else(|| default.to_vec())
}

fn hash(account: u64, height: u64) -> BlockHash {
    BlockHash::from(account * 16 + height)
}

fn slot(account: u64, height: u64) -> AccountSlot {
    AccountSlot::new(Account::from(account), height)
}

fn placed(account: u64, height: u64) -> PlacedBlock {
    let previous = if height == 1 {
        BlockHash::ZERO
    } else {
        hash(account, height - 1)
    };
    PlacedBlock::new(hash(account, height), previous)
}

fn block(account: u64, height: u64) -> CertifiedBlock {
    CertifiedBlock::new(Account::from(account), height, hash(account, height))
}

#[test]
#[ignore = "benchmark: run explicitly with --ignored --nocapture"]
fn map_lookup_cost() {
    use std::collections::BTreeMap;
    let n = 100_000u64;
    let keys: Vec<CertifiedBlock> = (1..=n).map(|a| block(a, 1)).collect();
    let std_map: BTreeMap<CertifiedBlock, u64> = keys.iter().map(|k| (*k, 1u64)).collect();
    let imbl_map: imbl::OrdMap<CertifiedBlock, u64> = keys.iter().map(|k| (*k, 1u64)).collect();
    let probes: Vec<CertifiedBlock> = (0..1_000_000u64)
        .map(|i| keys[((i * 7919) % n) as usize])
        .collect();
    let started = Instant::now();
    let hits = probes.iter().filter(|k| std_map.contains_key(k)).count();
    println!(
        "btreemap {} hits {:.1} ms",
        hits,
        started.elapsed().as_secs_f64() * 1e3
    );
    let started = Instant::now();
    let hits = probes.iter().filter(|k| imbl_map.contains_key(*k)).count();
    println!(
        "imbl     {} hits {:.1} ms",
        hits,
        started.elapsed().as_secs_f64() * 1e3
    );
}
