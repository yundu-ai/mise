"""Guard macOS Metal measurements against a locked or inactive console."""
import os
import plistlib
import subprocess as sp


def require_visible_session():
    root = plistlib.loads(sp.check_output(['ioreg', '-a', '-n', 'Root', '-d1']))
    if isinstance(root, list):
        root = root[0] if root else {}
    users = root.get('IOConsoleUsers', [])
    if not any(user.get('kCGSSessionOnConsoleKey')
               and user.get('kCGSSessionUserID', os.getuid()) == os.getuid()
               and not user.get('CGSSessionScreenIsLocked') for user in users):
        raise SystemExit('Metal capture stopped: unlock the active Mac session before measuring.')


def require_progress(consecutive_failures):
    if consecutive_failures >= 3:
        raise SystemExit('Metal capture stopped after three consecutive incomplete trials.')
