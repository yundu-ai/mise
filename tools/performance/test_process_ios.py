import io
import json
import subprocess
import unittest
from contextlib import redirect_stderr
from unittest.mock import patch

from process_ios import capture
from test_report import _make_row


class ProcessCaptureTest(unittest.TestCase):
    def setUp(self):
        self.calls = []
        self.output = io.StringIO()
        self.rows = []
        self.secret = 'private-identifier'
        self.digest = '1' * 64

    def launch(self, cmd, **kwargs):
        self.assertIn('--terminate-existing', cmd)
        self.assertIn('--console', cmd)
        self.assertEqual(cmd[cmd.index('--device') + 1], self.secret)
        pos = cmd.index('--process-run')
        session, stage, n, run = cmd[pos + 1:pos + 5]
        self.calls.append((session, stage, int(n), int(run)))
        if stage == 'measure':
            meta = dict(model='iPhone', system='iOS', max_hz=120, profile='release',
                        git='rev', harness='ios-process-metal-present-callback', platform='ios',
                        sha256=self.digest, cold_origin='kernel-process-start', device_id=self.secret)
            row = self.rows.pop(0)
            if not row:
                raise subprocess.TimeoutExpired(cmd, 20)
            text = f'MISE_PERF_LAYOUT_RETRY\nMISE_PERF_REASON cold_timeout active=true state=2 acquired=3 callbacks=3 zero=3\nMISE_PROCESS_META {json.dumps(meta)}\nMISE_PROCESS_ROW {json.dumps(row)}'
        else:
            text = {'seed': 'MISE_PROCESS_READY', 'finish': 'MISE_PROCESS_DONE'}[stage]
        return subprocess.CompletedProcess(cmd, 0, self.secret + '\n' + text + '\n')

    def collect(self, trials):
        with patch('process_ios.sp.run', side_effect=self.launch), redirect_stderr(io.StringIO()):
            ok = capture(self.secret, self.output, trials, 'rev', '1' * 64)
        data = self.output.getvalue()
        self.assertNotIn(self.secret, data)
        self.assertEqual(self.calls[0][1:], ('seed', 0, 0))
        self.assertEqual(self.calls[-1][1:], ('finish', 0, 0))
        self.assertEqual(len({c[0] for c in self.calls}), 1)
        self.assertEqual(self.calls[0][0].upper(), self.calls[0][0])
        return ok, [json.loads(line) for line in data.splitlines()]

    def test_one_session_independent_launch_per_trial(self):
        self.rows = [dict(_make_row(n), pid=n, launch_id=str(n)) for n in (3000, 340, 4)]
        ok, trace = self.collect(1)
        self.assertTrue(ok)
        self.assertEqual([r['n'] for r in trace[1:]], [3000, 340, 4])
        self.assertEqual(trace[0]['model'], 'iPhone')

    def test_timeout_before_metadata_and_duplicate_launch_stop_after_three_failures(self):
        self.rows = [None, dict(_make_row(3000, 1), pid=1, launch_id='a'),
                     dict(_make_row(3000, 2), pid=2, launch_id='a'),
                     dict(_make_row(3000, 3), pid=1, launch_id='b'), None]
        ok, trace = self.collect(10)
        self.assertFalse(ok)
        self.assertEqual(len(self.calls), 7)
        self.assertEqual([r['run'] for r in trace[1:] if 'failure' in r], [0, 2, 3, 4])

    def test_partial_trial_retains_frames_and_stops_on_consecutive_failures(self):
        self.rows = [dict(_make_row(3000, i), pid=i + 1, launch_id=str(i), failure='cold')
                     for i in range(3)]
        ok, trace = self.collect(30)
        self.assertFalse(ok)
        self.assertEqual(trace[-1]['failure'], 'cold')
        self.assertTrue(trace[-1]['frames'])

    def test_preserves_cold_timeout_diagnostic_without_device_console(self):
        self.rows = [dict(n=3000, run=i, pid=i + 1, launch_id=str(i), failure='incomplete trial')
                     for i in range(3)]
        ok, trace = self.collect(30)
        self.assertFalse(ok)
        self.assertEqual(trace[1]['failure'], 'cold_timeout')
        self.assertEqual(trace[1]['layout_retries'], 1)
        self.assertEqual(trace[1]['cold_probe']['zero'], 3)

    def test_wrong_installed_binary_cannot_be_counted(self):
        self.digest = '2' * 64
        self.rows = [dict(_make_row(3000, i), pid=i + 1, launch_id=str(i)) for i in range(3)]
        ok, trace = self.collect(30)
        self.assertFalse(ok)
        self.assertEqual([r['failure'] for r in trace[1:]], ['binary_mismatch'] * 3)
