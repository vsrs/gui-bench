# rwg

The dependency is pinned to rwg 0.1.2 on crates.io. The application uses
stable Rust 1.98 or later. Its toolchain override applies only in this
directory. Build from the repository root with the usual Linux prerequisites
for gui-bench and rwg (including Wayland, EGL, Fontconfig, FreeType,
HarfBuzz, xkbcommon and the GBM development files).

```sh
just build-app rwg
just quick --frameworks rwg
```

For a comparison, build the other apps on the same host and run them in
one matrix. Use the same CPU governor and display settings for every cell.

```sh
just build-app zgui
just build-app gpui-kit
just run --frameworks rwg,zgui,gpui-kit
```

The measured binary uses Wayland for windowing, OpenGL for rendering and
EGL for context management. Set RWG_GL_TRACE=1 for
a diagnostic run and check the app log for the renderer. Software rendering
is useful for verification. Keep those runs separate from GPU results.

## Implementation

- The app uses shared/dashboard.rs for data and queries. A native Rust ES
  module exposes the order store, messages, chart and metrics to JSX
  components. The module script is embedded as bytecode in release builds.
  All matching orders are real keyed DOM rows. The live timer updates the
  metrics separately from the CSS spinner animation.
- The list uses a native virtual table. Eight named templates cover the
  repeating avatar and status colors. The Rust data source sorts the full
  index vector with list_order and materializes only requested ranges.
- The menu and switches are described in IDIOMS.md. The runner sets
  `RWG_GUI_BENCH=1` for rwg so the entire Wayland surface matches the
  measured viewport. Launching the app directly uses a standard title bar.

For an interactive preview from apps/rwg, run
`cargo run --locked -- --scenario app --rows 300` on Wayland or
`cargo run --locked --features rwg/x11 -- --scenario app --rows 300` on X11.

Run `cargo test --locked` in apps/rwg for the shared tests and headless
input checks. With an X11 display, `RWG_SNAPSHOT=1 cargo test --locked
-- --test-threads=1` also saves raw 1280x800 RGBA frames under target/.
The test-only X11 feature provides the Linux snapshot API.

For the optional size-only build, install the same newer nightly as the
Lorelei app with `rustup toolchain install nightly-2026-10-17 --component rust-src`.
The size recipe uses this toolchain for the unstable build-std flag.

## Optional dashboard builds

The runner accepts two additional names with `--scenarios app`. Both
use the same dashboard. Each metric value is a fixed-size strong element
with a Rust behavior that paints its accessible label. The Live timer
updates those four labels without laying out the orders again. Both
builds create all message cards in Rust on each visit. The name and time
share one line and the message wraps in a normal inline layout.

- `rwg-native` creates a real keyed DOM element with its own Rust behavior
  for every matching order. Each element has a layout box, CSS hover and
  an accessible label. Its cells are painted parts without separate DOM
  nodes or text selection. All rows enter the display list, including
  off-screen rows. The default `rwg` build retains individual DOM cells.
- `rwg-virtual` uses a single host with the full scroll extent. Its Rust
  behavior paints visible orders using CSS virtual parts. The runner's
  element counts describe the equivalent workload. This experiment
  falls outside the all-real-elements rule for the app comparison.

These builds need an RWG checkout with native child insertion and
reordering and viewport geometry for behaviors. The published 0.1.2
supports the default build. To compare all three on the same engine,
use a disposable checkout of gui-bench since Cargo updates the lockfile.
Set RWG_CRATE to the absolute path of the checkout's crates/rwg directory.

```sh
cd apps/rwg
patch="patch.crates-io.rwg.path='$RWG_CRATE'"
cargo build --release --config "$patch"
cargo build --release --config "$patch" --features native --target-dir target/native
cargo build --release --config "$patch" --features virtual-parts --target-dir target/virtual
cd ../../runner
cargo run --release -- --scenarios app --frameworks rwg,rwg-native,rwg-virtual \
  --rows 30,100,300,1000 --quick --keep-latest
```
