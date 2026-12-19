# Ali Glass — Project Status 12

> **Data:** 19/12/2026  
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — version 3.0  
> **Phase:** Phase 1 — visual foundation and layer-composition architecture.  
> **Milestone:** Part 1 validated by the user; Part 2 renderer architecture investigated and implementation route selected, but group composition is not yet implemented.

---

## 0. Scope and evidence

This snapshot records the user's build/test results for implementation Part 1 and the technical investigation of the next increment: post-composition opacity for `SheetAssemblyGroup`.

The user's checkout is `~/pessoal/github/launcher`, branch `fade_composition`.

The source tree reviewed for this investigation is the same Part 1 tree delivered in `ali-glass-implementation-part1.zip`. The user's command output is the authoritative build evidence for that checkout.

## 1. Part 1 validation reported by the user

The user ran:

- `cargo check` — completed successfully;
- `cargo test` — **26 passed, 0 failed, 0 ignored**;
- `cargo build --release` — completed successfully.

All 26 unit tests passed, including the compositor tests for:

- fullscreen backdrop independence from the sheet;
- deterministic root order;
- explicit separation of header and presentation renderers;
- exclusive visibility of the selected presentation mode;
- folder overlay sibling/anchor behavior;
- group-opacity isolation requirement metadata;
- local opacity clamping;
- independent backdrop/sheet timing and sheet delay.

`cargo fmt --check` was not included in the user's report. No Hyprland runtime screenshot or visual acceptance result has been reported yet.

The user's build output contained one compiler warning: unused import `Size` in `src/scene.rs`. This snapshot removes that import. The cleanup is trivial but has not been recompiled after removal in this environment.

## 2. Current implementation state after Part 1

Implemented and compiler/test-validated by the user:

- logical scene graph and explicit root order;
- fullscreen backdrop independent of sheet geometry;
- independent backdrop fade and sheet delay/growth;
- distinct header and presentation builders;
- one active presentation renderer among IconGrid, CardGrid, and ListView;
- folder and global-overlay extension points in the logical graph.

Still deliberately absent:

- post-composition opacity for `SheetAssemblyGroup`;
- offscreen GPU target for the sheet group;
- folder UI and global overlay widgets;
- arbitrary per-layer animation-track scheduler.

The backdrop no longer excludes the sheet region. The old destination-multiply shader remains retired. The sheet's animated group-opacity fade remains disabled until a correct composition mechanism exists. Do not mark SPEC 3.0 composition complete yet.

## 3. Part 2 API investigation

### 3.1 Iced clipping is not group composition

The Iced renderer's `with_layer` scope is used for clipping. It does not create a post-composition alpha group or expose a completed descendant subtree as a texture.

### 3.2 A custom GPU primitive is not sufficient by itself

`iced_wgpu::Primitive` provides `prepare`, `draw`, and `render` hooks. Its complex `render` path receives a command encoder and the current target texture view. It can render a custom primitive into a target, but it does not automatically capture the following Iced widget batches or redirect those batches into a group target.

Therefore, adding another ordinary shader primitive to `src/opacity.rs` would not solve the problem. It would still operate on the active target or on its own content, not on the entire Iced subtree.

### 3.3 Screenshot/readback is rejected

`iced_wgpu::Renderer::screenshot()` renders to an offscreen buffer and returns RGBA bytes to the CPU. This is not suitable for the animation path because SPEC 3.0 requires no CPU readback for group composition.

### 3.4 Wayland surface alpha is an alternative, not the selected architecture

The staging protocol `wp_alpha_modifier_v1` provides a compositor-side alpha multiplier for an entire `wl_surface`. The Wayland Explorer's current compositor table lists support in Hyprland 0.57.2, but not in every compositor supported by this project.

Using it for the sheet while keeping the backdrop independent would require at least two Wayland surfaces. That conflicts with the current SPEC preference for one fullscreen transparent surface and would make the primary composition path compositor-dependent. It is not selected for the main implementation.

## 4. Technical decision for Part 2

Preserve the single-surface architecture and implement a renderer-level group-composition extension for the Iced/wgpu path.

The implementation is expected to:

