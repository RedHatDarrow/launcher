# Ali Glass — Project Status 11

> **Data:** 19/12/2026  
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — version 3.0  
> **Phase:** Phase 1 — visual foundation and layer-composition architecture.  
> **Milestone:** Part 1 — logical scene graph, fullscreen backdrop, and header/presentation separation.

---

## 0. Scope and evidence

This snapshot records the first implementation increment after SPEC 3.0. It deliberately does not claim that the complete offscreen group compositor is implemented or runtime-validated.

The source package used was the project archive supplied in the conversation, combined with the SPEC 3.0 documentation package. The local checkout was not accessible from this environment. The Rust toolchain (`cargo`, `rustc`, `rustfmt`) is unavailable here, so compilation, unit tests, formatting, release build, and Hyprland runtime checks have **not** been executed for this increment.

## 1. Implemented in this increment

### 1.1 Compile error reported by the user

- Removed the unused import from the old opacity primitive by retiring that implementation.
- The old `multiview_mask` field is no longer part of the compiled source path because the destination-multiply primitive has been retired. The project must still be checked with the user's exact Iced/wgpu dependency resolution.

### 1.2 Explicit logical layer graph

Added `src/compositor.rs` with:

- stable `LayerId` identifiers;
- `SceneRoot` and explicit root z-order;
- `Backdrop`, backdrop interaction region, `SheetAssemblyGroup`, `SheetSurface`, `Content`, `Header`, `Presentation`, `FolderOverlayGroup`, and `GlobalOverlayRoot` nodes;
- common properties for visibility, local opacity, coordinate space, transform, bounds, z-index, clipping, event policy, and effects;
- explicit transform/opacity/clip/visibility inheritance flags;
- optional logical anchor references, with `FolderOverlayGroup` anchored to `SheetAssemblyGroup` without inheriting its entry opacity;
- direct vs. required offscreen group composition metadata;
- mode visibility for exactly one of IconGrid, CardGrid, and ListView, with visibility inheritance declared down the presentation branch;
- placeholders for folder and global overlay layers, initially hidden;
- unit tests for deterministic root order, backdrop independence, required sheet-group isolation, header/presentation separation, presentation switching/exclusivity, folder anchoring and sibling relationship, local opacity clamping, and backdrop event policy.

The layer graph is now consulted by `main.rs` when assembling the currently rendered root widgets, so root z-order is not solely an incidental `stack!` order.

### 1.3 Fullscreen backdrop

`Backdrop::draw` now fills the complete canvas bounds with one rectangle. It no longer:

- calculates the sheet geometry;
- reads sheet shadow extents;
- constructs four rectangles around the sheet;
- excludes current or future sheet bounds.

Backdrop opacity remains calculated only from its configured opacity and its own animation progress.

### 1.4 Header and presentation separation

`ui.rs` now exposes separate `app_header` and `app_presentation` builders. The common heading/title/subtitle, search field, and mode switch belong to the header; the active IconGrid/CardGrid/ListView renderer is built separately. The visible appearance and search behavior are intended to remain unchanged; this still requires runtime verification.

---

## 2. Deliberately deferred to Part 2

### 2.1 Offscreen SheetAssemblyGroup composition

The previous `SheetOpacityMask` destination-multiply primitive has been removed from the render path and replaced by a documented retired stub in `src/opacity.rs`.

Reason: that primitive multiplied the current destination, which already contained backdrop pixels. It cannot satisfy SPEC 3.0 when the backdrop fills the output.

The layer graph marks `SheetAssemblyGroup` as `OffscreenForGroupOpacity`, but the GPU target and composite pass are **not yet implemented**. The sheet's animated group-opacity fade is therefore temporarily disabled. The following remain active:

- independent fullscreen backdrop fade;
- sheet delay;
- sheet scale/growth;
- sheet vertical settling/position;
- configured final surface opacity (`[sheet].opacity`).

