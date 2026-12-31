use ironside_core::agent::{ActionError, ActionRequest, Actor, DispatchOutcome};
use ironside_kernel::AgentKernel;
use mise_kernel::{MiseKernelApp, mise_default_kernel_config};
use serde_json::json;

#[test]
fn only_system_can_commit_cloud_and_account_changes_are_rejected() {
    let mut kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap();
    let mut commit = |actor, account: &str| {
        matches!(
            kernel.dispatch(ActionRequest::new(
                actor,
                "mise.commit_cloud",
                json!({"ops":[], "account":account, "maxSeq":0})
            )),
            Ok(DispatchOutcome::Applied(_))
        )
    };
    assert!(!commit(Actor::human("cook"), "wrong"));
    assert!(commit(Actor::system("sync"), "first"));
    assert!(!commit(Actor::system("sync"), "second"));
    assert!(commit(Actor::system("sync"), "first"));
}

#[test]
fn hosting_without_a_bound_listener_never_records_a_transfer() {
    let mut kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap();
    let result = kernel.dispatch(ActionRequest::new(
        Actor::system("sync"),
        "mise.host_qr_sync_session",
        json!({}),
    ));
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("no active QR listener")
    );
    assert!(
        kernel
            .app()
            .store()
            .get_app_meta("last_qr_success_ms")
            .unwrap()
            .is_none()
    );
}

#[test]
fn user_cannot_impersonate_transport_receipts() {
    let mut kernel = AgentKernel::mount_with_config(
        MiseKernelApp::open_in_memory().unwrap(),
        mise_default_kernel_config(),
    )
    .unwrap();
    for (action, params) in [
        (
            "mise.commit_cloud",
            json!({"account":"first","maxSeq":0,"ops":[]}),
        ),
        ("mise.apply_remote_ops", json!({"ops":[]})),
        ("mise.ack_outbox", json!({"maxSeq":0})),
        ("mise.host_qr_sync_session", json!({})),
    ] {
        let result = kernel.dispatch(ActionRequest::new(Actor::human("cook"), action, params));
        assert!(
            matches!(result, Err(ActionError::PermissionDenied { .. })),
            "{action}: {result:?}"
        );
    }
}
