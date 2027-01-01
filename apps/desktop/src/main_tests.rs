use super::*;

#[test]
fn idle_discards_partial_tick_and_queued_wakeups_cannot_charge_the_next_timer() {
    let ticker = TickerControl::new();
    let start = Instant::now();
    ticker.set_mode(TICK_TIMER_1HZ, start);
    assert_eq!(ticker.elapsed(start + Duration::from_millis(750)), None);
    ticker.set_mode(TICK_IDLE, start + Duration::from_millis(750));
    assert_eq!(ticker.elapsed(start + Duration::from_secs(3)), None);

    let resumed = start + Duration::from_secs(10);
    ticker.set_mode(TICK_TIMER_1HZ, resumed);
    assert_eq!(ticker.elapsed(resumed + Duration::from_millis(250)), None);
    ticker.set_mode(TICK_TIMER_1HZ, resumed + Duration::from_millis(500));
    assert_eq!(ticker.elapsed(resumed + Duration::from_secs(1)), Some(1000));
    assert_eq!(
        ticker.elapsed(resumed + Duration::from_millis(2420)),
        Some(1420)
    );
}
