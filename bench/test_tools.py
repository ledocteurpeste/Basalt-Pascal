import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from extract_rust import extract
from run import check_output, read_stream
from summarize import summarize


class ToolChecks(unittest.TestCase):
    def test_complete_stream_keeps_late_timings(self):
        events = [dict(choices=[dict(delta=dict(content='hello'), finish_reason=None)]),
                  dict(choices=[dict(delta={}, finish_reason='stop')]),
                  dict(choices=[], timings=dict(predicted_n=1, predicted_per_second=12))]
        payload = b''.join(b'data: '+json.dumps(e).encode()+b'\n\n' for e in events)+b'data: [DONE]\n'
        with patch('run.time.perf_counter', side_effect=[2.0, 3.0]):
            row = read_stream(io.BytesIO(payload), 1.0)
        self.assertEqual(row['output'], 'hello')
        self.assertEqual(row['finish'], 'stop')
        self.assertEqual(row['timings']['predicted_n'], 1)
        self.assertEqual(row['ttft_ms'], 1000)

    def test_truncated_stream_is_rejected(self):
        with self.assertRaises(RuntimeError):
            read_stream(io.BytesIO(b'data: [DONE]\n'), 0)

    def test_quality_check_is_structured(self):
        self.assertTrue(check_output('```json\n{"n":23}\n```', {'n': 23}))
        self.assertFalse(check_output('{"n":24}', {'n': 23}))

    def test_source_extraction_preserves_named_blocks(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            rust = '// src/main.rs\nfn main() {}\n'
            (root/'response.md').write_text('```toml\n[package]\nname="example"\n```\n```rust\n'+rust+'```\n')
            extract(root)
            self.assertEqual((root/'project/src/main.rs').read_text(), rust)

    def test_published_measurements_reproduce_summary(self):
        rows = summarize(Path(__file__).resolve().parents[1]/'data/long')
        self.assertEqual(len(rows), 3)
        self.assertTrue(all(18 < r['observed_gain_pct'] < 24 for r in rows))


if __name__ == '__main__':
    unittest.main()
