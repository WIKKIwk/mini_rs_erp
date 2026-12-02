use std::sync::Arc;

use crate::core::apparatus_standard::QueueDiscipline;
use crate::core::apparatus_standard::test_support::{TestApparatusSpec, runtime_configuration};
use crate::core::production_map::*;

use super::fixtures::{canonical_apparatus_stage_map, canonical_two_stage_map};

const LAMINATION_ID: &str = "apparatus:default:asset-007";
const REZKA_ID: &str = "apparatus:default:asset-010";

#[tokio::test]
async fn free_pick_rezka_exposes_start_for_waiting_lamination_wip_outside_queue_head() {
    assert_rezka_start_with_waiting_wip(QueueDiscipline::FreePick).await;
}

#[tokio::test]
async fn strict_rezka_rejects_waiting_lamination_wip_outside_queue_head() {
    assert_rezka_start_with_waiting_wip(QueueDiscipline::StrictSequence).await;
}

const TARGET_ORDER: &str = "zakaz-rezka-partial-wip";
const QUEUE_HEAD: &str = "zakaz-rezka-head";

async fn waiting_lamination_roll(
    discipline: QueueDiscipline,
) -> (
    ProductionMapService,
    Arc<MemoryProductionMapStore>,
    QueueActionActor,
    String,
) {
    let store = Arc::new(MemoryProductionMapStore::new());
    let lamination =
        runtime_configuration(TestApparatusSpec::laminate(LAMINATION_ID, "Laminatsiya 1"));
    let mut rezka = runtime_configuration(TestApparatusSpec::cut(REZKA_ID, "Rezka"));
    rezka.queue.discipline = discipline;
    let service = ProductionMapService::new(
        store.clone(),
        Arc::new(TestCanonicalApparatusResolver::new([lamination, rezka])),
    );

    let mut target_map = canonical_two_stage_map(
        TARGET_ORDER,
        LAMINATION_ID,
        "Laminatsiya 1",
        REZKA_ID,
        "Rezka",
    );
    target_map
        .nodes
        .iter_mut()
        .find(|node| node.id == "second")
        .expect("Rezka node")
        .rezka_kadr_count = Some(1);
    service.upsert_map(target_map).await.expect("target map");
    let mut head_map = canonical_apparatus_stage_map(QUEUE_HEAD, REZKA_ID, "Rezka");
    head_map
        .nodes
        .iter_mut()
        .find(|node| node.id == "apparatus")
        .expect("queue-head Rezka node")
        .rezka_kadr_count = Some(1);
    service.upsert_map(head_map).await.expect("queue-head map");
    service
        .set_apparatus_sequence(LAMINATION_ID, vec![TARGET_ORDER.to_string()])
        .await
        .expect("lamination sequence");
    service
        .set_apparatus_sequence(
            REZKA_ID,
            vec![QUEUE_HEAD.to_string(), TARGET_ORDER.to_string()],
        )
        .await
        .expect("rezka sequence");

    let actor = QueueActionActor {
        role: "aparatchi".to_string(),
        ref_: "worker-rezka-partial-wip".to_string(),
        display_name: "Rezka partial WIP worker".to_string(),
    };
    service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            TARGET_ORDER,
            queue_state::ApparatusQueueAction::Start,
            &[LAMINATION_ID.to_string()],
            actor.clone(),
            QueueProgressInput::default(),
        )
        .await
        .expect("lamination start");
    let paused = service
        .apply_apparatus_queue_action_with_progress(
            LAMINATION_ID,
            TARGET_ORDER,
            queue_state::ApparatusQueueAction::Pause,
            &[LAMINATION_ID.to_string()],
            actor.clone(),
            QueueProgressInput {
                produced_qty: Some(100.0),
                uom: "m".to_string(),
                ..QueueProgressInput::default()
            },
        )
        .await
        .expect("lamination waiting WIP");
    let qr_payload = paused.progress_batch.expect("lamination WIP").qr_payload;
    (service, store, actor, qr_payload)
}

