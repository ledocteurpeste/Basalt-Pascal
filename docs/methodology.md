# Methodology

## Scope and status

Testing phase. The measured large-model executor is an unmodified llama.cpp build. The work evaluates runtime configuration on Pascal hardware. It does not establish a completed native Basalt port, an isolated speed record or general output-quality parity.

## Model and build

The checkpoint is Qwen4-35B-A3B UD-IQ3_XXS from Unsloth revision 3260a77d6f04ad2a5b227b1915b6a1d148140fad. Both split GGUF parts are required. They contain mixed tensor formats, so the pack name does not mean every tensor is stored at the same precision.

| Shard | SHA-256 |
|---|---|
| Qwen4-35B-A3B-UD-IQ3_XXS-00001-of-00002.gguf | baf836c679dd4613b4a91948a70e9aa7ca7ce4f5195083f9e46b60b6c0cd9f30 |
| Qwen4-35B-A3B-UD-IQ3_XXS-00002-of-00002.gguf | 419b93856e79a6f2338160d98d3b6b75042c57786af92c3010405b7b808dc4b4 |

The backend revision is 5c9cd370bbf6c9fa4aaf4a73fd28c89df47d6098, built for sm_61 with CUDA 12.9. No changes were made to the executor between compared configurations. Standard CUDA cores and the backend's architecture-compatible paths execute the model. Unsupported attention paths can disable themselves at runtime.

## Longer generation comparison

The benchmark used one request at a time, greedy decoding, seed 42, thinking disabled and prompt-cache reuse disabled in the request. Three prompts covered explanatory writing, Python programming and integer optimization. Every measured response generated 384 tokens and ended at the cap. Exact prompts are in bench/run.py.

A separate exploratory baseline used three repetitions of each prompt. The final four comparison blocks each started a fresh server and ran all three prompts. Order was baseline, cached, cached, baseline. There were two observations per prompt and configuration in this comparison. The reported values are the medians of those observations.

| Setting | Value |
|---|---|
| Context capacity | 4,352 tokens |
| CPU threads | 6 |
| K and V cache | Q8_0 |
| Batch / microbatch | 512 / 128 |
| Fit margin | 768 MiB |
| Concurrent sequences | 1 |
| Speculative decoding | Disabled |

The candidate adds --moe-cache-fit and --moe-cache-cpu-share 0.5. Cache fit chooses a GPU expert-cache size and host loading mode based on available memory. An exploratory run selected approximately 3,623 MiB of GPU expert cache and 13,792 MiB of pinned host weights. Those allocations are adaptive and will change with memory pressure.

Time to first text uses a host timer and includes HTTP request processing. It excludes model loading and startup. Decode and prefill rates come from backend timers. They should not be treated as interchangeable with application wall-clock throughput. Initial server warmup used a short factual prompt. Final comparison blocks also ran the same four short objective checks before the longer prompts. Earlier sweep points did not all include that additional check sequence.

## Objective checks

Arithmetic, deduplication and supplied-text reading passed. The integer production optimization failed in both configurations with the same response. Both chose eight tables and four chairs for profit 940. The correct integer optimum is six tables and eight chairs for profit 980. Every comparison block scored 3/4 and ended the short checks naturally. This is limited functional evidence, not a broad model evaluation.

## Exploratory configuration sweep

The data directory also contains single-repetition sweeps of CPU thread counts, KV formats, expert-cache sharing and MTP. Some configurations changed output text. Four CPU threads regressed. Twelve threads were inconsistent. Uncached MTP helped programming and reasoning but slowed writing. These points guided candidate selection and were not promoted to independent confirmation.

## Exact-prompt coding test

The full prompt and output are retained in data/pacman. Each generation used 33,024 context, no output cap, no thinking and no MTP. Both finished naturally without prompt truncation. The generated files were extracted using explicit filenames and filename comments. No fixes were applied before compilation. The baseline resolved macroquad 0.4.16. The cached project resolved SDL2 0.36.0. Cargo.lock files preserve the resolved Rust dependencies.

The first cached build attempt stopped at an uncached dependency. Compilation was repeated after downloading the declared Rust dependency and then reported 21 source errors. Complete baseline extraction reported 27 source errors. No successful link or playable executable was produced. A model's own error review is preserved as an unverified generated response alongside checked notes.

## Limitations

Complete workload isolation was not certified during the longer comparison. Continuous process observations in the subsequent Pac-Man test detected competing inference activity. The published Pac-Man rates are therefore observational. They cannot be used as a clean causal measurement of cache speedup. Interference cannot be reliably removed by correcting the reported numbers afterward.

The different generated project lengths and frameworks further limit comparisons of full-task duration and quality. Successful text generation, compiler error counts and functional gameplay are distinct outcomes. Fewer compiler errors do not establish a better game or higher model quality.

Device utilization and memory observations were device-wide. Background workloads can affect CPU scheduling, host bandwidth, available VRAM, allocation decisions and GPU execution. The public subset omits raw process information, precise sample timestamps and unrelated application details. Measurements were not rescaled or corrected during redaction.
