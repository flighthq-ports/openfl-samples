# Rust port

Four of the samples in `ts/`, running natively on Flight's Rust crates: a winit window, drawn with
wgpu. This is a small set on purpose. Each sample covers something the others do not:

| Sample | What it exercises |
| --- | --- |
| `displaying-a-bitmap` | window, PNG decoding, one sprite |
| `bunnymark` | `QuadBatch` throughput, raw pointer input |
| `nyan-cat` | SWF import, deflate, embedded bitmaps, timeline playback |
| `pirate-pig` | hit testing, tweens, text, resizing, sound |

## Run

```sh
cd rs
cargo run --release -p nyan-cat
cargo run --release -p pirate-pig --features sound   # also needs CMake and a C compiler, to build SDL
cargo run -p nyan-cat -- --capture out.png 1000      # no window: render the frame at 1000 ms
```

Cargo downloads Flight and every other dependency; the first build takes several minutes.

### Windows

Install the Visual Studio C++ build tools with a Windows SDK, and build from PowerShell. Git Bash has
its own `link` command, which can be picked up instead of Microsoft's linker.

Visual Studio includes CMake but does not put it on `PATH`. For `--features sound`, either install CMake
separately or add the copy under `Common7IDECommonExtensionsMicrosoftCMakeCMakein`.

## Test

```sh
cargo test
```

Each sample renders offscreen and fails if the frame comes out blank, which is how a missing decoder
or renderer shows up: no error, only the background. The tests need a GPU adapter; a software one
such as Mesa's lavapipe is enough.

## Layout

Each sample is one crate, named after its `ts/src/` directory. `stage/` is shared: it supplies what
a browser gives the web samples (window, frame loop, pointer input, PNG decoding), plus the offscreen
renderer. Assets are compiled in from `../assets/`.

## Flight version

`Cargo.toml` pins every Flight crate to one commit. The SDK is on crates.io, but the `flight-host-*`
crates these samples need are not yet, and the two sources cannot be mixed. To move to a newer
Flight, change every `rev` together and run the tests.

## Differences from `ts/`

Flight rasterizes texture-filled shapes and `TextLabel` through a 2D canvas, and no native host
provides one. Both draw nothing, without an error, so:

- `nyan-cat` adds a sprite to each texture-filled shape in the timeline.
- `pirate-pig` draws its score with `BitmapText`.

`bunnymark` shows its bunny count and frame rate in the title bar rather than in an overlay, and
`pirate-pig` does not change the mouse cursor over tiles.
