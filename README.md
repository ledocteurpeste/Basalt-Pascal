# Basalt-Pascal — testing phase

**Status — experimental testing. Results are preliminary and require independent reproduction.**

This repository publishes Pascal GPU inference measurements, sanitized test evidence and a portable benchmark harness. The large-model experiments use the same unmodified llama.cpp build with different execution settings. The cache improvement comes from llama.cpp's existing expert cache and CPU/GPU work sharing. A complete native Basalt model engine for Pascal has not been established by these tests.

## Test machine

| Component | Specification |
|---|---|
| GPU | NVIDIA GeForce GTX 1080, 8 GB VRAM |
| Architecture | Pascal GP104, compute capability 6.1 |
| CPU | Intel Core i5-10600K, 6 cores / 12 threads |
| System memory | 64 GB DDR4 |
| Storage | NVMe SSD |
| Operating system | Ubuntu Linux, x86-64 |
| CUDA toolchain | CUDA 12.9 |

## Longer generation tests

Model — [Qwen4-35B-A3B UD-IQ3_XXS GGUF](https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF/tree/3260a77d6f04ad2a5b227b1915b6a1d148140fad/UD-IQ3_XXS).

Backend — [llama.cpp revision 5c9cd370](https://github.com/ggml-org/llama.cpp/tree/5c9cd370bbf6c9fa4aaf4a73fd28c89df47d6098).

The comparison used writing, coding and reasoning prompts with 384 generated tokens each. Four fresh server starts ran in baseline, cached, cached, baseline order. Each configuration has two observations per prompt. Both used six CPU threads and Q8_0 KV. The cached configuration enabled GPU expert caching, pinned host weights when supported, and 50% CPU sharing of cache misses. Speculative decoding was disabled.

| Workload | Baseline tok/s | Cached tok/s | Observed change |
|---|---:|---:|---:|
| Writing | 25.73 | 31.48 | +22.4% |
| Coding | 25.86 | 30.63 | +18.5% |
| Reasoning | 24.87 | 30.68 | +23.3% |

**Complete workload isolation was not certified.** Competing process activity was not continuously recorded in this series. These are repeated observations that need a clean independent rerun. They do not establish a general advantage over a fully tuned llama.cpp configuration.

All long responses reached the 384-token cap, so this series measures sustained generation speed rather than completed-task success. Long output text differed between configurations. Four separate short correctness checks produced identical answers in all comparison blocks, scoring 3/4. Both configurations failed the same production optimization problem. This small check does not establish general quality equivalence.

## Full Pac-Man generation test

The exact prompt requested a 1:1 recreation of the arcade game in Rust, including colors, animation, controls, sound, high scores, menus, the start sequence and character introduction screen. Both configurations used a 33,024-token context without a generation cap and finished naturally.

| Configuration | Generated tokens | Observed decode tok/s | Generation time | Unchanged compilation |
|---|---:|---:|---:|---|
| Baseline CUDA | 23,490 | 22.06 | 17.77 min | Failed, 27 errors |
| Cached CUDA | 30,741 | 26.17 | 19.59 min | Failed, 21 errors |

**This was not an isolated performance comparison.** Another inference workload was observed during these runs. Different response lengths and frameworks also prevent a direct comparison of completion time. The baseline generated macroquad code and the cached run generated SDL2 code. Neither project produced a playable binary. Exact arcade behavior and output quality were not demonstrated.

A separate model review correctly identified several invalid APIs, but also suggested an unavailable function. Its explanation is included with independently checked notes. No repair suggestions were applied to the generated projects.

## Evidence and reproduction

* [Methodology and limitations](docs/methodology.md)
* [Long generation records](data/long/)
* [Exact Pac-Man prompt, responses, source and compiler output](data/pacman/)
* [Checked model diagnosis](data/pacman/diagnosis/verification.md)
* [Portable benchmark instructions](bench/README.md)
* [Data redaction notes](data/README.md)

The publication excludes personal information, machine-specific paths, private network details, credentials and private development history. Model weights and compiled binaries are not included.

## Next tests

Repeat the comparison with other inference workloads stopped, record competing processes throughout, increase repetitions, evaluate completed tasks and compare output quality against a higher-precision reference. Test cache sizing and CPU sharing across longer contexts before promoting a default configuration. Other Pascal GPUs remain unverified.

## Attribution

The experiments build on [Basalt](https://github.com/jesdga95/basalt), [Basalt-Ada](https://github.com/KurrynDev13/Basalt-Ada), [Basalt-Ampere](https://github.com/dunkman/Basalt-Ampere) and [llama.cpp](https://github.com/ggml-org/llama.cpp). Upstream copyright notices are retained in [LICENSE](LICENSE). This repository is a testing-results publication with benchmark tools.
