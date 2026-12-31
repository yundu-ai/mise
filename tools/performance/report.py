"""Summarize mac.py JSONL using nearest-rank percentiles."""
import json
import math
import sys


def metrics(row):
    marks = row['marks']
    frames = row['frames']
    ack = row['receipts']
    actions = dict(row["acquisitions"])
    shown = sorted((a, t) for a, t, _ in frames if t >= a)
    assert not any(msg == 'DIRECT' for _, msg in ack), 'state-only input'
    result = {}
    for event in ('cold', 'shop', 'check', 'restore', 'input'):
        start = marks[event]
        end = min(t for a, t in shown if a >= start and (event == "cold" or actions.get(a) == event))
        result[event] = 1000 * (end - start)
        if event != 'cold':
            receipt = next(at for at, msg in ack if msg == f'ACK {event} true')
            assert start <= receipt
            if event == 'shop':
                result['operable'] = 1000 * (receipt - marks['cold'])
            result[event + '_ack'] = 1000 * (receipt - start)

    # Input stream is paced at 60 Hz, even when the display runs at 120 Hz.
    # Count only stalls over 1.5 frame periods, including the boundary gaps.
    start, end = marks['scroll'], marks['end']
    wheel = [msg for _, msg in ack if msg.startswith(('ACK up ', 'ACK down '))]
    assert len(wheel) == 60
    result['wheel_redraws'] = sum(msg.endswith('true') for msg in wheel)
    times = sorted(t for a, t in shown if start <= a <= t <= end)
    gaps = [b-a for a,b in zip([start]+times, times+[end])]
    result['shown'] = len(times)
    result['longest_ms'] = 1000 * max(gaps)
    result['hitch_ms_s'] = 1000 * sum(g - 1/60 for g in gaps if g > 1.5/60) / (end-start)
    result['rss_mib'] = max(rss for _, _, rss in frames) / 2**20
    return result


def summarize(stream):
    meta = json.loads(next(stream))
    print(meta)
    rows = [json.loads(line) for line in stream]
    for n in (4, 340, 3000):
        group = [row for row in rows if row['n'] == n]
        assert len({r['run'] for r in group}) == len(group)
        print(f'{n} dishes, {len(group)} trials')
        if not group:
            continue
        samples = [metrics(r) for r in group]
        print('metric                 P50      P95      max')
        for key in samples[0]:
            values = sorted(s[key] for s in samples)
            median, p95, peak = [values[math.ceil(p*len(values))-1] for p in (.5,.95,1)]
            print(f'{key:18} {median:8.2f} {p95:8.2f} {peak:8.2f}')
    if any(sum(r['n'] == n for r in rows) < 30 for n in (4,340,3000)):
        sys.exit('Incomplete performance matrix')


if __name__ == '__main__':
    summarize(sys.stdin)
