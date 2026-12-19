# Ali Glass — Project Status 13

> **Data:** 19/12/2026  
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — version 3.0  
> **Phase:** Phase 1 — visual foundation and layer-composition architecture.  
> **Milestone:** Renderer extension strategy narrowed to the exact `iced_wgpu 0.14.0` backend. Implementation is blocked until its exact published source package is supplied to the editing workspace.

---

## 0. Scope and evidence

This snapshot records the follow-up investigation after the user's request to prioritize established APIs and minimize long-term maintenance.

The application source available for this step is the Part 1 source tree validated by the user (`cargo check`, `cargo build --release`, and 26/26 tests passed). The dependency source directory from the user's Cargo registry was not included in the project archive and is not available in the editing environment. No renderer code was changed in this increment.

## 1. Findings confirmed against Iced 0.14.0 source

### 1.1 The application's renderer is the concrete wgpu renderer

The project's enabled Iced features select `iced_wgpu::Renderer` as `iced::Renderer`; the tiny-skia fallback feature is not enabled. This allows a narrow integration at the concrete renderer boundary without changing the Layer Shell event loop or introducing a second renderer backend.

### 1.2 Existing layer recording can be reused

`iced_wgpu::Renderer` records drawing through `iced_graphics::layer::Stack<iced_wgpu::Layer>`.

The existing stack already provides ordered recording boundaries through `push_clip` / `pop_clip`. Each `iced_wgpu::Layer` stores all current Iced draw categories:

- quads;
- triangle meshes;
- custom primitives;
- images and SVG;
- text.

The renderer later processes these recorded layers in order. This is a better foundation than inventing another widget renderer or translating the UI to Canvas.

### 1.3 Existing layer merging needs a group boundary guard

`iced_graphics::layer::Stack::merge()` merges adjacent candidate layers when their clip bounds match and their primitive sublayer ranges do not overlap. `iced_wgpu::Layer::merge()` appends all five draw categories.

For opacity groups, a layer must not be merged across different group paths. The renderer extension must preserve a group-path identifier on each recorded layer and make a cross-group merge a no-op that leaves the source layer intact (or implement an equivalent explicit guard in the stack). Same-group layers may continue to use the existing batching optimization.

### 1.4 Iced Core does not provide group opacity

The public `iced_core::Renderer` API provides clipping and transformation scopes, but no visual group-opacity scope. The renderer-level begin/end group methods therefore need to be added to the concrete wgpu renderer and called by a small custom wrapper widget using Iced's advanced widget API.

This keeps ordinary child widgets responsible for layout, events, text, images, SVG, Canvas geometry, and accessibility/interaction behavior. The wrapper only establishes the composition boundary during drawing.

## 2. Selected implementation shape

Preserve the single fullscreen Wayland surface required by the current SPEC 3.0 preference. Do not use the staging Wayland alpha-modifier protocol as the primary rendering path, and do not introduce a second layer-shell surface for the sheet.

Use the existing Iced recording stack and make a narrowly scoped patch to the exact `iced_wgpu 0.14.0` crate:

1. Add a renderer group stack and public begin/end group-opacity methods.
2. Force a recording-layer boundary when entering and leaving a group.
3. Stamp each recorded layer with its active nested group path and group parameters.
4. Preserve all descendant draw categories in their original recorded layer.
5. Prevent Iced's batch-merging optimization from combining layers across different group paths.
6. In the renderer's existing render loop, route a group's recorded layers into a reusable transparent GPU target; nested paths must create nested composition scopes.
7. At group exit, composite the completed target into its parent target with the group opacity applied once.
8. Keep the backdrop on the root target, outside `SheetAssemblyGroup`.
9. Reuse target textures and recreate them only when device, format, dimensions, or scale require it.
10. Keep all pixel processing on the GPU; no screenshot/readback path and no per-frame texture allocations.

