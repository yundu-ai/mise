use mise_core::{CookingTimerId, MiseError, PlatformCapabilities, ScheduledNotification};
use mise_runtime::{MiseRuntime, RecipeExport};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Files(Vec<(String, String)>);
struct Recorder(Arc<Mutex<Files>>);
impl PlatformCapabilities for Recorder {
    fn set_screen_keep_awake(&mut self, _: bool) {}
    fn schedule_timer_notification(&mut self, _: ScheduledNotification) -> Result<(), MiseError> {
        Ok(())
    }
    fn cancel_timer_notification(&mut self, _: CookingTimerId) {}
    fn export_recipe(&mut self, format: &str, data: &str) -> bool {
        self.0
            .lock()
            .unwrap()
            .0
            .push((format.to_owned(), data.to_owned()));
        true
    }
}

#[test]
fn export_only_selected_recipe_offline_and_reject_missing_identity() {
    let dir = tempfile::tempdir().unwrap();
    let (rt, _) = MiseRuntime::open_persistent(dir.path(), Default::default()).unwrap();
    let recipes = rt.snapshot().recipes;
    let r = &recipes[1];
    let files = Arc::new(Mutex::new(Files::default()));
    assert!(!rt.export_recipe(r.id, RecipeExport::Markdown));
    rt.install_capabilities(Box::new(Recorder(files.clone())));
    for format in [
        RecipeExport::Bundle,
        RecipeExport::Markdown,
        RecipeExport::Contract,
    ] {
        assert!(!rt.export_recipe(mise_core::RecipeId::new(), format));
        assert!(rt.export_recipe(r.id, format));
    }
    let guard = files.lock().unwrap();
    let files = &guard.0;
    assert_eq!(files.len(), 3);
    assert_eq!(files[0].0, "mise");
    assert!(files[0].1.starts_with("UEsDB"));
    assert_eq!(files[1].0, "md");
    assert_eq!(files[1].1, mise_store::export_recipe_markdown(r));
    assert_eq!(files[2].0, "jsonld");
    let doc: serde_json::Value = serde_json::from_str(&files[2].1).unwrap();
    assert_eq!(doc["name"], r.title);
    assert!(mise_core::validate_schema_org_recipe(&doc).valid);
    assert_eq!(rt.snapshot().recipes, recipes);
}

#[test]
fn background_export_reports_missing_recipe_without_delivering_partial_data() {
    struct Failure(std::sync::mpsc::Sender<std::thread::ThreadId>);
    impl PlatformCapabilities for Failure {
        fn set_screen_keep_awake(&mut self, _: bool) {}
        fn schedule_timer_notification(
            &mut self,
            _: ScheduledNotification,
        ) -> Result<(), MiseError> {
            Ok(())
        }
        fn cancel_timer_notification(&mut self, _: CookingTimerId) {}
        fn recipe_export_failed(&mut self) {
            self.0.send(std::thread::current().id()).unwrap();
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let (rt, _) = MiseRuntime::open_persistent(dir.path(), Default::default()).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    rt.install_capabilities(Box::new(Failure(tx)));
    assert!(rt.request_recipe_export(mise_core::RecipeId::new(), RecipeExport::Bundle));
    let thread = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    assert_ne!(thread, std::thread::current().id());
}
