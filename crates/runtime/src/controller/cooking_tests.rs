use super::*;
use std::time::Duration;

#[test]
fn host_tick_only_charges_each_timer_since_its_own_start_or_resume() {
    let dir = tempfile::tempdir().unwrap();
    let (rt, _) = MiseRuntime::open_persistent(dir.path(), Default::default()).unwrap();
    assert!(rt.start_timer("Soup", 60, None, None).applied);
    let soup = rt.visible_timers()[0].id;
    assert!(rt.start_timer("Tea", 1, None, None).applied);
    let tea = rt
        .visible_timers()
        .into_iter()
        .find(|t| t.id != soup)
        .unwrap()
        .id;
    let now = std::time::SystemTime::now();
    let remaining = |id| {
        rt.visible_timers()
            .into_iter()
            .find(|t| t.id == id)
            .unwrap()
            .remaining_ms
    };
    {
        let mut starts = rt.timer_starts.lock().unwrap();
        assert!(starts.contains_key(&soup) && starts.contains_key(&tea));
        starts.insert(soup, now - Duration::from_secs(1));
        starts.insert(tea, now - Duration::from_millis(250));
    }
    assert!(rt.control_timer(tea, "resume", None).applied);
    assert!(rt.tick_host_at(1000, now));
    assert_eq!(remaining(soup), 59_000);
    assert_eq!(remaining(tea), 750);
    assert!(rt.control_timer(tea, "pause", None).applied);
    assert!(rt.tick_host_at(30_000, now));
    assert_eq!(remaining(tea), 750);
    assert!(rt.control_timer(tea, "resume", None).applied);
    let resumed = rt.timer_starts.lock().unwrap()[&tea];
    assert!(rt.tick_host_at(1000, resumed + Duration::from_millis(100)));
    assert_eq!(remaining(tea), 650);
    assert!(rt.tick_host_at(1000, resumed + Duration::from_millis(1100)));
    assert_eq!(remaining(tea), 0);
    assert_eq!(remaining(soup), 27_000);
}
