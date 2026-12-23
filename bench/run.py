"""Portable sequential llama-server benchmark. No model downloads or generated-code execution."""
import argparse
import json
from pathlib import Path
import re
import socket
import subprocess
import threading
import time
import urllib.request

PROMPTS = [
    ('writing', 'Write a detailed practical guide to growing tomatoes in containers on an apartment balcony. Cover soil, watering, sunlight, pruning and common problems. Use at least 500 words.'),
    ('code', 'Implement a Python LRU cache from scratch using a dictionary and a doubly linked list. Include get and put, eviction, capacity validation, a short example and tests. Explain the time complexity.'),
    ('reasoning', 'A workshop makes tables and chairs. A table needs 4 hours of carpentry and 2 hours of finishing. A chair needs 3 hours of carpentry and 1 hour of finishing. There are 48 carpentry hours and 20 finishing hours available. Tables earn $90 and chairs $55. Find the optimal nonnegative integer production plan. Show a systematic derivation, check alternatives and explain how the answer changes if finishing capacity rises to 24 hours.'),
]
CHECKS = [
    ('arithmetic', 'Return only a JSON object with key passengers. A bus starts with 14 passengers. At each of three stops 2 leave and 5 join. How many passengers remain?', {'passengers': 23}),
    ('optimization', 'Return only JSON with keys tables, chairs, profit. Tables consume 4 carpentry hours and 2 finishing hours and earn 90 dollars. Chairs consume 3 carpentry hours and 1 finishing hour and earn 55 dollars. Maximize profit for nonnegative integer quantities using at most 48 carpentry hours and 20 finishing hours.', {'tables': 6, 'chairs': 8, 'profit': 980}),
    ('deduplication', 'Return only a JSON array of the unique values in first occurrence order from [4, 2, 4, 1, 2, 9, 1, 0, 9, 4].', [4, 2, 1, 9, 0]),
    ('reading', 'Read the inventory: Harbor has 17 green crates. Juniper has 23 blue crates. Cedar has 11 red crates. Return only JSON with keys location and count for the blue crates.', {'location': 'Juniper', 'count': 23}),
]
PACMAN = "Write a 1:1 recreation of Pac-man, the 80's arcade classic written in Rust, I want the exact colors, animations, controls, and sounds. I want the exact high-score system and menu, the intro when you pressed start, the attract screen which introduced the characters."


def read_stream(response, started, on_text=None):
    first = None
    parts = []
    timings = {}
    finish = None
    for line in response:
        if not line.startswith(b'data:'):
            continue
        if line[5:].strip() == b'[DONE]':
            break
        event = json.loads(line[5:])
        if 'error' in event:
            raise RuntimeError('Backend returned an inference error')
        choice = (event.get('choices') or [{}])[0]
        text = choice.get('delta', {}).get('content') or ''
        if text:
            first = first or time.perf_counter()
            parts.append(text)
            if on_text:
                on_text(''.join(parts))
        timings = event.get('timings') or timings
        finish = choice.get('finish_reason') or finish
    if first is None or not timings or finish is None:
        raise RuntimeError('Incomplete response, output or backend timings')
    return dict(output=''.join(parts), timings=timings, finish=finish,
                ttft_ms=(first-started)*1000, elapsed=time.perf_counter()-started)


def request(base, prompt, tokens, on_text=None):
    body = dict(messages=[dict(role='user', content=prompt)], temperature=0, seed=42,
                max_tokens=tokens, stream=True, cache_prompt=False,
                chat_template_kwargs=dict(enable_thinking=False),
                stream_options=dict(include_usage=True))
    req = urllib.request.Request(base+'/v1/chat/completions', json.dumps(body).encode(),
                                 {'Content-Type': 'application/json'})
    started = time.perf_counter()
    with urllib.request.urlopen(req, timeout=1800) as response:
        return read_stream(response, started, on_text)


