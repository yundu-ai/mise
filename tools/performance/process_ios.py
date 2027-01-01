"""Measure one fresh Mise iOS process per trial using the installed Release app.

python3 tools/performance/process_ios.py --device UDID --app MiseApp.app --out-file fresh.jsonl --trials 30
python3 tools/performance/report.py < fresh.jsonl
"""
import argparse
import hashlib
import json
import re
from pathlib import Path
import plistlib
import subprocess as sp
import sys
import uuid

from ios import BUNDLE_ID, ROOT
from report import REQUIRED_TIERS, metrics


def launch(device, session, stage, n, run, revision):
    cmd = ['xcrun', 'devicectl', 'device', 'process', 'launch', '--terminate-existing',
           '--console', '--device', device, BUNDLE_ID, '--', '--mise-perf-bench',
           '--process-run', session, stage, str(n), str(run), '--git', revision]
    try:
        proc = sp.run(cmd, stdout=sp.PIPE, stderr=sp.STDOUT, text=True, errors='replace',
                      timeout=180 if stage == 'seed' else 60)
        return proc.stdout.splitlines(), None if proc.returncode == 0 else 'launch_failed'
    except sp.TimeoutExpired as exc:
        raw = exc.stdout or b''
        text = raw.decode(errors='replace') if isinstance(raw, bytes) else raw
        return text.splitlines(), 'launch_timeout'


def payload(lines, tag):
    matches = [line[len(tag):] for line in lines if line.startswith(tag)]
    if len(matches) == 1:
        try:
            value = json.loads(matches[0])
            if isinstance(value, dict):
                return value
        except ValueError:
            pass
    return None


def capture(device, output, trials, revision, expected_digest):
    session = str(uuid.uuid4()).upper()
    pids, launches = set(), set()
    metadata = None
    pending = []
    failures = consecutive = 0

    def write(record):
        # Do not persist devicectl logs, device names or device identifiers.
        raw = json.dumps(record, ensure_ascii=False)
        print(raw.replace(device, '[redacted]'), file=output, flush=True)

    try:
        lines, error = launch(device, session, 'seed', 0, 0, revision)
        if error or 'MISE_PROCESS_READY' not in lines:
            print('Seed failed', file=sys.stderr)
            return False
        for n in reversed(REQUIRED_TIERS):
            for run in range(trials):
                lines, error = launch(device, session, 'measure', n, run, revision)
                meta = payload(lines, 'MISE_PROCESS_META ')
                if meta:
                    meta = {key: meta[key] for key in (
                        'platform', 'profile', 'harness', 'system', 'model', 'max_hz',
                        'git', 'bundle_id', 'cold_origin', 'sha256') if key in meta}
                if (not meta or meta.get('profile') != 'release' or meta.get('git') != revision
                        or meta.get('platform') != 'ios' or meta.get('cold_origin') != 'kernel-process-start'
                        or meta.get('harness') != 'ios-process-metal-present-callback'):
                    error = error or 'invalid_metadata'
                elif meta.get('sha256') != expected_digest:
                    error = error or 'binary_mismatch'
                elif metadata is None:
                    metadata = meta
                    write(meta)
                    for previous in pending:
                        write(previous)
                    pending.clear()
                elif meta != metadata:
                    error = 'metadata_changed'

                raw = payload(lines, 'MISE_PROCESS_ROW ') or {}
                row = {k: raw[k] for k in ('pid', 'launch_id', 'marks', 'receipts',
                                           'frames', 'acquisitions', 'failure') if k in raw}
                row.update(n=n, run=run, layout_retries=lines.count('MISE_PERF_LAYOUT_RETRY'))
                if row.get('failure') in ('incomplete trial', 'cold_timeout'):
                    for line in lines:
                        match = re.fullmatch(
                            r'MISE_PERF_REASON cold_timeout active=(true|false) state=([0-9]+) '
                            r'acquired=([0-9]+) callbacks=([0-9]+) zero=([0-9]+)', line)
                        if match:
                            row['failure'] = 'cold_timeout'
                            row['cold_probe'] = dict(active=match[1] == 'true', state=int(match[2]),
                                                     acquired=int(match[3]), callbacks=int(match[4]),
                                                     zero=int(match[5]))
                            break
                pid, launch_id = row.get('pid'), row.get('launch_id')
                if (raw.get('n'), raw.get('run')) != (n, run):
                    error = error or 'wrong_trial'
                elif not isinstance(pid, int) or pid <= 0 or not isinstance(launch_id, str) or not launch_id:
                    error = error or 'missing_identity'
                elif pid in pids or launch_id in launches:
                    error = error or 'duplicate_process'
                else:
                    pids.add(pid)
                    launches.add(launch_id)
                if not error and 'failure' not in row:
                    try:
                        metrics(row)
                    except (KeyError, ValueError, TypeError, AssertionError, StopIteration):
                        error = 'invalid_trace'
                if error:
                    row.setdefault('failure', error)
                if metadata is None:
                    pending.append(row)
                else:
                    write(row)
                failed = 'failure' in row
                failures += int(failed)
                consecutive = consecutive + 1 if failed else 0
                status = 'incomplete' if failed else 'ok'
                print(f'{n} recipes {run + 1}/{trials} {status}', file=sys.stderr, flush=True)
                if consecutive >= 3:
                    return False
    finally:
        if pending:
            write({'platform': 'ios', 'git': revision, 'failure': 'missing_metadata'})
            for row in pending:
                write(row)
        lines, error = launch(device, session, 'finish', 0, 0, revision)
        cleaned = not error and 'MISE_PROCESS_DONE' in lines
        if not cleaned:
            print(f'Isolated session cleanup unconfirmed for {session}', file=sys.stderr)
    return cleaned and not failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--device', required=True)
    parser.add_argument('--app', required=True, type=Path, help='Signed .app used for the installation')
    parser.add_argument('--out-file', required=True, type=Path)
    parser.add_argument('--trials', type=int, default=30)
    args = parser.parse_args()
    if args.trials < 1:
        parser.error('--trials must be positive')
    revision = sp.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    info = plistlib.loads((args.app / 'Info.plist').read_bytes())
    if info.get('CFBundleIdentifier') != BUNDLE_ID:
        parser.error('wrong application bundle')
    digest = hashlib.sha256((args.app / info['CFBundleExecutable']).read_bytes()).hexdigest()
    with args.out_file.open('x', encoding='utf-8') as output:
        return 0 if capture(args.device, output, args.trials, revision, digest) else 1


if __name__ == '__main__':
    sys.exit(main())
