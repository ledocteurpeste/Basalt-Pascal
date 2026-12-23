"""Summarize the two-control/two-candidate protocol without claiming isolation."""
import json
from pathlib import Path
import statistics
import sys


def summarize(root):
    names = ['controlA1', 'cacheB1', 'cacheB2', 'controlA2']
    runs = []
    for name in names:
        file = root/name/'result.json'
        if not file.exists():
            file = root/(name+'.json')
        runs.append(json.loads(file.read_text()))
    if len(set(d['revision'] for d in runs)) != 1:
        raise ValueError('The backend revisions do not match')
    if any(len(d['rows']) != 3 for d in runs):
        raise ValueError('Each fresh-server block must contain all three measured prompts')
    baseline = runs[0]['rows']+runs[3]['rows']
    cached = runs[1]['rows']+runs[2]['rows']
    summary = []
    for prompt in ['writing', 'code', 'reasoning']:
        row = dict(prompt=prompt)
        for label, rows in [('baseline', baseline), ('cached', cached)]:
            selected = [r for r in rows if r['prompt_id'] == prompt]
            if len(selected) != 2 or any(r['timings']['predicted_n'] != 384 for r in selected):
                raise ValueError('All comparison responses must generate exactly 384 tokens')
            row[label] = statistics.median(r['timings']['predicted_per_second'] for r in selected)
        row['observed_gain_pct'] = 100*(row['cached']/row['baseline']-1)
        summary.append(row)
    return summary


if __name__ == '__main__':
    print(json.dumps(summarize(Path(sys.argv[1])), indent=2))