1. Pin the exact upstream Iced/wgpu source version corresponding to the current dependency lockfile before modifying it.
2. Introduce explicit begin/end composition-group commands in the renderer's ordered drawing stream, or an equivalent renderer-level API.
3. Keep all descendant draw batches inside the group, including quads, text, images, SVG, canvas geometry, and custom primitives.
4. Preserve nested clipping and z-order while redirecting the group to a reusable transparent target.
5. Include sheet shadow/effect extents in the target bounds.
6. Clear the target transparently each rendered frame.
7. Apply group opacity once to the completed premultiplied-alpha result.
8. Composite that result over the fullscreen backdrop.
9. Recreate the target only when its physical dimensions, format, or GPU device changes.
10. Avoid CPU readback and per-frame texture allocation.

This is a renderer integration, not a standalone fragment shader. The standard Iced widget tree and existing UI behavior should be preserved; the renderer extension must not require rewriting the app presentation as a custom canvas.

### Acceptance requirements

Before restoring the sheet group-opacity animation, tests and runtime validation must cover:

- overlapping opaque and translucent descendants;
- transparent corners and pixels;
- sheet surface, content, border highlight, and shadows in one group;
- group opacity at 0, an intermediate value, and 1;
- backdrop pixels unchanged at every sheet opacity;
- nested clip regions;
- text, images/SVG, canvas and custom primitives;
- resize/output-scale changes and target reuse;
- zero CPU pixel readback and no frame-by-frame target allocation.

If the renderer extension cannot preserve all existing Iced draw paths, stop and revise the design rather than silently dropping a widget category.

## 5. Validation state

| Check | Result |
|---|---|
| `cargo check` Part 1 | Passed in user's checkout |
| `cargo test` Part 1 | 26 passed, 0 failed |
| `cargo build --release` Part 1 | Passed in user's checkout |
| `cargo fmt --check` | Not reported |
| `cargo check` after unused-import cleanup | Not run |
| Hyprland visual acceptance | Not reported |
| Offscreen group composition | Not implemented |
| GPU composition acceptance tests | Not implemented |

The Rust toolchain is not installed in this analysis environment. No claim is made that the unimplemented Part 2 renderer extension compiles or works.

## 6. Files changed/added in this increment

| File | Change |
|---|---|
| `src/scene.rs` | Removed the unused `Size` import reported by the user. |
| `docs/12_PROJECT_STATUS.md` | **NEW** — records Part 1 validation and the renderer-level decision for Part 2. |

No changes were made to `Cargo.toml`, `Cargo.lock`, the SPEC, the configuration schema, or the Part 1 rendering behavior. Historical STATUS snapshots remain unchanged.

## 7. Next implementation increment

1. Vendor or patch the exact `iced_wgpu` source version selected by `Cargo.lock`, retaining its license and upstream provenance.
2. Trace the renderer's actual ordered batch/layer flush path and implement a group boundary mechanism without losing existing draw categories.
3. Add a small renderer-level test/demo that composes overlapping translucent items into a reusable transparent target and multiplies the finished group alpha exactly once.
4. Wire the new group API to `SheetAssemblyGroup` while keeping BackdropLayer outside it.
5. Restore the sheet opacity animation only after the GPU composition tests pass.
6. Run `cargo fmt --check`, `cargo check`, `cargo test`, and `cargo build --release` in the user's CachyOS checkout.
7. Perform Hyprland runtime acceptance and inspect the 0/partial/1 opacity frames.

The official API references checked during this investigation:

- Iced renderer clipping API: <https://docs.iced.rs/iced_core/renderer/trait.Renderer.html>
- Iced wgpu primitive API: <https://docs.iced.rs/iced_wgpu/primitive/trait.Primitive.html>
- Iced wgpu renderer API: <https://docs.iced.rs/iced_wgpu/struct.Renderer.html>
- Wayland alpha modifier protocol: <https://wayland.app/protocols/alpha-modifier-v1>

---

## 8. Current source of truth

- Normative requirements: `docs/ALI_GLASS_SPEC.md` version 3.0.
- Latest development position: this `12_PROJECT_STATUS.md`.
- Latest implementation increment: `docs/11_PROJECT_STATUS.md`, with user-reported build/test validation recorded here.
- The logical layer graph and fullscreen backdrop are implemented; `SheetAssemblyGroup` post-composition opacity remains the next major technical task.