The app-side API should be a minimal custom widget around `SheetAssemblyGroup`. It must delegate layout, event handling, mouse interaction, operations, and child drawing to its child, adding only the renderer group boundary during the draw phase.

## 3. Maintenance boundary

The least invasive route currently identified is:

- keep Iced Core unchanged;
- keep `iced_layershell` unchanged;
- keep `wgpu 27.0.1` unchanged;
- patch only `iced_wgpu 0.14.0`, matching the version already selected by `Cargo.lock`;
- use the existing Iced layer stack, GPU device, queue, pipelines, and render lifecycle;
- keep the patch small, documented against the upstream 0.14.0 source, and isolated under `vendor/iced_wgpu/`.

This is still a maintained downstream patch, but it is substantially narrower than forking the Iced workspace or replacing the renderer. No new Wayland protocol dependency is required.

## 4. Required source input before implementation

The exact `iced_wgpu 0.14.0` registry source package is required to produce a reproducible vendor patch while preserving the upstream Cargo manifest, source modules, license, and provenance.

It can be packaged from the user's machine with:

```bash
crate_dir="$(find "${CARGO_HOME:-$HOME/.cargo}/registry/src" \
  -maxdepth 2 -type d -name 'iced_wgpu-0.14.0' -print -quit)"

if [ -z "$crate_dir" ]; then
  printf '%s\n' 'iced_wgpu-0.14.0 was not found in the Cargo registry cache.' >&2
  exit 1
fi

tar -C "$(dirname "$crate_dir")" \
  -czf "$HOME/iced_wgpu-0.14.0-source.tar.gz" \
  "$(basename "$crate_dir")"
```

Upload `iced_wgpu-0.14.0-source.tar.gz` to the conversation. The archive should be the unmodified published crate source from the Cargo registry cache; do not edit it before packaging.

## 5. Implementation and acceptance requirements

The renderer patch must not be considered complete until it demonstrates:

- group opacity 0, intermediate, and 1;
- backdrop pixels unchanged at all group-opacity values;
- correct composition of translucent overlapping children;
- transparent target corners;
- sheet surface, border/highlight, shadows, text, images/SVG, Canvas meshes, and custom primitives inside one group;
- nested clipping and nested group boundaries;
- target reuse across animation frames;
- correct target recreation on resize/output-scale changes;
- no CPU pixel readback;
- no per-frame texture allocation;
- no child event/layout regression.

Only after those tests pass should the sheet group-opacity animation be restored.

## 6. Validation state

| Check | Result |
|---|---|
| Part 1 `cargo check` | Passed in user's checkout |
| Part 1 `cargo test` | 26 passed, 0 failed |
| Part 1 `cargo build --release` | Passed in user's checkout |
| `cargo fmt --check` | Not reported |
| Renderer source inspection | Confirmed against upstream Iced 0.14.0 source |
| Renderer patch | Not implemented — exact crate source not present in editing workspace |
| GPU composition tests | Not implemented |
| Hyprland runtime acceptance | Not reported |

No claim is made that group opacity or the renderer extension is implemented.

## 7. Files changed/added in this increment

| File | Change |
|---|---|
| `docs/13_PROJECT_STATUS.md` | **NEW** — records the narrowed renderer integration strategy, upstream API findings, and the exact source package needed to implement it safely. |

No Rust source, dependency versions, `Cargo.toml`, `Cargo.lock`, SPEC, or configuration values were changed. Historical STATUS snapshots remain unchanged.

---

## 8. Current source of truth

- Normative requirements: `docs/ALI_GLASS_SPEC.md` version 3.0.
- Latest implementation snapshot: `docs/13_PROJECT_STATUS.md`.
- Latest user-validated implementation: Part 1, with `cargo check`, `cargo build --release`, and 26/26 tests passing.
- `SheetAssemblyGroup` post-composition opacity remains unimplemented.
- Next action: obtain the unmodified `iced_wgpu 0.14.0` source archive, then implement and test the isolated renderer patch.
