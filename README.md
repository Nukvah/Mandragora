# Mandragora

A fast vector editor written in Rust.

**Status: skeleton.** The window, panels and canvas exist, and the canvas draws a
hard-coded sample document on the GPU. Every tool, menu entry and panel action
is a placeholder that says "not implemented yet". Real features get added one
module at a time.

## Stack

| Part | Crate | Why |
|---|---|---|
| App shell and panels | [egui / eframe](https://github.com/emilk/egui) 0.38 | Mature, cross-platform, plain UI |
| GPU access | [wgpu](https://wgpu.rs) 30 | Shared by egui and the canvas renderer |
| Canvas rendering | [Vello](https://github.com/linebender/vello) 0.12 | GPU compute 2D renderer for paths |
| Geometry | [kurbo](https://github.com/linebender/kurbo) 0.13 | Bézier paths, shapes, affine transforms |

## Layout

```
crates/
  doc/      mandragora-doc     Document model: artboard, layers, items, styles.
                               history.rs (undo) and io.rs (open/save/export) are stubs.
  render/   mandragora-render  DocumentRenderer trait, Vello backend, viewport math,
                               offscreen canvas texture. GPU smoke test in tests/.
  tools/    mandragora-tools   ToolKind list, Tool trait, ToolBox. Every tool is a placeholder.
  app/      mandragora         eframe app: menu bar, tool palette, layers, properties,
                               status bar, and the canvas widget that shows the render.
                               fonts.rs embeds the UI font (Funnel Sans, in assets/fonts/).
```

The canvas renders into an offscreen texture only when something changed, and
egui shows that texture as an image. The renderer sits behind the
`DocumentRenderer` trait, so it can be swapped later without touching tools or UI.

## Running

```sh
cargo run --release -p mandragora
```

Linux needs the usual windowing libraries (`libxkbcommon-x11`, `libwayland`,
X11 libs) and a Vulkan driver. Vello needs compute shaders, so the canvas shows
an error message if the GPU backend doesn't support them.

### Windows

Needs Rust with the MSVC toolchain (from [rustup](https://rustup.rs)) and the
Visual Studio C++ build tools. The repository root has scripts for building and
running; the `.cmd` versions work from `cmd`, Explorer or PowerShell even where
running `.ps1` scripts is not allowed.

```powershell
.\run.cmd              # build if needed and run (debug)
.\run.cmd -Release     # optimized build, the one to use for real work
.\build.cmd            # build only (debug); add -Release for the optimized build
.\build.cmd -Test      # run the tests
```

`run.ps1` and `build.ps1` take the same switches, and any other arguments are
passed on to cargo.

### Tests and lints

```sh
cargo test        # unit tests + GPU smoke test (skipped when no GPU is present)
cargo clippy --all-targets
```

## Module roadmap

Each line becomes its own step and pull request.

- [x] Skeleton: window, panels, Vello canvas with a sample document
- [ ] View: pan (Hand), zoom (Zoom, wheel, pinch), fit to artboard
- [ ] Selection tool: hit testing, bounding box, move
- [ ] Undo / redo history
- [ ] Rectangle and Ellipse tools
- [ ] Pen tool and Direct Selection (anchor and handle editing)
- [ ] Pencil tool (freehand with curve fitting)
- [ ] Fill and stroke editing in the Properties panel
- [ ] Layers: create, reorder, hide, lock
- [ ] File format, SVG import/export, PNG export
- [ ] Type tool

## License

Mandragora's code is licensed under MIT or Apache-2.0, at your option.

The UI font, [Funnel Sans](https://github.com/Dicotype/Funnel), is embedded from
`crates/app/assets/fonts/` and is licensed separately under the SIL Open Font
License 1.1 (`crates/app/assets/fonts/OFL.txt`).
