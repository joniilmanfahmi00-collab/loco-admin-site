//! CLI generator task: renders an admin resource module through
//! `cargo loco task admin:generate` semantics.

use loco_admin_spike::app::App;
use loco_rs::{boot::run_task, task, testing::prelude::*};
use serial_test::serial;

#[tokio::test]
#[serial]
async fn admin_generate_writes_a_resource_module() {
    let boot = boot_test::<App>().await.unwrap();
    let path = std::env::temp_dir().join(format!(
        "loco-admin-task-{}-{}.rs",
        std::process::id(),
        "generate"
    ));
    let _ = std::fs::remove_file(&path);

    let vars = task::Vars::from_cli_args(vec![
        ("kind".to_string(), "resource".to_string()),
        ("slug".to_string(), "posts".to_string()),
        ("label".to_string(), "Posts".to_string()),
        ("model".to_string(), "posts".to_string()),
        (
            "columns".to_string(),
            "title:text,published:boolean".to_string(),
        ),
        ("out".to_string(), path.display().to_string()),
    ]);
    run_task::<App>(
        &boot.app_context,
        Some(&"admin:generate".to_string()),
        &vars,
    )
    .await
    .expect("generator task must run");

    let content = std::fs::read_to_string(&path).expect("generated file must exist");
    assert!(
        content.contains("SeaOrmResource<posts::Entity>"),
        "got: {content}"
    );
    assert!(
        content.contains("FormField::text(posts::Column::Title, \"Title\")"),
        "got: {content}"
    );
    assert!(
        content.contains(".search(vec![posts::Column::Title])"),
        "got: {content}"
    );
    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
#[serial]
async fn admin_generate_refuses_unknown_kinds() {
    let boot = boot_test::<App>().await.unwrap();
    let vars = task::Vars::from_cli_args(vec![
        ("kind".to_string(), "nope".to_string()),
        ("slug".to_string(), "x".to_string()),
    ]);
    let err = run_task::<App>(
        &boot.app_context,
        Some(&"admin:generate".to_string()),
        &vars,
    )
    .await
    .expect_err("unknown kind must fail");
    assert!(err.to_string().contains("unknown --kind"), "got: {err}");
}
