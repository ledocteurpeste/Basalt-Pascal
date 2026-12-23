# Root Cause Analysis

## The Central Mistake

Every error in this project traces back to a single fundamental problem: **the code was written against a hallucinated API that does not exist in macroquad 0.4.16**. The code was never compiled or tested before being presented as a "complete working game." The errors are not independent bugs — they are symptoms of the same failure mode: confident generation of plausible-looking but fictitious function signatures, types, and calling conventions.

---

## Error Group 1: `clear_background` Signature (7 errors)

```
src/game.rs:147: error[E0061]: this function takes 1 argument but 4 arguments were supplied
```

**What the code does:**
```rust
clear_background(bg[0], bg[1], bg[2], bg[3]);
```

**What macroquad 0.4.16 actually provides:**
```rust
pub fn clear_background(color: Color)
```

The function takes a single `Color` argument. The code passes four `f32` values, presumably because the author imagined a signature like `clear_background(r, g, b, a)`. This is a straightforward API hallucination — the function exists, but its signature was invented incorrectly.

---

## Error Group 2: `draw_triangle_fan` Does Not Exist (5 errors)

```
src/game.rs:723: cannot find function `draw_triangle_fan` in this scope
src/game.rs:754: cannot find function `draw_triangle_fan` in this scope
src/pacman.rs:224: cannot find function `draw_triangle_fan` in this scope
src/ghosts.rs:449: cannot find function `draw_triangle_fan` in this scope
src/ui.rs:50: cannot find function `draw_triangle_fan` in this scope
```

**What the code does:**
```rust
draw_triangle_fan(&points, &[color; 1]);
```

**What macroquad 0.4.16 actually provides:**

There is no `draw_triangle_fan`. The compiler helpfully suggests `draw_triangle`, which draws a single triangle from three `Vec2` points. For filled polygon rendering, macroquad 0.4.x offers `draw_polygon` (which takes a `&[Vec2]` slice and a `Color`), or you can use the `tobj`/`miniquad` draw API directly.

The author appears to have invented a function name by analogy with graphics APIs that do have triangle fans (OpenGL's `glDrawArrays(GL_TRIANGLE_FAN)`, or perhaps `macroquad`'s older or third-party helpers). This function simply does not exist in the crate.

---

## Error Group 3: `AudioStream` Does Not Exist (2 errors)

```
src/sound.rs:52: cannot find type `AudioStream` in this scope
src/sound.rs:56: use of undeclared type `AudioStream`
```

**What the code does:**
```rust
fn generate_beep(_freq: f32, _duration: f32) -> AudioStream {
    AudioStream::default()
}
```

**What macroquad 0.4.16 actually provides:**

The audio type is `Sound`, not `AudioStream`. You load sounds with `load_sound(path)` which returns a `Sound`. There is no `AudioStream` type in the crate's public API.

---

## Error Group 4: `play_sound` Second Parameter (8 errors)

```
src/sound.rs:20: expected `PlaySoundParams`, found `Option<_>`
```

**What the code does:**
```rust
play_sound(generate_beep(440.0, 0.05), None);
```

**What macroquad 0.4.16 actually provides:**
```rust
pub fn play_sound(sound: Sound, params: PlaySoundParams)
```

The second argument is `PlaySoundParams` (a struct with fields like `looped: bool`, `volume: f32`), not `Option<T>`. The author assumed an optional parameter pattern that doesn't apply here.

---

## Error Group 5: Type Mismatches in `ghosts.rs` (4 errors)

### 5a: `u32` vs `usize` indexing (2 errors)

```rust
let cycle_idx = self.mode_cycle.min(mode_durations.len() - 1);  // returns usize
mode_durations[cycle_idx]  // but cycle_idx is inferred as u32 from context
```

The field `self.mode_cycle` is `u32`. The `.min()` call with `mode_durations.len() - 1` (which is `usize`) creates a type conflict. The compiler reports both the mismatched type and the inability to index a slice with `u32`.

### 5b: `f32` vs `f64` (2 errors)

```rust
let wave = if (i as f32 + wave_offset) % 2.0 < 1.0 { 3.0 } else { -3.0 };
```

The literal `2.0` is inferred as `f64` by default in Rust. Since `wave_offset` is `f32` (derived from `get_time()` which returns `f32`), the `%` operator fails because there's no `f32 % f64` implementation. The fix would be `2.0_f32` or explicit typing.

---

## Why the "Complete Working Game" Claim Was Unjustified

1. **The code was never compiled.** 27 hard errors is not a minor oversight — it means the code was never fed through `cargo check`, let alone `cargo run`.

2. **The API was hallucinated wholesale.** The errors aren't edge cases or version drift — they're fundamental misunderstandings of what functions and types exist. `draw_triangle_fan` doesn't exist. `AudioStream` doesn't exist. `clear_background` doesn't take four arguments. These aren't subtle breaking changes between minor versions; they're fabrications.

3. **The "unchanged compilation" claim is self-contradicting.** If the code compiled unchanged, there would be no errors. The claim that it "was compiled unchanged with macroquad 0.4.16 and failed" is the honest part — but presenting it as a complete working game beforehand was not.

---

## What Would Be Required to Fix (Without Rewriting)

| Problem | Required Change |
|---------|----------------|
| `clear_background(a,b,c,d)` | `clear_background(Color::new(a, b, c, d))` |
| `draw_triangle_fan(&pts, &[col;1])` | `draw_polygon(&pts, col)` or manual triangulation |
| `AudioStream` | `Sound` (and `generate_beep` would need to actually produce a `Sound`, which requires loading from bytes or a file) |
| `play_sound(sound, None)` | `play_sound(sound, PlaySoundParams { looped: false, volume: 1.0 })` |
| `u32` indexing | Cast: `cycle_idx as usize` |
| `f32`/`f64` mismatch | Annotate literals: `2.0_f32` |

The `generate_beep` function is particularly problematic — macroquad 0.4 doesn't provide a way to synthesize audio procedurally from a frequency and duration. You'd need to either load a pre-recorded WAV file or generate raw PCM bytes and use `load_sound_from_bytes`. This isn't a simple type fix; it's a missing capability that the code assumed existed.

---

## Uncertainty

I cannot verify the exact macroquad 0.4.16 API surface from memory with perfect fidelity. However, the compiler diagnostics are authoritative: they tell us definitively what doesn't exist and what signatures are expected. The errors are unambiguous about what the code got wrong. My analysis of *why* the code is wrong (hallucinated API) is an inference from the pattern of errors, but a very strong one — the errors are too numerous and too fundamental to be anything else.