SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '60s';

ALTER TABLE mini_raw_material_stock DROP CONSTRAINT mini_raw_material_stock_status_allowed,
    ADD CONSTRAINT mini_raw_material_stock_status_allowed CHECK (status IN ('available','reserved','in_use','consumed','deleted','on_paddon','return_pending')),
    ADD CONSTRAINT mini_return_pending_reference CHECK (
        status <> 'return_pending' OR (qty > 0 AND reserved_order_id <> ''
            AND coalesce(payload_json->>'pending_return_id','') <> ''));
CREATE UNIQUE INDEX mini_pending_material_return ON mini_raw_material_stock ((payload_json->>'pending_return_id'))
    WHERE status='return_pending';

ALTER TABLE mini_raw_material_events DROP CONSTRAINT mini_rme_status_before_allowed,
    ADD CONSTRAINT mini_rme_status_before_allowed CHECK (stock_status_before IN ('available','reserved','in_use','consumed','deleted','on_paddon','return_pending')),
    DROP CONSTRAINT mini_rme_status_after_allowed,
    ADD CONSTRAINT mini_rme_status_after_allowed CHECK (stock_status_after IN ('available','reserved','in_use','consumed','deleted','on_paddon','return_pending'));
ALTER TABLE mini_raw_material_events DROP CONSTRAINT mini_rme_event_type_allowed;
ALTER TABLE mini_raw_material_events ADD CONSTRAINT mini_rme_event_type_allowed CHECK (
    event_type IN ('receipt_posted','order_reserved','order_unreserved','usage_started',
        'usage_cancelled','return_requested','return_accepted','consumption_posted','consumption_reversed','adjustment_increase',
        'adjustment_decrease','transfer_in','transfer_out','stock_corrected','stock_deleted',
        'split_consumed','split_produced','delivery_received','layer_remainder_returned')
);
ALTER TABLE mini_raw_material_events DROP CONSTRAINT mini_rme_qty_sign_allowed;
ALTER TABLE mini_raw_material_events ADD CONSTRAINT mini_rme_qty_sign_allowed CHECK (
    CASE WHEN event_type IN ('receipt_posted','adjustment_increase','transfer_in','split_produced',
                            'layer_remainder_returned','consumption_reversed') THEN qty_delta > 0
         WHEN event_type IN ('consumption_posted','adjustment_decrease','transfer_out',
                            'stock_deleted','split_consumed') THEN qty_delta < 0
         WHEN event_type IN ('order_reserved','order_unreserved','usage_started',
                            'usage_cancelled','return_requested','return_accepted','delivery_received') THEN qty_delta = 0
         WHEN event_type = 'stock_corrected' THEN TRUE ELSE FALSE END
);
ALTER TABLE mini_raw_material_events ADD CONSTRAINT mini_material_return_transition CHECK (
    CASE event_type
        WHEN 'return_requested' THEN stock_status_before IS NOT DISTINCT FROM 'in_use'
            AND stock_status_after IS NOT DISTINCT FROM 'return_pending'
        WHEN 'return_accepted' THEN stock_status_before IS NOT DISTINCT FROM 'return_pending'
            AND stock_status_after IS NOT DISTINCT FROM 'available'
        ELSE true END
);
