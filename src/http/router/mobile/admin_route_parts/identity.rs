fn identity_routes() -> Router<AppState> {
    Router::new()
        .route("/v1/mobile/admin/app-update/settings", any(admin::app_update_settings))
        .route("/v1/mobile/admin/telegram/alert-settings", any(admin::telegram_alert_settings))
        .route("/v1/mobile/push-config", any(admin::push_client_config))
        .route("/v1/mobile/admin/push-config/mobile", any(admin::push_mobile_config))
        .route("/v1/mobile/admin/push-config", any(admin::push_config))
        .route("/v1/mobile/admin/push-config/check", any(admin::push_config_check))
        .route("/v1/mobile/admin/push-config/test", any(admin::push_config_test))
        .route("/v1/mobile/admin/settings", any(admin::settings))
        .route(
            "/v1/mobile/admin/telegram/settings",
            any(admin::telegram_settings),
        )
        .route(
            "/v1/mobile/admin/telegram/userbot-settings",
            any(admin::telegram_userbot_settings),
        )
        .route(
            "/v1/mobile/admin/telegram/invites",
            any(admin::telegram_invite),
        )
        .route("/v1/mobile/admin/capabilities", any(admin::capabilities))
        .route(
            "/v1/mobile/admin/telegram/qr-logins",
            any(admin::telegram_qr_start),
        )
        .route(
            "/v1/mobile/admin/telegram/qr-logins/{id}",
            any(admin::telegram_qr_login),
        )
        .route(
            "/v1/mobile/admin/telegram/users/{id}",
            any(admin::telegram_user),
        )
        .route("/v1/mobile/admin/roles", any(admin::roles))
        .route("/v1/mobile/admin/workers", any(admin::workers))
        .route(
            "/v1/mobile/admin/preparation-teams",
            get(crate::http::handlers::preparation::admin_preparation_teams),
        )
        .route(
            "/v1/mobile/admin/preparation-teams/{team_id}",
            axum::routing::put(crate::http::handlers::preparation::admin_replace_team_master),
        )
        .route(
            "/v1/mobile/admin/preparation-teams/workers/{worker_id}",
            axum::routing::put(crate::http::handlers::preparation::admin_assign_team_worker),
        )
        .route(
            "/v1/mobile/admin/workers/delete-check",
            any(admin::worker_delete_check),
        )
        .route("/v1/mobile/admin/system-users", any(admin::system_users))
        .route(
            "/v1/mobile/admin/system-users/detail",
            any(admin::system_user_detail),
        )
        .route(
            "/v1/mobile/admin/system-users/code/regenerate",
            any(admin::system_user_code_regenerate),
        )
        .route("/v1/mobile/admin/workers/detail", any(admin::worker_detail))
        .route(
            "/v1/mobile/admin/workers/profile-detail",
            any(admin::worker_profile_detail),
        )
        .route(
            "/v1/mobile/admin/workers/code/regenerate",
            any(admin::worker_code_regenerate),
        )
        .route("/v1/mobile/admin/worker-groups", any(admin::worker_groups))
}
