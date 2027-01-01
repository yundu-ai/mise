"""Run from repository root on a Mac with an active display."""
import ctypes
import hashlib
import json
import os
from pathlib import Path
import queue
import shutil
import subprocess as sp
import sys
import tempfile
import threading
import time

from report import metrics as validate_row_metrics

from session_check import require_progress, require_visible_session

now = ctypes.CDLL('/System/Library/Frameworks/QuartzCore.framework/QuartzCore').CACurrentMediaTime
now.restype = ctypes.c_double
exe = Path('target/release/examples/performance').resolve()


def seed(path, n):
    path.mkdir()
    (path / '.performance').touch()
    sp.run([exe, 'seed', str(n)], cwd=path, check=True)


def measure(work, lib):
    events = queue.Queue()
    frames = []
    acquisitions = {}
    receipts = []
    windows = []
    marks = {'cold': now()}
    p = sp.Popen([exe], cwd=work, env=dict(os.environ, DYLD_INSERT_LIBRARIES=str(lib)),
                 stdin=sp.PIPE, stderr=sp.PIPE, text=True)

    def collect():
        action = 'cold'
        for line in p.stderr:
            if os.getenv('TRACE') and line.startswith(('ACK', 'FRAME')):
                print(line.rstrip(), file=sys.stderr)
            if line.startswith('ACQUIRE '):
                acquisitions[float(line.split()[1])] = action
            elif line.startswith('WINDOW '):
                _, at, dropped, visible, unoccluded, active_space, key = line.split()
                windows.append(dict(at=float(at), dropped=bool(int(dropped)), visible=bool(int(visible)),
                                    unoccluded=bool(int(unoccluded)), active_space=bool(int(active_space)),
                                    key=bool(int(key))))
            elif line.startswith('FRAME '):
                _, acquired, shown, rss = line.split()
                frames.append((float(acquired), float(shown), int(rss)))
                events.put('frame')
            elif line.startswith('ACK '):
                if line.strip() in ('ACK shop true', 'ACK check true', 'ACK restore true', 'ACK input true'):
                    action = line.split()[1]
                receipts.append((now(), line.strip()))
                events.put(line.strip())
            else:
                print(line.rstrip(), file=sys.stderr)
        events.put('exit')

    def send(action):
        p.stdin.write(action + '\n')
        p.stdin.flush()

    def wait(action):
        ack = action == 'cold'
        deadline = now() + 10
        while True:
            try:
                event = events.get(timeout=.25)
            except queue.Empty:
                if now() >= deadline:
                    raise TimeoutError(action)
                send('redraw')
                continue
            if now() > deadline:
                raise TimeoutError(action)
            if event == 'exit':
                raise RuntimeError(action)
            if event == f'ACK {action} true':
                ack = True
            if ack and any(a >= marks[action] and t >= a and acquisitions.get(a) == action for a, t, _ in frames):
                return

    reader = threading.Thread(target=collect)
    reader.start()
    failure = None
    try:
        wait('cold')
        for action in ('shop', 'check', 'restore'):
            time.sleep(.04)
            marks[action] = now()
            send(action)
            wait(action)
        time.sleep(.08)
        send('scroll')
        scroll_deadline = now() + 10
        while True:
            event = events.get(timeout=5)
            if now() > scroll_deadline:
                raise TimeoutError('scroll')
            if event == 'exit':
                raise RuntimeError('scroll')
            if event == 'ACK scroll_start false':
                marks['scroll'] = now()
            elif event == 'ACK scroll_end false':
                marks['end'] = now()
                break
        time.sleep(.15)
        marks['input'] = now()
        send('input')
        wait('input')
        time.sleep(.05)
    except (queue.Empty, TimeoutError, BrokenPipeError, RuntimeError) as err:
        failure = str(err) or 'incomplete trace'
    finally:
        try:
            p.stdin.close()
        except BrokenPipeError:
            pass
        try:
            p.wait(timeout=4)
        except sp.TimeoutExpired:
            p.kill()
            p.wait()
        reader.join()
    if p.returncode != 0 and not failure:
        failure = f'exit {p.returncode}'
    row = dict(marks=marks, frames=frames, receipts=receipts, acquisitions=list(acquisitions.items()),
               windows=windows)
    if failure:
        row['failure'] = failure
    return row


def main():
    global exe
    require_visible_session()
    if '--built' not in sys.argv:
        sp.run('cargo build --release -p mise-desktop --example performance'.split(), check=True)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        os.link(exe, root / "performance")
        exe = root / "performance"
        lib = root / 'present.dylib'
        sp.run(['clang', '-dynamiclib', '-framework', 'QuartzCore', '-framework', 'AppKit',
                '-fobjc-arc', Path(__file__).with_name('present.m'), '-o', lib], check=True)
        ctypes.CDLL(str(lib)).mise_perf_begin_activity()
        def output(*args):
            return sp.check_output(args, text=True).strip()
        meta = dict(window=[800, 580], platform='macos', profile='release', harness='metal-present-callback',
                    system=output('sw_vers'), model=output('sysctl','-n','hw.model'),
                    cpu=output('sysctl','-n','machdep.cpu.brand_string'),
                    max_hz=int(output('swift','-e','import AppKit; print(NSScreen.main!.maximumFramesPerSecond)')),
                    git=output('git','rev-parse','HEAD'), sha256=hashlib.sha256(exe.read_bytes()).hexdigest())
        print(json.dumps(meta), flush=True)
        for n in (3000,340,4):
            source = root / str(n)
            seed(source, n)
            requested = int(sys.argv[1]) if len(sys.argv) > 1 else 30
            completed = 0
            consecutive_failures = 0
            for attempt in range(requested + max(15, requested)):
                require_visible_session()
                work = root / 'run'
                shutil.copytree(source, work)
                row = measure(work, lib)
                shutil.rmtree(work)
                if 'failure' not in row:
                    try:
                        validate_row_metrics(row)
                    except (AssertionError, ValueError, KeyError, StopIteration) as exc:
                        row['failure'] = str(exc) or type(exc).__name__
                if 'failure' in row:
                    print(json.dumps(dict(n=n, attempt=attempt, **row)), flush=True)
                    print(f'{n}/attempt={attempt}: incomplete trace ({row["failure"]})', file=sys.stderr)
                    consecutive_failures += 1
                    require_progress(consecutive_failures)
                    continue
                print(json.dumps(dict(n=n, run=completed, attempt=attempt, **row)), flush=True)
                consecutive_failures = 0
                completed += 1
                if completed == requested:
                    break
            if completed != requested:
                print(f'{n}: only {completed}/{requested} completed', file=sys.stderr)


if __name__ == '__main__':
    main()
