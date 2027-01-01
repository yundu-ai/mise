import io
import json
import unittest
from contextlib import redirect_stderr, redirect_stdout

from report import aggregate, metrics, summarize, validate_summary


def _make_row(n=4, run=0, hitch_gap=None, shop_ms=40.0):
    frames = [
        (0.1, 0.2, 100 * 2**20),
        (1.01, 1.02, 100 * 2**20),
        (1.02, 1.0 + shop_ms / 1000.0, 100 * 2**20),
        (2.02, 2.06, 100 * 2**20),
        (3.02, 3.06, 100 * 2**20),
        (6.02, 6.06, 100 * 2**20),
    ]
    # 58 smooth 60 Hz scroll frames inside [4.0, 5.0]
    t = 4.025
    for idx in range(58):
        step = hitch_gap if (hitch_gap is not None and idx == 20) else (1.0 / 60.0)
        if idx > 0:
            t += step
        if t <= 5.0:
            frames.append((t - 0.012, t, 100 * 2**20))
    return {
        'n': n,
        'run': run,
        'marks': dict(cold=0.0, shop=1.0, check=2.0, restore=3.0, scroll=4.0, end=5.0, input=6.0),
        'frames': frames,
        'receipts': [
            (at + 0.010, f'ACK {action} true')
            for at, action in [(1.0, 'shop'), (2.0, 'check'), (3.0, 'restore'), (6.0, 'input')]
        ]
        + [(4.0 + i / 60.0, 'ACK down true' if i % 6 < 3 else 'ACK up true') for i in range(60)],
        'acquisitions': [
            (1.01, 'cold'),
            (1.02, 'shop'),
            (2.02, 'check'),
            (3.02, 'restore'),
            (6.02, 'input'),
        ],
    }


