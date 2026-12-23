# Reproducing the testing-phase comparison

Build the pinned llama.cpp revision named in the root report with a CUDA 12.x toolchain that supports sm_61. Use the same GGUF checkpoint and quantization for every run. Downloading model weights is separate from this repository. Python 3.10 or later and the standard library are sufficient for the benchmark harness.

Stop other inference jobs before measuring. Record any competing activity. Check free VRAM and keep the same context and decoding settings across compared runs. A fresh run on an isolated machine is needed to strengthen the current observations.

Run four fresh server blocks in the recorded order. Each command starts and stops only the server it launches.

```bash
python3 bench/run.py controlA1 --server /path/to/llama-server --model /path/to/model.gguf --repeats 1
python3 bench/run.py cacheB1 --server /path/to/llama-server --model /path/to/model.gguf --repeats 1 --cache --cpu-share 0.5
python3 bench/run.py cacheB2 --server /path/to/llama-server --model /path/to/model.gguf --repeats 1 --cache --cpu-share 0.5
python3 bench/run.py controlA2 --server /path/to/llama-server --model /path/to/model.gguf --repeats 1
python3 bench/summarize.py runs
```

The default workload uses three varied prompts, 384 generated tokens per response and four short scored checks. It includes a short warmup and disables thinking. A test that hits the token cap measures sustained generation rather than a completed task. JSON reports preserve response text and timings. Raw server logs remain local in runs/ and may contain machine-specific paths. They should be reviewed and redacted before sharing.

To repeat the exact Pac-Man generation, use the PACMAN prompt constant in bench/run.py and a 33,024-token context without a generation cap.

```bash
python3 bench/run.py pacman-baseline --server /path/to/llama-server --model /path/to/model.gguf --workload pacman --context 33024 --repeats 1
python3 bench/run.py pacman-cached --server /path/to/llama-server --model /path/to/model.gguf --workload pacman --context 33024 --repeats 1 --cache --cpu-share 0.5
python3 bench/extract_rust.py runs/pacman-baseline
cargo build --release --manifest-path runs/pacman-baseline/project/Cargo.toml
```

Compile the generated source unchanged to assess build success. Prior full-generation artifacts were excluded from this publication because competing inference activity was recorded. New generated projects must be assessed independently.
