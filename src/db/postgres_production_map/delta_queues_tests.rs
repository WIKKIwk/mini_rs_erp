use super::*;
use crate::core::production_map::queue_state::{
    ApparatusQueueAction::{Resume, Start},
    ApparatusQueueOrderState, apply_queue_action, apply_unordered_queue_action,
};
use serde_json::json;

const PRESS: &str = "apparatus:default:press";
const CUT: &str = "apparatus:default:cut";

fn cursor(token: &str) -> Value {
    json!({"id":"cursor","payload":token})
}

fn state(key: &str, order: &str, value: Value) -> Value {
    json!({"id":format!("d:{key}"),"order_id":order,"payload":value})
}

fn baseline() -> QueueCache {
    let mut cache = QueueCache::default();
    cache
        .replace(vec![
            cursor("10:10:"),
            json!({"id":format!("q:{PRESS}"),"payload":[5,["a","b"]]}),
            json!({"id":format!("s:{PRESS}"),"payload":{"a":"paused","b":"pending"}}),
            json!({"id":format!("s:{CUT}"),"payload":{"a":"pending"}}),
        ])
        .unwrap();
    cache
}

#[test]
fn active_order_blocks_other_starts_and_resumes_even_across_reorders() {
    let mut cache = baseline();
    cache
        .advance(vec![
            cursor("11:11:"),
            state(PRESS, "b", json!("in_progress")),
            json!({"id":format!("q:{PRESS}"),"payload":[6,["b","a"]]}),
        ])
        .unwrap();
    let ((sequences, revisions), states) = &cache.queues;
    assert_eq!(states[CUT]["a"], "pending");
    assert_eq!(revisions[PRESS], 6);
    assert_eq!(sequences[PRESS], ["b", "a"]);
    let mut parsed = states[PRESS]
        .iter()
        .map(|(id, value)| (id.clone(), ApparatusQueueOrderState::parse(value).unwrap()))
        .collect::<BTreeMap<_, _>>();
    let before = parsed.clone();
    for action in [Start, Resume] {
        assert_eq!(
            apply_queue_action(&sequences[PRESS], &mut parsed, "a", action),
            Err(ProductionMapError::QueueActionNotAllowed)
        );
        assert_eq!(
            apply_unordered_queue_action(&mut parsed, "a", action),
            Err(ProductionMapError::QueueActionNotAllowed)
        );
        assert_eq!(parsed, before);
    }
    cache
        .advance(vec![
            cursor("12:12:"),
            state(PRESS, "b", json!("completed")),
        ])
        .unwrap();
    let ((sequences, _), states) = &cache.queues;
    parsed.insert(
        "b".into(),
        ApparatusQueueOrderState::parse(&states[PRESS]["b"]).unwrap(),
    );
    apply_queue_action(&sequences[PRESS], &mut parsed, "a", Resume).unwrap();
    assert_eq!(parsed["a"], ApparatusQueueOrderState::InProgress);
}

#[test]
fn malformed_or_missing_cursor_cannot_partially_change_baseline() {
    let mut cache = baseline();
    let before = cache.queues.clone();
    let update = state(PRESS, "a", json!("completed"));
    for batch in [
        vec![update.clone()],
        vec![cursor("15:15:"), update.clone(), state(CUT, "b", json!(5))],
        vec![cursor("15:15:"), update, json!({"id":"bad"})],
    ] {
        assert!(cache.advance(batch).is_err());
        assert_eq!(cache.cursor.as_deref(), Some("10:10:"));
        assert_eq!(cache.queues, before);
    }
    assert!(!cache.advance(vec![json!({"id":"reset"})]).unwrap());
    assert_eq!(cache.queues, before);
    cache.replace(vec![cursor("20:20:")]).unwrap();
    assert_eq!(cache.queues, SnapshotQueues::default());
}

#[test]
fn removals_and_reinsertions_match_fresh_snapshot() {
    let mut cache = baseline();
    cache
        .advance(vec![
            cursor("11:11:"),
            state(CUT, "a", Value::Null),
            state(PRESS, "b", Value::Null),
            json!({"id":format!("q:{PRESS}"),"payload":null}),
        ])
        .unwrap();
    let mut fresh = QueueCache::default();
    fresh
        .replace(vec![
            cursor("11:11:"),
            json!({"id":format!("s:{PRESS}"),"payload":{"a":"paused"}}),
        ])
        .unwrap();
    assert_eq!(cache.queues, fresh.queues);
    cache
        .advance(vec![
            cursor("12:12:"),
            state(PRESS, "b", json!("pending")),
            state(CUT, "a", json!("pending")),
            json!({"id":format!("q:{PRESS}"),"payload":[5,["a","b"]]}),
        ])
        .unwrap();
    assert_eq!(cache.queues, baseline().queues);
}