class PresentationTest(unittest.TestCase):
    def test_ios_retry_before_first_success_has_no_run_number(self):
        retry = {'n': 4, 'attempt': 0, 'failure': 'cold_timeout'}
        tier = aggregate([retry, _make_row(n=4, run=0)])[4]
        self.assertEqual((tier['trials'], tier['incomplete']), (1, 1))

    def test_timeout_cannot_count_toward_complete_sample(self):
        tiers = aggregate([_make_row(), {'n': 4, 'run': 1, 'failure': 'cold'}])
        self.assertEqual(tiers[4]['trials'], 1)
        self.assertEqual(tiers[4]['incomplete'], 1)
        self.assertEqual(tiers[4]['stats']['shop']['p95'], metrics(_make_row())['shop'])

    def test_old_render_in_flight_does_not_count_as_new_feedback(self):
        row = _make_row(shop_ms=80.0)
        self.assertAlmostEqual(metrics(row)['shop'], 80.0)
        row['acquisitions'].remove((1.02, 'shop'))
        with self.assertRaises(ValueError):
            metrics(row)

    def test_hitch_normalizes_boundary_stalls_by_whole_gesture(self):
        for leading in (True, False):
            with self.subTest(leading=leading):
                row = _make_row()
                def dropped(t):
                    return 4 <= t <= 5 and ((t < 4.6) if leading else (t > 4.4))
                row['frames'] = [(a, 0 if dropped(t) else t, rss) for a, t, rss in row['frames']]
                result = metrics(row)
                self.assertGreater(result['hitch_ms_s'], 570.)
                self.assertLess(result['hitch_ms_s'], 610.)
                self.assertGreater(result['scroll_zero'], 30)
                self.assertGreater(result['scroll_head_ms' if leading else 'scroll_tail_ms'], 590.)

    def test_zero_duration_or_missing_ack_is_incomplete(self):
        short = _make_row(run=1)
        short['marks']['end'] = short['marks']['scroll']
        missing = _make_row(run=2)
        missing['receipts'].pop(0)
        tier = aggregate([_make_row(), short, missing])[4]
        self.assertEqual((tier['trials'], tier['incomplete']), (1, 2))

    def test_smooth_60hz_scroll_has_zero_hitch(self):
        row = _make_row()
        res = metrics(row)
        self.assertGreaterEqual(res['shown'], 55)
        self.assertAlmostEqual(res['hitch_ms_s'], 0.0, places=2)

    def test_presented_frames_without_effective_movement_do_not_count(self):
        row = _make_row(run=1)
        row['receipts'][4:] = [(at, msg.replace('true', 'false')) for at, msg in row['receipts'][4:]]
        with self.assertRaisesRegex(ValueError, 'no effective'):
            metrics(row)
        failure = {'n': 4, 'run': 2, 'failure': 'input'}
        tier = aggregate([_make_row(), row, failure])[4]
        self.assertEqual((tier['trials'], tier['incomplete']), (1, 2))
        self.assertEqual(failure['failure'], 'input')
        self.assertEqual(row['receipts'][-1][1], 'ACK up false')

    def test_invalid_touch_rejects_round_but_unchanged_touch_at_edge_is_allowed(self):
        row = _make_row()
        row['receipts'][4] = (4.0, 'ACK down false')
        self.assertEqual(metrics(row)['wheel_redraws'], 59)
        for result in ('-1', 'invalid', 'untrue'):
            with self.subTest(result=result):
                row['receipts'][4] = (4.0, f'ACK down {result}')
                tier = aggregate([row, _make_row()])[4]
                self.assertEqual((tier['trials'], tier['incomplete']), (1, 1))
                self.assertEqual(tier['stats']['wheel_redraws']['p50'], 60)

    def test_dropped_frame_during_scroll_exceeds_hitch_budget(self):
        row = _make_row(hitch_gap=1.0 / 30.0)
        res = metrics(row)
        self.assertGreater(res['hitch_ms_s'], 10.0)

    def test_validate_summary_enforces_trials_and_thresholds(self):
        meta = {'system': 'iOS 27.2.1', 'model': 'iPhone18,1', 'max_hz': 120}
        rows = [
            _make_row(n=n, run=run)
            for n in (4, 340, 3000)
            for run in range(30)
        ]
        tiers = aggregate(rows)
        self.assertEqual(validate_summary(meta, tiers), [])

        slow_rows = [
            _make_row(n=n, run=run, shop_ms=120.0 if n == 3000 else 40.0)
            for n in (4, 340, 3000)
            for run in range(30)
        ]
        errors = validate_summary(meta, aggregate(slow_rows))
        self.assertTrue(any('tier 3000 shop P95' in e for e in errors))

        incomplete = [r for r in rows if not (r['n'] == 340 and r['run'] == 29)]
        errors = validate_summary(meta, aggregate(incomplete))
        self.assertTrue(any('tier 340: only 29 trials' in e for e in errors))

    def test_successful_retries_do_not_hide_an_incomplete_trial(self):
        meta = {'system': 'macOS', 'model': 'Mac', 'max_hz': 120}
        rows = [_make_row(n=n, run=i) for n in (4, 340, 3000) for i in range(30)]
        rows.append({'n': 340, 'attempt': 0, 'failure': 'input'})
        errors = validate_summary(meta, aggregate(rows))
        self.assertTrue(any('tier 340' in e and 'incomplete' in e for e in errors))

    def test_missing_present_after_ack_is_incomplete_without_losing_other_runs(self):
        row = _make_row(run=1)
        row['frames'] = [(a, 0 if a >= 6 else t, rss) for a, t, rss in row['frames']]
        tier = aggregate([row, _make_row()])[4]
        self.assertEqual((tier['trials'], tier['incomplete']), (1, 1))

    def test_process_archive_requires_unique_launch_evidence_across_tiers(self):
        meta = dict(platform='ios', profile='release', system='iOS', model='iPhone', max_hz=120,
                    harness='ios-process-metal-present-callback', cold_origin='kernel-process-start', sha256='1' * 64)
        rows = [dict(_make_row(n, i), pid=n * 100 + i, launch_id=f'{n}-{i}')
                for n in (4, 340, 3000) for i in range(30)]
        def check():
            records = iter(json.dumps(row) for row in [meta, *rows])
            with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                summarize(records)
        check()
        for key in ('pid', 'launch_id'):
            previous = rows[-1].pop(key)
            with self.assertRaises(SystemExit):
                check()
            rows[-1][key] = rows[0][key]
            with self.assertRaises(SystemExit):
                check()
            rows[-1][key] = previous
        for key, invalid in [('cold_origin', 'remount'), ('harness', 'ios-metal-present-callback'),
                             ('profile', 'debug'), ('sha256', ''), ('platform', 'macos')]:
            previous = meta[key]
            meta[key] = invalid
            with self.assertRaises(SystemExit):
                check()
            meta[key] = previous

    def test_aggregate_skips_failed_retry_rows(self):
        rows = [_make_row(n=4, run=0), {'n': 4, 'run': 99, 'failure': 'shop', 'marks': {}}]
        tiers = aggregate(rows)
        self.assertEqual(tiers[4]['trials'], 1)


if __name__ == '__main__':
    unittest.main()
