use nonce_tracker::{Tracker, TxRecord};

#[test]
fn gaps_begin_at_custom_start() {
    let mut tracker = Tracker::new();
    for nonce in [5u64, 6, 8] {
        tracker.record(TxRecord {
            address: "0xabc".to_string(),
            nonce,
            hash: None,
        });
    }
    let report = tracker.report("0xabc", 5);
    assert_eq!(report.gaps, vec![(7, 7)]);
    assert_eq!(report.next_nonce, 9);
}
