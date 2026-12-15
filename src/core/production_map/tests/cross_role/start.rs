use super::*;
use crate::core::production_map::service_queue_support::validate_queue_action_request;

// HTTP can reject an unassigned person before the queue sees the request.
// The service must still protect callers that already resolved a real order.
#[test]
fn cut_start_requires_its_own_assignment_at_the_queue_boundary() {
    for (id, scope) in [
        ("CR-START-013 / CR-START-011", vec![PRESS.to_owned()]),
        (
            "CR-START-020 / CR-START-019 / CR-START-018 / CR-START-017",
            vec![],
        ),
    ] {
        if !scope.is_empty() {
            assert_eq!(
                validate_queue_action_request(PRESS, ORDER, &scope),
                Ok(()),
                "{id}: real assigned press"
            );
        }
        assert_eq!(
            validate_queue_action_request(CUT, ORDER, &scope),
            Err(ProductionMapError::ApparatusNotAssigned),
            "{id}: queue assignment {scope:?} must not grant Cut"
        );
        let mut available = scope;
        available.push(CUT.into());
        assert_eq!(
            validate_queue_action_request(CUT, ORDER, &available),
            Ok(()),
            "{id}: assigned Cut"
        );
    }
}