This is an intentional intermediate state. Do not report full SPEC 3.0 composition acceptance until the isolated transparent target is implemented and validated.

### 2.2 Additional layers

`FolderOverlayGroup` and `GlobalOverlayRoot` exist in the logical graph as hidden extension points only. No folder UI, overlay widget, or new interaction has been implemented.

### 2.3 General animation tracks

Backdrop and sheet still have independent timing/progress channels in `animation.rs`. A general arbitrary-target animation-track scheduler for headers, individual descendants, folders, and future overlays has not yet been implemented. No unapproved timings were introduced.

---

## 3. Files changed/added

| File | Change |
|---|---|
| `src/compositor.rs` | **NEW** — logical scene graph and layer metadata. |
| `src/main.rs` | **MODIFIED** — scene graph ownership, z-order-driven root stack, header/presentation wiring, retired opacity primitive removed from render path. |
| `src/scene.rs` | **MODIFIED** — backdrop now paints one fullscreen rectangle independent of sheet geometry. |
| `src/ui.rs` | **MODIFIED** — header and active presentation split into separate builders. |
| `src/animation.rs` | **MODIFIED** — removed the sheet-opacity channel that was coupled to the invalid destination-multiply pass; retained independent backdrop/sheet timing. |
| `src/opacity.rs` | **MODIFIED** — replaced with a retirement note; no destination-multiply shader remains available for accidental reuse. |
| `docs/11_PROJECT_STATUS.md` | **NEW** — this snapshot. |

No changes were made to `Cargo.toml`, `Cargo.lock`, or `config/default.toml`. Snapshots `01` through `10` remain unchanged.

---

## 4. Validation status

| Check | Result |
|---|---|
| ZIP/tree inspection | Completed |
| Static source consistency checks | Passed: TOML parsing, expected module wiring, fullscreen-backdrop invariants, retired shader path, and `AnimationProgress` initializers. This is not a Rust compiler result. |
| `cargo fmt --check` | Not run — rustfmt unavailable |
| `cargo check` | Not run — cargo unavailable |
| `cargo test` | Not run — cargo unavailable |
| `cargo build --release` | Not run — cargo unavailable |
| Hyprland / Layer Shell runtime | Not run |
| Fullscreen backdrop screenshot test | Not run |
| Offscreen group-opacity test | Not applicable yet; Part 2 is pending |

The tests declared in `compositor.rs` and `animation.rs` are source-level test additions only; they have not been executed.

---

## 5. Next implementation increment — Part 2

1. Confirm Part 1 compiles and all unit tests pass on the user's CachyOS checkout.
2. Implement a reusable transparent GPU target for `SheetAssemblyGroup`, sized to include shadow/effect extents and recreated only when physical dimensions/scale/format change.
3. Route the sheet surface and Iced content primitives into that isolated target without including any backdrop pixels.
4. Apply group opacity once to the completed premultiplied-alpha result.
5. Composite the group over the fullscreen backdrop with correct alpha blending.
6. Ensure target contents are cleared to transparent per rendered frame, with no CPU readback and no per-frame texture allocation.
7. Add GPU/composition tests or a minimal reproducible render test for overlapping translucent children, transparent corners, sheet shadows, and backdrop visibility at group opacity 0, intermediate values, and 1.
8. Only then restore `sheet_opacity` as a real post-composition animation channel.
9. Run and document `cargo fmt --check`, `cargo check`, `cargo test`, `cargo build --release`, and the Hyprland visual acceptance tests.

Do not reintroduce the old destination-multiply primitive or the four-region backdrop workaround.

---

## 6. Current source-of-truth

- Normative requirements: `docs/ALI_GLASS_SPEC.md` version 3.0.
- Latest implementation snapshot: this `11_PROJECT_STATUS.md`.
- Previous historical state: `docs/10_PROJECT_STATUS.md` and earlier snapshots, unchanged.
- Current milestone is **Part 1 of the compositor migration**, not full SPEC 3.0 completion.
