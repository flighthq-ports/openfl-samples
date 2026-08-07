# What flight-hx needs for these ports to be parallel duplication

Measured against flight-hx `3ff56be`, with all 26 samples ported. 16 run clean on neko; 9 fault; 1
(`PlayingVideo`) neither faults nor proves anything.

The goal this list is written against: a Haxe sample should read as the same program as its
`ts/src/<sample>/app.ts`, statement for statement, differing only where Lime genuinely owns something
the browser owns on the other side (the window, the frame). Everything below is a place where it
currently has to do something *else*.

Ordered by how much parallelism each one buys back.

## Already delivered — thank you

- **Named Cairo entry points.** `flighthq.scene2dCairo` gives `createCairoRenderState`,
  `createCairoSurface`, `getCairoRenderStateTextureResolvers`. `RenderCairo.hx` was written to
  anticipate exactly this shape.
- **Promoted surface adapters.** `createGlSurface(window)` / `createCairoSurface(window)` mean each
  sample no longer carries its own ~80-line window adapter. Deleting our copies is queued.

---

## 1. Runtime gaps that stop a sample dead

These are not style issues; the sample cannot run at all, so parallelism is moot until they land.
Each was reached by writing the ordinary Flight call and nothing else.

| # | needed | evidence |
| --- | --- | --- |
| 1.1 | `Number.isSafeInteger` in `_Runtime`'s number namespace | `SimpleBox2D`: `_Runtime.callProperty: { isNaN, parseInt, isFinite, isInteger, parseFloat } has no method isSafeInteger` |
| 1.2 | An `AudioContext` the runtime can construct off-browser, or a host-neutral audio entry point | `PlayingSound`, `PiratePig`: `cannot construct a JavaScript global that has no portable implementation on this target` |
| 1.3 | SWF parsing that produces a populated scene on native | `NyanCat` (`createScene2DFromSwf` → root with no children) and `UsingSwfAssets` (`createScene2DSymbolFromSwf` → `findNodeByName` finds none of its named children). Both decode **without raising**, which is the harder half of the bug |
| 1.4 | `QuadBatch` on a non-browser target | `Bunnymark`: `Unsupported operation` around `createQuadBatch` / `resizeQuadBatch` / `data.transforms` |
| 1.5 | Scene3D draw path | `HelloTriangle` and `Stage3DCamera`: `Invalid call` |
| 1.6 | Bitmap ops | `UsingBitmapData`: `Invalid field access : width` |

**A free reproducer for 1.5.** `Stage3DCamera` and `Stage3DMipmap` have identical `Main.hx` apart
from one line — which texture they load. `openfl_icon_large.png` (256×256) faults 5/5;
`checkers.png` (512×512) is clean 5/5. Both power-of-two, same `createAnisotropicSampler(16)`, same
`createUnlitMaterial`, same `drawGlScene3D`. Swap the asset and the fault should follow it.

## 2. Host bindings whose absence forces a different program

This is the largest source of divergence. Each one makes the Haxe sample structurally unlike its
TypeScript twin, not just differently spelled.

### 2.1 Asset loading — affects 15 of 26 samples

`loadImageResourceFromUrl` and `loadFontFromUrl` drive `new Image()`, `img.decode()` and the FontFace
API through the JS global, so neither exists on neko. Every asset-using sample instead carries a
`LimeAssets` shim that reads through `lime.utils.Assets` and rebuilds an `ImageResource` from raw
RGBA via `createBitmap` + `createImageResourceFromBitmap`.

```haxe
// what the sample must write
final image = LimeAssets.image('images/openfl_icon_large.png');
// what parallel duplication looks like
final image = await loadImageResourceFromUrl('images/openfl_icon_large.png');
```

**Needed:** a host-neutral resource loader — either these functions backed by a registrable host, or
a `flighthq.hostLime` loader the same way `GlSurface` was promoted.

### 2.2 Preload ordering — affects 19 of 26 samples

`ts/` uses top-level `await` before building the scene. Lime preloads asynchronously and only
guarantees assets at `onPreloadComplete`, so every asset-using sample splits its construction in two:
render state in `onWindowCreate`, scene in `onPreloadComplete`. Reading an asset in `onWindowCreate`
works on neko (synchronous loads) and returns null in a browser — it cost us a false pass.

**Needed:** this is arguably Lime's shape, not flight-hx's. But if 2.1 lands as a Flight-side loader
that returns a promise the samples can `await`-equivalent on, the split disappears with it.

