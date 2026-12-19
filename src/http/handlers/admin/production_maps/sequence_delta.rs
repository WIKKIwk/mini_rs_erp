//! Shared wire primitives for queue moves and minimal acknowledgements.
pub(crate) use deltasync::patch::{fingerprint, sequence_edit};

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn ids(size: usize) -> Vec<String> {
        (0..size).map(|i| format!("order-{i:06}")).collect()
    }

    fn apply(before: &[String], edit: &Value) -> Vec<String> {
        assert_eq!(edit["base_len"], before.len());
        assert_eq!(edit["base_hash"], fingerprint(before));
        let mut after = Vec::new();
        for op in edit["ops"].as_array().unwrap() {
            match op[0].as_u64().unwrap() {
                0 => {
                    let start = op[1].as_u64().unwrap() as usize;
                    let len = op[2].as_u64().unwrap() as usize;
                    after.extend_from_slice(&before[start..start + len]);
                }
                1 => after.extend(
                    op[1]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap().into()),
                ),
                _ => panic!("unknown operation"),
            }
        }
        assert_eq!(edit["len"], after.len());
        assert_eq!(edit["hash"], fingerprint(&after));
        after
    }

    #[test]
    fn a_single_move_of_ten_thousand_ids_needs_four_ranges() {
        let before = ids(10_000);
        let mut after = before.clone();
        let moved = after.remove(9_998);
        after.insert(1, moved);
        let edit = sequence_edit(&before, &after).unwrap();
        assert_eq!(edit["ops"].as_array().unwrap().len(), 4);
        assert!(serde_json::to_vec(&edit).unwrap().len() < 200);
        assert_eq!(apply(&before, &edit), after);
    }

    #[test]
    fn mixed_insert_remove_move_and_unicode_round_trip() {
        let before = ids(1_000);
        let mut after = before.clone();
        after.remove(41);
        let moved = after.remove(800);
        after.insert(2, moved);
        after.splice(60..60, ["yangi-ўзбек-😀".into(), "new-id".into()]);
        let edit = sequence_edit(&before, &after).unwrap();
        assert_eq!(apply(&before, &edit), after);
    }

    #[test]
    fn small_dense_empty_duplicate_and_unchanged_lists_use_legacy_replacement() {
        assert!(sequence_edit(&ids(3), &ids(3)).is_none());
        assert!(sequence_edit(&[], &ids(3)).is_none());
        assert!(sequence_edit(&ids(3), &[]).is_none());
        assert!(sequence_edit(&ids(3), &["different".into()]).is_none());
        assert!(sequence_edit(&ids(100), &vec!["same".into(); 100]).is_none());
        let duplicate = vec!["same".into(); 100];
        assert!(sequence_edit(&duplicate, &ids(100)).is_none());
    }

    #[test]
    fn fingerprints_encode_boundaries_order_and_unicode() {
        assert_eq!(fingerprint(&[]), "cbf29ce484222325");
        assert_ne!(
            fingerprint(&["ab".into(), "c".into()]),
            fingerprint(&["a".into(), "bc".into()])
        );
        assert_ne!(
            fingerprint(&ids(2)),
            fingerprint(&ids(2).into_iter().rev().collect::<Vec<_>>())
        );
        // Shared with the Dart reducer regression fixtures.
        assert_eq!(
            fingerprint(&["order-000000".into(), "ўзбек-😀".into()]),
            "054688fb8e618984"
        );
    }
}
