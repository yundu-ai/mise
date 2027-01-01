import unittest
from unittest.mock import patch

from session_check import require_visible_session


class SessionTest(unittest.TestCase):
    def test_inactive_or_locked_console_stops_sampling(self):
        for users in ([], [{'kCGSSessionOnConsoleKey': False}],
                      [{'kCGSSessionOnConsoleKey': True, 'CGSSessionScreenIsLocked': True}]):
            with patch('session_check.plistlib.loads', return_value={'IOConsoleUsers': users}), \
                    patch('session_check.sp.check_output', return_value=b''), self.assertRaises(SystemExit):
                require_visible_session()

    def test_inactive_users_do_not_affect_active_console(self):
        users = [{'kCGSSessionOnConsoleKey': False, 'CGSSessionScreenIsLocked': True},
                 {'kCGSSessionOnConsoleKey': True}]
        with patch('session_check.plistlib.loads', return_value={'IOConsoleUsers': users}), \
                patch('session_check.sp.check_output', return_value=b''):
            require_visible_session()

    def test_mac_stops_after_three_consecutive_unpresented_trials(self):
        from session_check import require_progress
        require_progress(0)
        require_progress(2)
        with self.assertRaises(SystemExit):
            require_progress(3)
