"""Summarize and validate macOS / iOS Release presentation JSONL traces."""
import json
import math
import re
import sys

REQUIRED_TIERS = (4, 340, 3000)
REQUIRED_TRIALS = 30
DISCRETE_FEEDBACK_KEYS = ('shop', 'check', 'restore', 'input')
MAX_INTERACTION_P95_MS = 100.0
MAX_HITCH_P95_MS_S = 10.0
MIN_SCROLL_SHOWN_P50 = 50.0


class InvalidTrial(ValueError):
    """An incomplete interaction cannot establish presentation performance."""


def metrics(row):
    marks = row['marks']
    frames = row['frames']
    ack = row['receipts']
    actions = dict(row['acquisitions'])
    shown = sorted((a, t) for a, t, _ in frames if t >= a and t > 0)
    if any(msg == 'DIRECT' for _, msg in ack):
        raise InvalidTrial('state-only input')
    result = {}
    for event in ('cold', 'shop', 'check', 'restore', 'input'):
        start = marks[event]
        end = min((
            t
            for a, t in shown
            if a >= start and (event == 'cold' or actions.get(a) == event)
        ), default=None)
        if end is None:
            raise InvalidTrial(f'{event}: no presented frame')
        result[event] = 1000 * (end - start)
        if event != 'cold':
            receipt = next((at for at, msg in ack if msg == f'ACK {event} true'), None)
            if receipt is None or receipt < start:
                raise InvalidTrial(f'{event}: missing or premature receipt')
            if event == 'shop':
                result['operable'] = 1000 * (receipt - marks['cold'])
            result[event + '_ack'] = 1000 * (receipt - start)

    # Input stream is paced at 60 Hz, even on 120 Hz ProMotion displays.
    # Count both gesture boundaries when no presentation occurs for >100 ms.
    start, end = marks['scroll'], marks['end']
    span = end - start
    if not math.isfinite(span) or span <= 0:
        raise InvalidTrial('invalid scroll duration')
    wheel = [msg.split(' ', 2)[2] for _, msg in ack if msg.startswith(('ACK up ', 'ACK down '))]
    if len(wheel) != 60:
        raise InvalidTrial(f'expected 60 wheel events, got {len(wheel)}')
    if any(result not in ('true', 'false') for result in wheel):
        raise InvalidTrial('invalid scroll receipt')
    result['wheel_redraws'] = wheel.count('true')
    if not result['wheel_redraws']:
        raise InvalidTrial('no effective scroll movement')
    times = sorted(t for a, t in shown if start <= a <= t <= end)
    result['shown'] = len(times)
    result['scroll_zero'] = sum(start <= a <= end and t == 0 for a, t, _ in frames)
    head_gap = times[0] - start if times else span
    tail_gap = end - times[-1] if times else span
    result['scroll_head_ms'] = 1000 * head_gap
    result['scroll_tail_ms'] = 1000 * tail_gap
    if len(times) < 2:
        result['longest_ms'] = 1000 * (end - start)
        result['hitch_ms_s'] = 1000.0
    else:
        gaps = [b - a for a, b in zip(times, times[1:])]
        gaps.extend(g for g in (head_gap, tail_gap) if g > 0.1)
        period = 1.0 / 60.0
        # 1.5 * T + 0.5 ms tolerance prevents 120 Hz 1:3 quantization (exact 25.00 ms)
        # from being misclassified as a dropped frame while catching all >= 33.3 ms drops.
        hitch_threshold = 1.5 * period + 0.0005
        result['longest_ms'] = 1000 * max(gaps)
        result['hitch_ms_s'] = (
            1000 * sum(g - period for g in gaps if g > hitch_threshold) / span
        )
    result['rss_mib'] = max(rss for _, _, rss in frames) / 2**20
    return result