### 2.3 Audio and video hosts

`PlayingSound` and `PiratePig` need `AudioContext`; `PlayingVideo` needs the `<video>` element behind
`loadVideoResourceFromUrl` / `createVideoTexture`. All three are wired to the real API and left
unstubbed. See 1.2.

### 2.4 Text measurement

`TextMetrics` needs a `TextMeasureFunction`. `ts/` builds one from an offscreen 2D canvas
(`measureCtx.font = computeTextFormatFontString(fmt)` then `measureText(t).width`). Nothing portable
replaces that, so the port ships **a flat half-em placeholder** — layout runs, but the metric numbers
the sample exists to display are fabricated.

**Needed:** a shaped-advance measure function off the resolved face (what `textshaperCanvas` does in
a browser), reachable without a canvas.

### 2.5 Compositing from a bitmap source

`UsingBitmapData`'s "drawn" tile goes through `document.createElement('canvas')` → `getContext('2d')`
→ `drawImage` → `createBitmapFromCanvas`, because there is no Flight entry point that composites with
alpha and a scale from a bitmap source. The port keeps that call rather than stubbing it.

### 2.6 Window lifecycle and cursor

`createApplicationWindow` + `attachWindowResize(win, document.documentElement)` +
`attachWindowVisibility` bind to DOM elements (`UsingSwfAssets`, `PiratePig`), and `tile.ts` sets
`cursorElement.style.cursor` on hover. Ports substitute Lime's `onWindowResize` / `onWindowActivate`
and pass a `setCursor` callback backed by `window.cursor`.

**Needed:** host-neutral window-event attachment and a cursor abstraction — or an explicit statement
that these are host concerns and the divergence is expected.

## 3. API-surface friction

Small individually; together they are why a Haxe sample never quite reads like its twin.

### 3.1 Samples must reach into `flighthq._internal`

56 call sites across the tree touch `flighthq._internal.*` — a namespace whose name says not to.

| reached | why | wanted |
| --- | --- | --- |
| `_internal.backend.NativeCanvas2dContext.registerFont` | registering a bundled face (3 samples) | a public font-registration entry point |
| `_internal._Float32Array` / `_UInt16Array` / `_UInt8Array` | mesh geometry and SWF bytes | public typed-array aliases |
| `_internal._Runtime.globalValue` / `construct` / `callProperty` | reaching `AudioContext`, `document` | resolved by 1.2 / 2.5 |

### 3.2 Option structures need `cast`

16 sites read `createTexture(cast {dimension: '2d', source: image})` where `ts/` writes
`createTexture({ source: image })`. The options parameter is `Dynamic`, so a plain structure will not
unify. Typed options structures would remove both the `cast` and the redundant `dimension`.

### 3.3 Byte input

`createScene2DFromSwf` takes `_UInt8Array`, so both SWF samples copy `haxe.io.Bytes` element by
element first. Accepting `haxe.io.Bytes` directly would delete that loop.

### 3.4 Module paths

`VertexAttributeLayout` is a sub-type of `flighthq.types.MeshGeometry` rather than its own module, so
the import is not guessable from the name. Minor, but it cost a build cycle to find.

## 4. Loop semantics

`stepApplicationLoop` emits **only** `onUpdate` and `onRender`. The fixed-timestep accumulator lives
inside `startApplicationLoop`'s own rAF tick, so `app.onFixedUpdate` **never fires** when the loop is
driven from a host frame. `SimpleBox2D` therefore hand-rolls the accumulator — clamp to 250 ms, spend
in whole 1/30 s steps, cap at 8 and drop the backlog.

This one is quietly dangerous: the faithful transcription compiles clean and silently never steps the
physics.

**Needed:** `stepApplicationLoop` should honour `fixedTimeStep` / `maxUpdatesPerFrame` and emit
`onFixedUpdate`, so a host-driven loop is a drop-in for the self-driven one.

## 5. What would remain divergent, and should

Not everything should collapse. These are honest host differences:

- **Backend selection.** `ts/` picks one at build time (`render.ts` re-exports one module); Lime
  reports what it created, so `Main.hx` switches on `window.context.type`. That is Lime's model.
- **The frame.** `requestAnimationFrame` versus Lime's `update`/`render` overrides.
- **Input.** DOM listeners versus Lime's `onKeyDown` / `onMouseDown` overrides.

Those three are the irreducible glue. Everything in sections 1–4 is not.
