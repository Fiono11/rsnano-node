#!/usr/bin/env python3
"""Confirmation rate and latency during epoch transitions, from run records.

A transition window runs from the first validator leaving an epoch to the last
one seeing that epoch's checkpoint decided (as in the timeline figure); with
--warsaw it runs from pr0's epoch end to pr0's install instead (pr0 is the
validator the latency is measured at).  Only windows inside the load count.

Per run, from the client's per-second series:
  rate   non-fork confirmations per second inside the windows
  zero   whole seconds inside a window with no confirmation
  p50/p95/p99  latency of non-fork blocks published inside a window
Seconds that straddle a window edge are split by overlap.

Usage: transition_window.py <out.txt> <record> [<record> ...] [--warsaw]
Each record is a directory holding <cell>/r<rate>/<arm>-rep<k>/result.json.gz;
a run is taken from the first record that has it.  Prints one row per cell and
arm (median and range over runs) and the ratios RAI vs pause.
"""
import glob
import gzip
import json
import os
import statistics
import sys


def percentile(hist, q):
    total = sum(w for _, w in hist)
    if total <= 0:
        return None
    acc = 0.0
    for ms, w in sorted(hist):
        acc += w
        if acc >= q * total:
            return ms
    return max(ms for ms, _ in hist)


def overlap(a0, a1, windows):
    return sum(max(0.0, min(a1, w1) - max(a0, w0)) for w0, w1 in windows)


def windows_of(record, warsaw):
    client = record['client']
    s0, duration = client['series_start_unix_ms'], client['duration_secs']
    starts, ends = {}, {}
    for e in record['epoch_events']:
        if warsaw and e['node'] != 'pr0':
            continue
        t = (e['t_unix_ms'] - s0) / 1000
        k = e['epoch']
        if e['kind'] == 'ended':
            starts[k] = min(starts.get(k, t), t)
        elif e['kind'] == ('install' if warsaw else 'closed'):
            ends[k] = max(ends.get(k, t), t)
    return [(starts[k], ends[k]) for k in sorted(starts)
            if k in ends and starts[k] >= 0 and ends[k] <= duration]


def run_metrics(path, warsaw):
    record = json.load(gzip.open(path))
    client = record.get('client') or {}
    if 'nonfork_series' not in client:
        return None
    windows = windows_of(record, warsaw)
    if not windows:
        return None
    length = sum(b - a for a, b in windows)
    confirmed = sum(row[2] * overlap(row[0], row[0] + 1, windows) for row in client['nonfork_series'])
    zero = sum(1 for row in client['nonfork_series']
               if overlap(row[0], row[0] + 1, windows) >= 0.99 and row[2] == 0)
    inside = {}
    for second, hist in client['nonfork_by_publish']:
        share = overlap(second, second + 1, windows)
        for ms, n in hist:
            inside[ms] = inside.get(ms, 0.0) + n * share
    hist = list(inside.items())
    return dict(windows=len(windows), length=length / len(windows), rate=confirmed / length, zero=zero,
                p50=percentile(hist, 0.50), p95=percentile(hist, 0.95), p99=percentile(hist, 0.99))


def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    warsaw = '--warsaw' in sys.argv
    if len(args) < 2:
        sys.exit(__doc__)
    out, records = args[0], args[1:]
    runs = {}
    for record in records:
        for path in sorted(glob.glob(os.path.join(record, '*', 'r*', '*', 'result.json.gz'))):
            cell, arm_rep = path.split(os.sep)[-4], path.split(os.sep)[-2]
            arm = arm_rep.rsplit('-rep', 1)[0]
            if arm not in ('rai', 'pause') or (cell, arm_rep) in runs:
                continue
            metrics = run_metrics(path, warsaw)
            if metrics:
                runs[(cell, arm_rep)] = (arm, metrics)
    cells = {}
    for (cell, _), (arm, metrics) in runs.items():
        cells.setdefault((cell, arm), []).append(metrics)

    def med(rows, key):
        values = [r[key] for r in rows if r[key] is not None]
        return statistics.median(values), min(values), max(values)

    lines = ['# window: ' + ('pr0 epoch end to pr0 install' if warsaw else
                             'first validator leaving the epoch to the last seeing its checkpoint decided'),
             '# cell arm runs windows length_s rate(med,min,max) zero_s p50_ms p95_ms p99_ms (med,min,max)']
    for (cell, arm), rows in sorted(cells.items()):
        fields = [cell, arm, str(len(rows)), str(sum(r['windows'] for r in rows)),
                  '%.1f' % med(rows, 'length')[0], '%.0f,%.0f,%.0f' % med(rows, 'rate'),
                  str(sum(r['zero'] for r in rows))]
        fields += ['%.0f,%.0f,%.0f' % med(rows, k) for k in ('p50', 'p95', 'p99')]
        lines.append(' '.join(fields))
    lines.append('# ratios over cell medians: rate RAI/pause, p50 and p95 pause/RAI')
    for (cell, arm), rows in sorted(cells.items()):
        if arm != 'rai' or (cell, 'pause') not in cells:
            continue
        pause = cells[(cell, 'pause')]
        lines.append('%s rate %.1f p50 %.1f p95 %.1f' % (
            cell, med(rows, 'rate')[0] / med(pause, 'rate')[0],
            med(pause, 'p50')[0] / med(rows, 'p50')[0], med(pause, 'p95')[0] / med(rows, 'p95')[0]))
    text = '\n'.join(lines) + '\n'
    with open(out, 'w') as f:
        f.write(text)
    print(text, end='')


if __name__ == '__main__':
    main()