def check_output(text, expected):
    text = re.sub(r'^\s*```(?:json)?\s*|\s*```\s*$', '', text)
    try:
        return json.loads(text) == expected
    except ValueError:
        return False


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('name')
    ap.add_argument('--server', required=True, type=Path)
    ap.add_argument('--model', required=True, type=Path)
    ap.add_argument('--output', type=Path, default=Path('runs'))
    ap.add_argument('--revision', default='unknown', help='actual tested source revision')
    ap.add_argument('--cache', action='store_true')
    ap.add_argument('--cpu-share', type=float, default=0.5)
    ap.add_argument('--threads', type=int, default=6)
    ap.add_argument('--context', type=int, default=4352)
    ap.add_argument('--repeats', type=int, default=3)
    ap.add_argument('--port', type=int, default=18976)
    ap.add_argument('--workload', choices=['long', 'pacman'], default='long')
    args = ap.parse_args()
    if not re.fullmatch(r'[A-Za-z0-9_-]+', args.name):
        ap.error('Use letters, numbers, hyphens or underscores for the run name')
    if not 0 <= args.cpu_share <= 1 or min(args.threads, args.context, args.repeats) < 1:
        ap.error('Invalid CPU share, threads, context or repetitions')
    if not 1024 <= args.port <= 65535:
        ap.error('Use an unprivileged TCP port')
    if args.workload == 'pacman' and args.repeats != 1:
        ap.error('Use one repetition per full-generation run')
    if not args.server.is_file() or not args.model.is_file():
        ap.error('The local server and model files must exist')
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', args.port))
    out = args.output/args.name
    out.mkdir(parents=True, exist_ok=True)
    if (out/'result.json').exists():
        ap.error('Run already exists. Choose a new run name to preserve its evidence')
    cmd = [str(args.server.resolve()), '-m', str(args.model.resolve()), '--host', '127.0.0.1',
           '--port', str(args.port), '-np', '1', '-c', str(args.context), '-t', str(args.threads),
           '-fa', 'on', '-ctk', 'q8_0', '-ctv', 'q8_0', '-fitt', '768', '--no-warmup',
           '-b', '512', '-ub', '128']
    if args.cache:
        cmd += ['--moe-cache-fit', '--moe-cache-cpu-share', str(args.cpu_share)]
    public_command = cmd.copy()
    public_command[0] = '<LLAMA_SERVER>'
    public_command[2] = '<MODEL.gguf>'
    report = dict(name=args.name, command=public_command, revision=args.revision, rows=[],
                  quality=[], samples=[], status='running', isolation='not certified')
    stop = threading.Event()

    def monitor():
        while not stop.is_set():
            try:
                reading = subprocess.check_output(['nvidia-smi', '--query-gpu=memory.used,utilization.gpu,temperature.gpu,clocks.sm,power.draw',
                                                   '--format=csv,noheader,nounits'], text=True, timeout=3)
                report['samples'].append(dict(gpu=reading.strip()))
            except (OSError, subprocess.SubprocessError):
                pass
            stop.wait(1)

    worker = None
    with (out/'server.log').open('w') as log:
        proc = subprocess.Popen(cmd, stdout=log, stderr=log)
        try:
            base = f'http://127.0.0.1:{args.port}'
            for _ in range(240):
                if proc.poll() is not None:
                    raise RuntimeError('Server exited. Inspect the local server.log')
                try:
                    urllib.request.urlopen(base+'/health', timeout=2).close()
                    break
                except OSError:
                    time.sleep(0.5)
            else:
                raise RuntimeError('Server startup timed out')
            if args.workload == 'long':
                request(base, 'Explain why leaves are green in two sentences.', 384)
                for name, prompt, expected in CHECKS:
                    row = request(base, prompt, 512)
                    report['quality'].append(dict(name=name, expected=expected,
                        output=row['output'], finish=row['finish'],
                        passed=check_output(row['output'], expected)))
            worker = threading.Thread(target=monitor)
            worker.start()
            prompts = PROMPTS if args.workload == 'long' else [('pacman', PACMAN)]
            for repeat in range(args.repeats):
                rotated = prompts[repeat % len(prompts):]+prompts[:repeat % len(prompts)]
                for name, prompt in rotated:
                    callback = lambda text: (out/'response.md').write_text(text)
                    row = request(base, prompt, 384 if args.workload == 'long' else -1,
                                  callback if args.workload == 'pacman' else None)
                    report['rows'].append(dict(prompt_id=name, prompt=prompt, repeat=repeat, **row))
                    (out/'result.json').write_text(json.dumps(report, indent=2)+'\n')
                    print(name, row['timings'].get('predicted_n'), row['timings'].get('predicted_per_second'), flush=True)
            report['status'] = 'complete'
        finally:
            stop.set()
            if worker:
                worker.join()
            proc.terminate()
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()
            (out/'result.json').write_text(json.dumps(report, indent=2)+'\n')


if __name__ == '__main__':
    main()