def aggregate(rows):
    """Group valid rows by recipe tier and compute nearest-rank P50 / P95 / max."""
    tiers = {}
    for n in REQUIRED_TIERS:
        group = [row for row in rows if row['n'] == n]
        samples = []
        runs = set()
        for row in group:
            if 'failure' in row:
                continue
            try:
                samples.append(metrics(row))
            except InvalidTrial:
                continue
            assert row['run'] not in runs, f'duplicate run in tier {n}'
            runs.add(row['run'])
        stats = {}
        if samples:
            for key in samples[0]:
                values = sorted(s[key] for s in samples)
                median, p95, peak = [
                    values[math.ceil(p * len(values)) - 1] for p in (0.5, 0.95, 1.0)
                ]
                stats[key] = {'p50': median, 'p95': p95, 'max': peak}
        tiers[n] = {'trials': len(samples), 'incomplete': len(group) - len(samples), 'stats': stats}
    return tiers


def validate_summary(meta, tiers, min_trials=REQUIRED_TRIALS):
    """Return a list of threshold/completeness violations (empty means pass)."""
    errors = []
    for required_meta in ('system', 'model', 'max_hz'):
        if not meta.get(required_meta):
            errors.append(f'missing metadata field: {required_meta}')
    for n in REQUIRED_TIERS:
        tier = tiers.get(n)
        if tier and tier['incomplete']:
            errors.append(f"tier {n}: {tier['incomplete']} incomplete trials")
        if not tier or tier['trials'] < min_trials:
            count = tier['trials'] if tier else 0
            errors.append(f'tier {n}: only {count} trials (need >= {min_trials})')
            continue
        stats = tier['stats']
        for key in DISCRETE_FEEDBACK_KEYS:
            p95 = stats[key]['p95']
            if p95 >= MAX_INTERACTION_P95_MS:
                errors.append(
                    f'tier {n} {key} P95={p95:.2f}ms >= {MAX_INTERACTION_P95_MS:.0f}ms'
                )
        hitch_p95 = stats['hitch_ms_s']['p95']
        if hitch_p95 > MAX_HITCH_P95_MS_S:
            errors.append(
                f'tier {n} hitch_ms_s P95={hitch_p95:.2f}ms/s > {MAX_HITCH_P95_MS_S:.0f}ms/s'
            )
        shown_p50 = stats['shown']['p50']
        if shown_p50 < MIN_SCROLL_SHOWN_P50:
            errors.append(
                f'tier {n} shown P50={shown_p50:.1f} < {MIN_SCROLL_SHOWN_P50:.0f}'
            )
    return errors


def process_errors(meta, rows):
    """Recheck independent launches when replaying an archived iOS matrix."""
    errors = []
    if meta.get('profile') != 'release':
        errors.append('expected Release build')
    if not re.fullmatch('[0-9a-f]{64}', str(meta.get('sha256', ''))):
        errors.append('missing executable SHA-256')
    if meta.get('platform') == 'macos' and meta.get('harness') == 'metal-present-callback':
        return errors
    if (meta.get('platform') != 'ios' or meta.get('harness') != 'ios-process-metal-present-callback'
            or meta.get('cold_origin') != 'kernel-process-start'):
        return errors + ['expected a fresh process per trial']
    pids, launches = set(), set()
    for row in rows:
        if 'failure' in row:
            continue
        pid, launch = row.get('pid'), row.get('launch_id')
        if (type(pid) is not int or pid <= 0 or not isinstance(launch, str) or not launch
                or pid in pids or launch in launches):
            errors.append(f"tier {row['n']} run {row['run']}: missing or repeated process identity")
            continue
        pids.add(pid)
        launches.add(launch)
    return errors


def summarize(stream, enforce_thresholds=True):
    meta = json.loads(next(stream))
    print(meta)
    rows = [json.loads(line) for line in stream if line.strip()]
    tiers = aggregate(rows)
    for n in REQUIRED_TIERS:
        tier = tiers[n]
        print(f'{n} dishes, {tier["trials"]} trials, {tier["incomplete"]} incomplete')
        if not tier['stats']:
            continue
        print('metric                 P50      P95      max')
        for key, stat in tier['stats'].items():
            print(
                f'{key:18} {stat["p50"]:8.2f} {stat["p95"]:8.2f} {stat["max"]:8.2f}'
            )
    errors = validate_summary(meta, tiers) + process_errors(meta, rows)
    if errors and enforce_thresholds:
        for err in errors:
            print(f'FAIL: {err}', file=sys.stderr)
        sys.exit('Performance baseline validation failed')
    return meta, tiers


if __name__ == '__main__':
    summarize(sys.stdin)
