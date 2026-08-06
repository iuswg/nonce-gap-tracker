use nonce_tracker::{parse_json_line, Tracker, TxRecord};

#[test]
fn parses_minimal_record() {
    let tx = parse_json_line(r#"{"address":"0xabc","nonce":7,"hash":"0x01"}"#).unwrap();
    assert_eq!(tx.address, "0xabc");
    assert_eq!(tx.nonce, 7);
    assert_eq!(tx.hash.as_deref(), Some("0x01"));
}

#[test]
fn reports_missing_and_duplicate_nonces() {
    let mut tracker = Tracker::new();
    for nonce in [0u64, 1, 3, 3, 5] {
        tracker.record(TxRecord {
            address: "0xabc".to_string(),
            nonce,
            hash: None,
        });
    }
    let report = tracker.report("0xabc", 0);
    assert_eq!(report.observed, 5);
    assert_eq!(report.unique, 4);
    assert_eq!(report.gaps, vec![(2, 2), (4, 4)]);
    assert_eq!(report.duplicates, vec![3]);
    assert_eq!(report.next_nonce, 6);
    assert!(!report.is_clean());
}

#[test]
fn clean_sequence_stops_at_next_nonce() {
    let mut tracker = Tracker::new();
    for nonce in [0u64, 1, 2] {
        tracker.record(TxRecord {
            address: "0xabc".to_string(),
            nonce,
            hash: None,
        });
    }
    let report = tracker.report("0xabc", 0);
    assert!(report.is_clean());
    assert_eq!(report.next_nonce, 3);
    assert_eq!(report.gaps_label(), "none");
}

#[test]
fn ignores_other_addresses() {
    let mut tracker = Tracker::new();
    tracker.record(TxRecord {
        address: "0xabc".to_string(),
        nonce: 0,
        hash: None,
    });
    tracker.record(TxRecord {
        address: "0xdef".to_string(),
        nonce: 9,
        hash: None,
    });
    let report = tracker.report("0xabc", 0);
    assert_eq!(report.observed, 1);
    assert_eq!(report.next_nonce, 1);
}
