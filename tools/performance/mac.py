"""Run from repository root on a Mac with an active display."""
import ctypes
import hashlib
import json
import os
from pathlib import Path
import queue
import shutil
import sqlite3
import subprocess as sp
import sys
import tempfile
import threading
import time
import uuid

from session_check import require_visible_session

now = ctypes.CDLL('/System/Library/Frameworks/QuartzCore.framework/QuartzCore').CACurrentMediaTime
now.restype = ctypes.c_double
exe = Path('target/release/examples/performance').resolve()


def seed(path, n):
    path.mkdir()
    (path / '.performance').touch()
    sp.run([exe, 'seed'], cwd=path, check=True)
    db = sqlite3.connect(path / 'mise.db')
    with db:
        for i in range(4, n):
            rid = str(uuid.UUID(int=i))
            db.execute('insert into recipes (id,title,subtitle,base_servings,cover_media_id,visibility,origin_json,created_at_ms,updated_at_ms) values (?,?,null,2,null,?,?,?,?)',
                       (rid, f'测试菜 {i:04}', 'private', '{"kind":"original"}', i, i))
            db.execute('insert into ingredient_lines (id,recipe_id,group_name,name,quantity,unit,note,position) values (?,?,null,?,200,"g",null,1)',
                       (rid, rid, '青菜'))
            db.execute('insert into cook_steps (id,recipe_id,instruction,position) values (?,?,?,1)',
                       (rid, rid, '煮熟'))
        assert db.execute('select count(*) from recipes').fetchone()[0] == n
    db.close()


def measure(work, lib):
    events = queue.Queue()
    frames = []
    acquisitions = {}
    receipts = []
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
    try:
        wait('cold')
        for action in ('shop', 'check', 'restore'):
            time.sleep(.04)
            marks[action] = now()
            send(action)
            wait(action)
        time.sleep(.05)
        marks['scroll'] = now()
        for i in range(60):
            send('down' if i % 6 < 3 else 'up')
            time.sleep(max(0, marks['scroll'] + (i+1)/60 - now()))
        marks['end'] = now()
        time.sleep(.15)
        marks['input'] = now()
        send('input')
        wait('input')
        time.sleep(.05)
    finally:
        p.stdin.close()
        try:
            p.wait(timeout=4)
        except sp.TimeoutExpired:
            p.kill()
            p.wait()
            raise
        reader.join()
    assert p.returncode == 0
    return dict(marks=marks, frames=frames, receipts=receipts, acquisitions=list(acquisitions.items()))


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
        def output(*args):
            return sp.check_output(args, text=True).strip()
        meta = dict(system=output('sw_vers'), model=output('sysctl','-n','hw.model'),
                    cpu=output('sysctl','-n','machdep.cpu.brand_string'),
                    max_hz=int(output('swift','-e','import AppKit; print(NSScreen.main!.maximumFramesPerSecond)')),
                    git=output('git','rev-parse','HEAD'), sha256=hashlib.sha256(exe.read_bytes()).hexdigest())
        print(json.dumps(meta), flush=True)
        for n in (3000,340,4):
            source = root / str(n)
            seed(source, n)
            for run in range(int(sys.argv[1]) if len(sys.argv)>1 else 30):
                require_visible_session()
                work = root / 'run'
                shutil.copytree(source, work)
                try:
                    row = measure(work, lib)
                except (queue.Empty, TimeoutError) as err:
                    print(f'{n}/{run}: incomplete trace {err!r}, retry once', file=sys.stderr)
                    shutil.rmtree(work)
                    shutil.copytree(source, work)
                    row = measure(work, lib)
                print(json.dumps(dict(n=n, run=run, **row)), flush=True)
                shutil.rmtree(work)


if __name__ == '__main__':
    main()
