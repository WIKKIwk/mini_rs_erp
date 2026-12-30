use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{any, get, post};

use crate::app::AppState;
use crate::core::chat_media::{MAX_CHAT_IMAGE_SIZE_BYTES, MAX_CHAT_MEDIA_CHUNK_SIZE_BYTES};
use crate::http::handlers::{
    app_update, auth, calculate, chat, customer, gscale, iroh_discovery, notifications, profile,
    push, qolip, returned_paint, rezka, rps_batch, server, stock_entry, supplier, telegram, werka,
};

pub(super) fn routes() -> Router<AppState> {
    use crate::http::handlers::preparation::{director, people};
    Router::new()
        .route("/v1/mobile/people/staff", get(people::staff))
        .route("/v1/mobile/people/card", post(people::save_card))
        .route("/v1/mobile/people/incident", post(people::record_incident))
        .route("/v1/mobile/people/incidents", get(people::incidents))
        .route("/v1/mobile/director/preparation/workspace", get(crate::http::handlers::preparation::workspace::profile))
        .route("/v1/mobile/director/qadoq", get(director::qadoq))
        .route("/v1/mobile/director/sections", get(director::sections).post(director::save_section))
        .route("/v1/mobile/director/metrics", get(people::metrics))
        .route("/v1/mobile/director/molds", get(people::molds))
        .route("/v1/mobile/director/stock", get(crate::http::handlers::preparation::director_stock))
        .route("/v1/mobile/director/preparation", get(crate::http::handlers::preparation::director_preparation))
        .route("/v1/mobile/metalayzer/material", get(crate::http::handlers::metalayzer::material))
        .route("/v1/mobile/metalayzer/materials", get(crate::http::handlers::metalayzer::materials))
        .route("/v1/mobile/metalayzer/complete", post(crate::http::handlers::metalayzer::complete))
        .route("/v1/mobile/production-tasks/window", get(crate::http::handlers::admin::production_tasks_window))
        .route("/v1/mobile/production-tasks/live", get(crate::http::handlers::admin::production_tasks_live))
        .route("/v1/mobile/raw-material-split/live", get(crate::http::handlers::admin::production_maps::split_live::live))
        .route("/v1/mobile/raw-material-split/snapshot", get(crate::http::handlers::raw_material_split::snapshot))
        .route("/v1/mobile/raw-material-split/source", get(crate::http::handlers::raw_material_split::source))
        .route("/v1/mobile/preparation/cutting/correction", post(crate::http::handlers::raw_material_split::correction))
        .route("/v1/mobile/raw-material-split/start", axum::routing::post(crate::http::handlers::raw_material_split::start))
        .route("/v1/mobile/raw-material-split/split", axum::routing::post(crate::http::handlers::raw_material_split::split))
        .route("/v1/mobile/raw-material-split/print", axum::routing::post(crate::http::handlers::raw_material_split::print))
        .route("/v1/mobile/raw-material-split/issues", axum::routing::post(crate::http::handlers::raw_material_split::report_issue))
        .route(
            "/v1/mobile/raw-material-paddons",
            get(crate::http::handlers::preparation::raw_material_paddons)
                .post(crate::http::handlers::preparation::receive_raw_material_paddon),
        )
        .route("/v1/mobile/raw-material-paddons/roll-options", post(crate::http::handlers::preparation::inventory_paddon_options))
        .route("/v1/mobile/raw-material-paddons/roll-attach", post(crate::http::handlers::preparation::attach_inventory_rolls))
        .route("/v1/mobile/raw-material-paddons/roll-notes", axum::routing::patch(crate::http::handlers::preparation::save_inventory_roll_notes))
        .route(
            "/v1/mobile/raw-material-paddons/issues",
            get(crate::http::handlers::preparation::raw_material_paddon_issues)
                .post(crate::http::handlers::preparation::issue_raw_material_paddon),
        )
        .route("/v1/mobile/raw-material-paddons/issues/print", post(crate::http::handlers::preparation::track_paddon_print))
        .route("/v1/mobile/werka/qr/preview", get(crate::http::handlers::admin::werka_qr_preview))
        .route("/v1/mobile/werka/wip/receive", axum::routing::post(crate::http::handlers::admin::werka_wip_receive))
        .route("/v1/mobile/werka/paddons/preview", get(crate::http::handlers::admin::werka_paddon_preview))
        .route("/v1/mobile/werka/paddons/receive", axum::routing::post(crate::http::handlers::admin::werka_paddon_receive))
        .route("/v1/mobile/preparation/snapshot", get(crate::http::handlers::preparation::snapshot))
        .route(
            "/v1/mobile/preparation/apparatus-settings",
            get(crate::http::handlers::preparation::apparatus_settings)
                .put(crate::http::handlers::preparation::save_apparatus_settings)
                .patch(crate::http::handlers::preparation::patch_apparatus_settings),
        )
        .route("/v1/mobile/preparation/rezka-sequence", get(crate::http::handlers::preparation::rezka_sequence)
            .post(crate::http::handlers::preparation::move_rezka_sequence))
        .route("/v1/mobile/preparation/rezka-plan", axum::routing::post(crate::http::handlers::raw_material_split::rezka_plan))
        .route("/v1/mobile/preparation/rezka-machines", get(crate::http::handlers::preparation::rezka_machines))
        .route(
            "/v1/mobile/preparation/rezka-layout",
            get(crate::http::handlers::preparation::legacy_rezka_layout)
                .put(crate::http::handlers::preparation::confirm_legacy_rezka_layout),
        )
        .route(
            "/v1/mobile/preparation/workers",
            get(crate::http::handlers::preparation::workers)
                .post(crate::http::handlers::preparation::create_worker),
        )
        .route(
            "/v1/mobile/preparation/workers/{worker_id}",
            axum::routing::patch(crate::http::handlers::preparation::update_worker),
        )
        .route(
            "/v1/mobile/preparation/workers/{worker_id}/login",
            get(crate::http::handlers::preparation::worker_login_profile)
                .patch(crate::http::handlers::preparation::change_worker_login),
        )
        .route(
            "/v1/mobile/preparation/workers/{worker_id}/apparatus",
            axum::routing::patch(crate::http::handlers::preparation::set_worker_apparatus),
        )
        .route("/v1/mobile/preparation/worker-apparatus", get(crate::http::handlers::preparation::worker_apparatus))
        .route("/v1/mobile/preparation/history", get(crate::http::handlers::preparation::history))
        .route("/v1/mobile/preparation/material-stock", get(crate::http::handlers::preparation::material_stock))
        .route("/v1/mobile/preparation/production/orders", get(crate::http::handlers::preparation::production_orders))
        .route("/v1/mobile/preparation/production/order", get(crate::http::handlers::preparation::production_order))
        .route("/v1/mobile/preparation/production/order/note", axum::routing::patch(crate::http::handlers::preparation::update_production_note))
        .route("/v1/mobile/preparation/production/batch", get(crate::http::handlers::preparation::production_batch))
        .route("/v1/mobile/preparation/production/batches", get(crate::http::handlers::preparation::production_batches))
        .route("/v1/mobile/preparation/production/rolls", get(crate::http::handlers::preparation::production_rolls))
        .route("/v1/mobile/preparation/production/paddon-options", post(crate::http::handlers::preparation::production_paddon_options))
        .route("/v1/mobile/preparation/production/paddon-attach", post(crate::http::handlers::preparation::attach_prepared_rolls))
        .route("/v1/mobile/preparation/production/sync", post(crate::http::handlers::preparation::sync_production_journal))
        .route("/v1/mobile/preparation/production/notes", axum::routing::patch(crate::http::handlers::preparation::update_output_notes))
        .route("/v1/mobile/preparation/production/notes/scan", get(crate::http::handlers::preparation::scanned_roll_notes))
        .route("/v1/mobile/preparation/orders", get(crate::http::handlers::preparation::order_list))
        .route("/v1/mobile/preparation/opening-wip", get(crate::http::handlers::preparation::opening_wip::page)
            .post(crate::http::handlers::preparation::opening_wip::receive))
        .route("/v1/mobile/preparation/opening-wip/live", get(crate::http::handlers::preparation::opening_wip::live))
        .route("/v1/mobile/preparation/opening-wip/cancel", post(crate::http::handlers::preparation::opening_wip::cancel))
        .route("/v1/mobile/preparation/opening-wip/label", post(crate::http::handlers::preparation::opening_wip::label))
        .route("/v1/mobile/preparation/cutting/submit", post(crate::http::handlers::preparation::submit_cutting_job))
        .route("/v1/mobile/preparation/cutting/queue", get(crate::http::handlers::preparation::cutting_queue))
        .route("/v1/mobile/preparation/cutting/history", get(crate::http::handlers::preparation::cutting_history))
        .route("/v1/mobile/preparation/cutting/daily", get(crate::http::handlers::preparation::cutting_daily))
        .route("/v1/mobile/preparation/cutting/queue/{id}/action", post(crate::http::handlers::preparation::apply_cutting_action))
        .route("/v1/mobile/preparation/cutting/queue/{id}/label", post(crate::http::handlers::preparation::cutting_roll_label))
        .route("/v1/mobile/preparation/cutting/live", get(crate::http::handlers::preparation::cutting_live))
        .route("/v1/mobile/preparation/cutting/work-map/{id}/seriyo", post(crate::http::handlers::preparation::replace_cutting_seriyo))
        .route("/v1/mobile/preparation/cutting/work-map/{id}/control", post(crate::http::handlers::preparation::control_cutting_job))
        .route("/v1/mobile/preparation/cutting/work-map", get(crate::http::handlers::preparation::cutting_work_map))
        .route("/v1/mobile/preparation/cutting/work-map/sequence", post(crate::http::handlers::preparation::move_cutting_sequence))
        .route("/v1/mobile/preparation/cutting/work-map/completed", get(crate::http::handlers::preparation::completed_cutting_work))
        .route("/v1/mobile/preparation/cutting/work-map/{id}/edit", get(crate::http::handlers::preparation::cutting_edit_source).put(crate::http::handlers::preparation::edit_cutting_plan).patch(crate::http::handlers::preparation::set_legacy_cutting_warehouse))
        .route("/v1/mobile/preparation/orders/unmark-cut", post(crate::http::handlers::preparation::unmark_cut))
        .route("/v1/mobile/preparation/orders/mark-cut", post(crate::http::handlers::preparation::mark_cut))
        .route("/v1/mobile/preparation/orders/live", get(crate::http::handlers::preparation::order_list_live))
        .route("/v1/mobile/preparation/orders/{order_id}", get(crate::http::handlers::preparation::order_detail))
        .route("/v1/mobile/preparation/formula-orders", get(crate::http::handlers::preparation::formula_orders))
        .route("/v1/mobile/preparation/formula-catalog", get(crate::http::handlers::preparation::formula_catalog))
        .route("/v1/mobile/preparation/formulas/live", get(crate::http::handlers::preparation::formula_library_live))
        .route("/v1/mobile/preparation/formula-sets", get(crate::http::handlers::preparation::formula_sets)
            .patch(crate::http::handlers::preparation::rename_formula_set))
        .route("/v1/mobile/preparation/formula-variants", get(crate::http::handlers::preparation::formula_variants)
            .post(crate::http::handlers::preparation::formula_variant_create)
            .patch(crate::http::handlers::preparation::formula_variant_rename)
            .delete(crate::http::handlers::preparation::formula_variant_delete))
        .route("/v1/mobile/preparation/formula-variants/materials", axum::routing::patch(crate::http::handlers::preparation::formula_variant_materials_update))
        .route("/v1/mobile/preparation/formula-variants/additives", axum::routing::patch(crate::http::handlers::preparation::formula_variant_additives_update))
        .route("/v1/mobile/preparation/formula-variants/reuse", axum::routing::post(crate::http::handlers::preparation::formula_variant_reuse))
        .route("/v1/mobile/preparation/formula-variants/order", axum::routing::delete(crate::http::handlers::preparation::formula_variant_remove_from_order)
            .post(crate::http::handlers::preparation::formula_variant_select))
        .route("/v1/mobile/preparation/formulas/saved", get(crate::http::handlers::preparation::saved_formula_show)
            .patch(crate::http::handlers::preparation::saved_formula_update)
            .delete(crate::http::handlers::preparation::saved_formula_delete))
        .route("/v1/mobile/preparation/formulas/shares", axum::routing::patch(crate::http::handlers::preparation::formula_shares_update))
        .route("/v1/mobile/preparation/formulas/saved/shares", axum::routing::patch(crate::http::handlers::preparation::saved_formula_shares_update))
        .route("/v1/mobile/preparation/materials", axum::routing::post(crate::http::handlers::preparation::material)
            .get(crate::http::handlers::preparation::list_materials)
            .patch(crate::http::handlers::preparation::rename_material)
            .delete(crate::http::handlers::preparation::delete_material))
        .route("/v1/mobile/preparation/materials/warehouses", get(crate::http::handlers::preparation::material_warehouse_options)
            .patch(crate::http::handlers::preparation::update_material_warehouses))
        .route("/v1/mobile/preparation/warehouses", axum::routing::post(crate::http::handlers::preparation::create_warehouse)
            .patch(crate::http::handlers::preparation::rename_warehouse)
            .delete(crate::http::handlers::preparation::delete_warehouse))
        .route("/v1/mobile/preparation/receipts", axum::routing::post(crate::http::handlers::preparation::receipt))
        .route(
            "/v1/mobile/preparation/transfers/{transfer_id}/accept",
            axum::routing::post(crate::http::handlers::preparation::accept_received_transfer),
        )
        .route("/v1/mobile/preparation/receipt-reversals", axum::routing::post(crate::http::handlers::preparation::receipt_reversal))
        .route("/v1/mobile/preparation/consumptions", axum::routing::post(crate::http::handlers::preparation::consumption))
        .route(
            "/v1/mobile/preparation/formulas",
            axum::routing::get(crate::http::handlers::preparation::formula_show)
                .post(crate::http::handlers::preparation::formula_upsert)
                .delete(crate::http::handlers::preparation::formula_delete),
        )
        .route(
            "/v1/mobile/preparation/order-materials",
            get(crate::http::handlers::preparation::order_materials),
        )
        .route(
            "/v1/mobile/admin/preparation/responsibilities",
            axum::routing::get(crate::http::handlers::preparation::responsibilities_list),
        )
        .route(
            "/v1/mobile/app-update/android",
            get(app_update::android_metadata),
        )
        .route(
            "/v1/mobile/app-update/android/live",
            get(app_update::android_live),
        )
        .route(
            "/v1/mobile/app-update/android/apk/{file_name}",
            get(app_update::android_apk),
        )
        .route("/v1/mobile/auth/login", any(auth::login))
        .route("/v1/mobile/auth/google", post(auth::google::login))
        .route("/v1/mobile/profile/credentials", axum::routing::put(auth::credentials::change))
        .route("/v1/mobile/profile/google", get(auth::google::status).put(auth::google::change))
        .route("/v1/telegram/start", any(telegram::start))
        .route("/v1/mobile/auth/devices", get(auth::devices::manage).post(auth::devices::manage))
        .route("/v1/mobile/auth/logout", any(auth::logout))
        .route("/v1/mobile/me", any(auth::me))
        .route(
            "/v1/mobile/server/handshake",
            get(server::mobile_server_handshake),
        )
        .route(
            "/v1/mobile/returned-paint/requests",
            any(returned_paint::requests),
        )
        .route(
            "/v1/mobile/returned-paint/requests/complete",
            any(returned_paint::complete_request),
        )
        .route(
            "/v1/mobile/returned-paint/images",
            any(returned_paint::images).layer(DefaultBodyLimit::max(6 * 1024 * 1024)),
        )
        .route(
            "/v1/mobile/returned-paint/images/view",
            any(returned_paint::image_view),
        )
        .route("/v1/mobile/iroh-ticket", any(iroh_discovery::ticket))
        .route("/v1/mobile/calculate", any(calculate::calculate_route))
        .route("/v1/mobile/calculate/print-side", post(calculate::print_side_preference))
        .route(
            "/v1/mobile/calculate/orders",
            any(calculate::calculate_orders_route),
        )
        .route(
            "/v1/mobile/calculate/orders/delete",
            any(calculate::calculate_order_delete_route),
        )
        .route(
            "/v1/mobile/calculate/orders/image",
            any(calculate::calculate_order_image_upload_route),
        )
        .route(
            "/v1/mobile/calculate/orders/image/view",
            any(calculate::calculate_order_image_view_route),
        )
        .route("/v1/mobile/profile", any(profile::profile))
        .route("/v1/mobile/profile/avatar", any(profile::avatar_upload))
        .route("/v1/mobile/profile/avatar/view", any(profile::avatar_view))
        .route("/v1/mobile/push/token", any(push::token))
        .route("/v1/mobile/chat/directory", any(chat::directory))
        .route("/v1/mobile/chat/conversations", any(chat::conversations))
        .route("/v1/mobile/chat/conversations/dm", any(chat::create_dm))
        .route(
            "/v1/mobile/chat/conversations/{conversation_id}/messages",
            any(chat::conversation_messages),
        )
        .route(
            "/v1/mobile/chat/conversations/{conversation_id}/media/uploads",
            any(chat::media_uploads),
        )
        .route(
            "/v1/mobile/chat/conversations/{conversation_id}/media/uploads/{upload_id}",
            any(chat::media_upload),
        )
        .route(
            "/v1/mobile/chat/conversations/{conversation_id}/media/uploads/{upload_id}/content",
            any(chat::media_upload_content)
                .layer(DefaultBodyLimit::max(MAX_CHAT_IMAGE_SIZE_BYTES as usize)),
        )
        .route(
            "/v1/mobile/chat/conversations/{conversation_id}/media/uploads/{upload_id}/chunks/{chunk_index}",
            any(chat::media_upload_chunk)
                .layer(DefaultBodyLimit::max(MAX_CHAT_MEDIA_CHUNK_SIZE_BYTES as usize)),
        )
        .route(
            "/v1/mobile/chat/conversations/{conversation_id}/media/uploads/{upload_id}/complete",
            any(chat::media_upload_complete),
        )
        .route(
            "/v1/mobile/chat/media/{media_id}/playback-ticket",
            any(chat::media_playback_ticket),
        )
        .route(
            "/v1/mobile/chat/media/{media_id}/{variant}",
            any(chat::media_access),
        )
        .route(
            "/v1/mobile/chat/conversations/{conversation_id}/read",
            any(chat::mark_read),
        )
        .route(
            "/v1/mobile/chat/conversations/{conversation_id}/delivered",
            any(chat::mark_delivered),
        )
        .route("/v1/mobile/chat/sync", any(chat::sync))
        .route("/v1/mobile/chat/socket-ticket", any(chat::socket_ticket))
        .route("/v1/mobile/chat/device-token", any(chat::device_token))
        .route("/v1/mobile/chat/live", any(chat::live))
        .route("/v1/mobile/gscale/items", any(gscale::items))
        .route("/v1/mobile/gscale/material-tasks", any(gscale::material_tasks))
        .route(
            "/v1/mobile/gscale/material-receipt/print",
            any(gscale::material_receipt_print),
        )
        .route(
            "/v1/mobile/gscale/material-receipt/simple",
            axum::routing::post(crate::http::handlers::preparation::gscale_simple_receipt),
        )
        .route("/v1/mobile/rps/batch/start", any(rps_batch::start))
        .route("/v1/mobile/rps/batch/state", any(rps_batch::state))
        .route("/v1/mobile/rps/batch/update", any(rps_batch::update))
        .route("/v1/mobile/rps/batch/history", any(rps_batch::history))
        .route("/v1/mobile/rps/batch/stop", any(rps_batch::stop))
        .route("/v1/mobile/rps/batch/print", any(rps_batch::print))
        .route(
            "/v1/mobile/rps/batch/client-print/prepare",
            any(rps_batch::client_print_prepare),
        )
        .route(
            "/v1/mobile/rps/batch/client-print/confirm",
            any(rps_batch::client_print_confirm),
        )
        .route("/v1/mobile/qolip/blocks", any(qolip::blocks))
        .route("/v1/mobile/qolip/samples/products", get(qolip::samples::products))
        .route("/v1/mobile/qolip/samples", get(qolip::samples::history).post(qolip::samples::create))
        .route("/v1/mobile/qolip/samples/lookup", get(qolip::samples::lookup))
        .route("/v1/mobile/qolip/products", any(qolip::products))
        .route("/v1/mobile/qolip/products/page", get(qolip::catalog_page))
        .route("/v1/mobile/qolip/products/detail", get(qolip::catalog_detail))
        .route("/v1/mobile/qolip/products/cover", get(qolip::catalog_cover_image))
        .route(
            "/v1/mobile/qolip/products/information",
            get(qolip::product_information)
                .put(qolip::save_product_information)
                .layer(DefaultBodyLimit::max(qolip::MAX_PRODUCT_INFORMATION_BODY)),
        )
        .route(
            "/v1/mobile/qolip/products/information/attachment",
            get(qolip::product_attachment),
        )
        .route("/v1/mobile/qolip/order-products", any(qolip::order_products))
        .route("/v1/mobile/qolip/product-specs", any(qolip::product_specs))
        .route("/v1/mobile/qolip/shared-sets", any(qolip::shared_sets))
        .route("/v1/mobile/qolip/paddons", any(qolip::paddons))
        .route(
            "/v1/mobile/qolip/paddons/information",
            get(qolip::paddon_information)
                .put(qolip::save_paddon_information)
                .layer(DefaultBodyLimit::max(qolip::MAX_PRODUCT_INFORMATION_BODY)),
        )
        .route(
            "/v1/mobile/qolip/paddons/information/attachment",
            get(qolip::paddon_attachment),
        )
        .route(
            "/v1/mobile/qolip/archive/paddons/information",
            get(qolip::archive_paddon_information)
                .put(qolip::save_archive_paddon_information)
                .layer(DefaultBodyLimit::max(qolip::MAX_PRODUCT_INFORMATION_BODY)),
        )
        .route(
            "/v1/mobile/qolip/archive/paddons/information/attachment",
            get(qolip::archive_paddon_attachment),
        )
        .route("/v1/mobile/qolip/paddons/detail", any(qolip::paddon_detail))
        .route("/v1/mobile/qolip/paddons/molds", any(qolip::paddon_molds))
        .route("/v1/mobile/qolip/paddons/action", any(qolip::paddon_action))
        .route("/v1/mobile/qolip/paddons/qr/print", any(qolip::paddon_qr_print))
        .route("/v1/mobile/qolip/archive", any(qolip::archive))
        .route("/v1/mobile/qolip/storage/revision", get(qolip::storage_revision))
        .route("/v1/mobile/qolip/archive/action", any(qolip::archive_action))
        .route("/v1/mobile/qolip/reworks", any(qolip::reworks))
        .route("/v1/mobile/qolip/reworks/send", any(qolip::send_reworks))
        .route("/v1/mobile/qolip/reworks/return", any(qolip::return_reworks))
        .route("/v1/mobile/qolip/mileage", any(qolip::mileage))
        .route("/v1/mobile/qolip/sets", any(qolip::sets))
        .route("/v1/mobile/qolip/sets/create", any(qolip::create_set))
        .route("/v1/mobile/qolip/sets/rename", any(qolip::rename_set))
        .route("/v1/mobile/qolip/product-molds", any(qolip::product_molds))
        .route("/v1/mobile/qolip/product-transfer", any(qolip::product_transfer))
        .route(
            "/v1/mobile/qolip/product-specs/batch",
            any(qolip::product_specs_batch),
        )
        .route("/v1/mobile/qolip/locations", any(qolip::locations))
        .route("/v1/mobile/qolip/locations/move", any(qolip::location_move))
        .route(
            "/v1/mobile/qolip/locations/move-batch",
            any(qolip::location_move_batch),
        )
        .route("/v1/mobile/qolip/scan", any(qolip::scan))
        .route("/v1/mobile/qolip/cell-qr", any(qolip::cell_qr))
        .route("/v1/mobile/qolip/cell-qr/print", any(qolip::cell_qr_print))
        .route("/v1/mobile/qolip/code-qr/print", any(qolip::code_qr_print))
        .route("/v1/mobile/qolip/workers", any(qolip::workers))
        .route("/v1/mobile/qolip/checkouts", any(qolip::checkouts))
        .route(
            "/v1/mobile/qolip/checkouts/return-preview",
            get(qolip::checkout_return_preview),
        )
        .route(
            "/v1/mobile/qolip/checkouts/return",
            any(qolip::checkout_return),
        )
        .route("/v1/mobile/rezka/source", any(rezka::source))
        .route("/v1/mobile/rezka/split", any(rezka::split))
        .route(
            "/v1/mobile/rezka/split/client-print/prepare",
            any(rezka::split_client_prepare),
        )
        .route(
            "/v1/mobile/rezka/split/client-print/confirm",
            any(rezka::split_client_confirm),
        )
        .route("/v1/mobile/stock-entry/lookup", any(stock_entry::lookup))
        .route("/v1/mobile/customer/summary", any(customer::summary))
        .route("/v1/mobile/customer/history", any(customer::history))
        .route(
            "/v1/mobile/customer/status-details",
            any(customer::status_details),
        )
        .route("/v1/mobile/customer/detail", any(customer::detail))
        .route("/v1/mobile/customer/respond", any(customer::respond))
        .route(
            "/v1/mobile/notifications/detail",
            any(notifications::detail),
        )
        .route(
            "/v1/mobile/notifications/comments",
            any(notifications::comment),
        )
        .route(
            "/v1/mobile/supplier/dispatch",
            any(supplier::create_dispatch),
        )
        .route("/v1/mobile/supplier/history", any(supplier::history))
        .route("/v1/mobile/supplier/items", any(supplier::items))
        .route(
            "/v1/mobile/supplier/status-breakdown",
            any(supplier::status_breakdown),
        )
        .route(
            "/v1/mobile/supplier/status-details",
            any(supplier::status_details),
        )
        .route("/v1/mobile/supplier/summary", any(supplier::summary))
        .route(
            "/v1/mobile/supplier/unannounced/respond",
            any(supplier::unannounced_respond),
        )
        .route("/v1/mobile/werka/archive", any(werka::archive))
        .route("/v1/mobile/werka/archive/pdf", any(werka::archive_pdf))
        .route(
            "/v1/mobile/werka/ai-search-suggestion",
            any(werka::ai_search_suggestion),
        )
        .route("/v1/mobile/werka/confirm", any(werka::confirm))
        .route(
            "/v1/mobile/werka/customer-issue/create",
            any(werka::customer_issue_create),
        )
        .route(
            "/v1/mobile/werka/customer-issue/batch-create",
            any(werka::customer_issue_batch_create),
        )
        .route(
            "/v1/mobile/werka/unannounced/create",
            any(werka::unannounced_create),
        )
        .route("/v1/mobile/werka/history", any(werka::history))
        .route("/v1/mobile/werka/notifications", any(werka::history))
        .route("/v1/mobile/werka/pending", any(werka::pending))
        .route(
            "/v1/mobile/werka/status-breakdown",
            any(werka::status_breakdown),
        )
        .route(
            "/v1/mobile/werka/status-details",
            any(werka::status_details),
        )
        .route("/v1/mobile/werka/summary", any(werka::summary))
        .route(
            "/v1/mobile/werka/customer-item-options",
            any(werka::customer_item_options),
        )
        .route(
            "/v1/mobile/werka/customer-items",
            any(werka::customer_items),
        )
        .route(
            "/v1/mobile/werka/supplier-items",
            any(werka::supplier_items),
        )
        .route("/v1/mobile/werka/customers", any(werka::customers))
        .route("/v1/mobile/werka/suppliers", any(werka::suppliers))
        .route("/v1/mobile/werka/home", any(werka::home))
}