async fn assert_rezka_start_with_waiting_wip(discipline: QueueDiscipline) {
    let (service, _, actor, qr_payload) = waiting_lamination_roll(discipline).await;
    let states_before = service.apparatus_queue_states().await.expect("states");

    let controls = service
        .queue_action_controls()
        .await
        .expect("queue controls");
    let rezka_control = controls
        .get(REZKA_ID)
        .and_then(|orders| orders.get(TARGET_ORDER))
        .expect("target Rezka control");

    assert!(!rezka_control.previous_stage_ready);
    let free_pick = discipline == QueueDiscipline::FreePick;
    assert_eq!(
        rezka_control.interaction.blocking_reason_code,
        if free_pick { "" } else { "waiting_sequence" }
    );
    assert_eq!(
        rezka_control
            .allowed_actions
            .contains(&queue_state::ApparatusQueueAction::Start),
        free_pick
    );

    let start = service
        .apply_apparatus_queue_action_with_progress(
            REZKA_ID,
            TARGET_ORDER,
            queue_state::ApparatusQueueAction::Start,
            &[REZKA_ID.to_string()],
            actor,
            QueueProgressInput {
                qr_payload: qr_payload.clone(),
                ..QueueProgressInput::default()
            },
        )
        .await;
    if free_pick {
        assert_eq!(
            rezka_control.interaction.previous_wip_mode,
            ApparatusQueuePreviousWipMode::ScanRequired
        );
        assert_eq!(
            rezka_control.interaction.mode,
            ApparatusQueueInteractionMode::FreshStart
        );
        let started = start.expect("free-pick start outside queue head");
        assert_eq!(
            started.states.get(TARGET_ORDER).map(String::as_str),
            Some("in_progress")
        );
    } else {
        assert_eq!(
            rezka_control.interaction.mode,
            ApparatusQueueInteractionMode::FreshStartBlocked
        );
        assert_eq!(start, Err(ProductionMapError::QueueActionNotAllowed));
        assert_eq!(
            service.apparatus_queue_states().await.expect("states"),
            states_before
        );
    }
    let batch = service
        .progress_batch_for_qr("", &qr_payload)
        .await
        .expect("WIP");
    assert_eq!(
        batch.wip_status,
        if free_pick {
            OrderProgressBatchWipStatus::InUse
        } else {
            OrderProgressBatchWipStatus::Waiting
        }
    );
}

#[tokio::test]
async fn scoped_rezka_includes_hidden_reentry_only_when_it_can_block_the_visible_order() {
    for discipline in [QueueDiscipline::StrictSequence, QueueDiscipline::FreePick] {
        let (service, store, _, _) = waiting_lamination_roll(discipline).await;
        for peer_first in [true, false] {
            let sequence = if peer_first {
                [TARGET_ORDER, QUEUE_HEAD]
            } else {
                [QUEUE_HEAD, TARGET_ORDER]
            };
            store
                .put_apparatus_sequence(REZKA_ID, sequence.map(str::to_owned).to_vec())
                .await
                .unwrap();
            for state in ["completed", "frozen", "in_progress", "paused"] {
                store
                    .put_apparatus_queue_states(
                        REZKA_ID,
                        [(TARGET_ORDER.to_owned(), state.to_owned())].into(),
                    )
                    .await
                    .unwrap();
                service.notify_live();
                let (page, _) = service
                    .order_snapshot_shared_with_revision(&[QUEUE_HEAD.into()])
                    .await
                    .unwrap();
                let full = service.queue_action_controls().await.unwrap();
                let visible = &page.queue_action_controls[REZKA_ID][QUEUE_HEAD];
                assert_eq!(visible, &full[REZKA_ID][QUEUE_HEAD]);
                if state == "completed" {
                    let may_start = discipline == QueueDiscipline::FreePick || !peer_first;
                    assert_eq!(
                        visible
                            .allowed_actions
                            .contains(&queue_state::ApparatusQueueAction::Start),
                        may_start
                    );
                }
            }
        }
    }
}
