# flight-hx wishlist

Written from porting all 26 `ts/` samples to Haxe/Lime. Measured against flight-hx `a2c84a42`.

The runtime evidence cited below (`Invalid call`, the SWF empty scene, `Unsupported operation`,
`isSafeInteger`) was gathered at `3ff56be`, the last commit where our neko binaries ran. At `868fc2e`
they no longer load — our builds stop emitting `lime.ndll` beside the `.n`, so every binary dies with
`module.c(560) : Stack check failed for function scope`. That is a packaging problem on our side, not
an upstream one: flight-hx's own `examples/shapes` still emits its `lime.ndll` and still loads.

The goal every item is written against: a Haxe sample should read as the same program as its
`ts/src/<sample>/app.ts`, differing only where Lime genuinely owns something the browser owns — the
window, the frame, input. Anything else it has to do differently is a gap.

Two kinds of ask here, deliberately separated: **bugs**, where something is inconsistent or broken;
and **host surface**, where nothing is broken but the sample has to reach outside the published API
to get its job done.

---

## Already landed — worth saying

- **Named Cairo entry points** (`flighthq.scene2dCairo`): `createCairoRenderState`,
  `createCairoSurface`, `getCairoRenderStateTextureResolvers`.
- **Promoted surface adapters**: `createGlSurface` / `createCairoSurface`. These let us delete a
  hand-written window adapter that had been copied into all 26 projects — including the reflective
  `width`/`height` trap, which is now yours to carry rather than ours to re-derive.
- **`LimeCursor`** (`createLimeCursorBackend`): the cursor abstraction two samples needed.
- **The typing work.** Across `generated/`: `:Dynamic` 34,292 → 5,227 (−85%), `_Runtime.field`
  18,343 → 10,227 (−44%). Typed option structures (`CreateTextureOptions`) remove a `cast` we had at
  16 call sites.
- **`constrain generic any arguments`**, which fixed `defaultGlShapeCommands` not satisfying
  `registerGlShapeCommands`. That is the exemplar for section A below.
- **`LimeAudio.createLimeAudioContext()`** — closes the audio half of C1. A node-graph emulation over
  `lime.media.AudioSource` natively, a real context on js.
- **`LimeLoop.createLimeLoopBackend(application)`** — the `setLoopBackend` seam. See C5, which this
  turns from an upstream ask into work on our side.
- **Real cairo text metrics** — closes C3. `TextMetrics` can drop its fabricated placeholder.

---

## A. Bugs — the generated surface contradicting itself

These are the cheapest and highest-value: an exported value that does not satisfy an exported type,
or canonical usage the types reject. Each blocks samples that are otherwise complete.

### A1. `physics2DMouseJointSolver` does not satisfy `Physics2DJointSolver`

It has `clearAccumulatedImpulses`; the type wants `scaleAccumulatedImpulses`. Its siblings
(`physics2DPrismaticJointSolver`, `…Revolute…`, `…Wheel…`) all have the latter. The compiler even
suggests the swap.

You already work around it internally —
`generated/flighthq/physics2d/RegisterBuiltInPhysics2DJointSolvers.hx:32` passes
`(cast physics2DMouseJointSolver)`. A sample cannot, and should not have to.

**Blocks:** `SimpleBox2D`.

### A2. Tween property bags reject canonical usage

```haxe
createTween(manager, circle, duration, {x: targetX, y: targetY}, {ease: easeOutQuadratic});
// { y : Float, x : Float } has extra field y
```

`circle` is a `Shape`, which has `x` and `y`. This is the exact call `ts/` makes. `NumericProps<T>`
appears to be resolving to something narrower than "the numeric fields of `T`".

**Blocks:** `ActuateExample`, `AddingAnimation` — and would hit any sample tweening position, alpha
or scale, which is most of them.

## B. Bugs — runtime

All reached by writing the ordinary Flight call and nothing else. No stubs, no workarounds.

| # | fault | sample | note |
| --- | --- | --- | --- |
| B1 | `Invalid call` | `HelloTriangle`, `Stage3DCamera` | see the reproducer below |
| B2 | SWF decodes without raising, yields an empty scene | `NyanCat` (`createScene2DFromSwf` → root with no children), `UsingSwfAssets` (`createScene2DSymbolFromSwf` → `findNodeByName` finds none of its named children) | two entry points, two files, same symptom |
| B3 | `Unsupported operation` | `Bunnymark` | `createQuadBatch` / `resizeQuadBatch` / `data.transforms` |
| B4 | `Invalid field access : width` | `UsingBitmapData` | in the bitmap ops |
| B5 | `Number.isSafeInteger` missing from the runtime's number namespace | `SimpleBox2D` | the shim has `isNaN`/`parseInt`/`isFinite`/`isInteger`/`parseFloat` |

**A one-variable reproducer for B1.** `Stage3DCamera` and `Stage3DMipmap` have identical `Main.hx`
apart from which texture they load — `openfl_icon_large.png` (256×256) versus `checkers.png`
(512×512), both power-of-two. Same `createAnisotropicSampler(16)`, same `createUnlitMaterial`, same
`drawGlScene3D`. The 256×256 one faults on every run; the 512×512 one is clean on every run.
Swapping the asset should move the fault.

`Invalid call` has become the single dominant runtime failure — one fix there may clear four samples.

## C. Host surface — so a sample inherits a consistent API

Nothing here is broken. These are places where the published API stops short and the sample has to
reach past it, which is what makes a Haxe sample structurally unlike its TypeScript twin.

`GlSurface`, `CairoSurface` and `LimeCursor` are the pattern to follow: a named `create*` in
`hostLime`, returning the type the Flight entry point already expects.

### C1. Host entry points for the globals that were removed — now urgent

`_Runtime.globalValue` is gone. That is the right direction, but it was the only way to reach
`AudioContext` and `document`, so four samples went from *failing at runtime* to *impossible to
write*:

| needed | for |
| --- | --- |
| ~~audio host~~ — **landed** as `LimeAudio.createLimeAudioContext()` | `PlayingSound`, `PiratePig` |
| video host (the `<video>` element behind `loadVideoResourceFromUrl` / `createVideoTexture`) | `PlayingVideo` |
| composite-from-bitmap with alpha and scale, so a sample never needs a 2D canvas | `UsingBitmapData` |

### C2. Host-neutral resource loading — the last shim in this tree

`loadImageResourceFromUrl` and `loadFontFromUrl` drive `new Image()` and the FontFace API through
the JS global. Every asset-using sample therefore carries `LimeAssets`, which reads through
`lime.utils.Assets` and rebuilds an `ImageResource` from raw RGBA.

41 files use it. It is now the **only** locally-authored shim left in the tree — everything else is
either a real port or your entry points. One `hostLime` loader retires it.

It would also close a structural difference: `ts/` builds its scene after a top-level `await`, while
19 of 26 Haxe samples split construction across `onWindowCreate` and `onPreloadComplete`.

### C3. ~~A portable `TextMeasureFunction`~~ — landed

`NativeCanvas2dContext.measureText` now returns real cairo text extents. `TextMetrics` still ships
its flat half-em placeholder and should be rewritten against the real measure.

### C4. Public escapes for things we reach into `_internal` for

56 call sites across this tree touch `flighthq._internal.*`, a namespace whose name says not to:

| reached | wanted |
| --- | --- |
| `_internal.backend.NativeCanvas2dContext.registerFont` | a public font-registration entry point (3 samples) |
| `_internal._Float32Array` / `_UInt16Array` / `_UInt8Array` | public typed-array aliases; mesh geometry and SWF bytes both need them |
| `_internal._Runtime.globalValue` / `construct` | resolved by C1 |
| `_internal._Union2<RenderEffect, Adjustment>` | a public alias; `GLSLBitmap` has to name it to type its effect list |

### C5. ~~`stepApplicationLoop` should honour the fixed timestep~~ — withdrawn, our bug

This ask was wrong, and `agents/host-seams.md` says why: `stepApplicationLoop` is documented upstream
as an explicit-delta driver that bypasses fixed-step accumulation **by design**. Asking it to run the
accumulator would break its contract.

The correct shape was always `setLoopBackend` + `startApplicationLoop`, and
`LimeLoop.createLimeLoopBackend` now supplies exactly that. `SimpleBox2D` hand-rolling an accumulator
is our workaround to delete, not an upstream gap.

The observation underneath it still stands as a documentation point: a faithful transcription that
wires `app.onFixedUpdate` and drives the loop with `stepApplicationLoop` compiles clean and silently
never steps. Worth a sentence in the `stepApplicationLoop` docs.

### C6. Smaller consistency items

- **`createGlSurface` / `createCairoSurface` are not in the `Sdk` facade.** Zero hits in
  `generated/flighthq/sdk/Sdk.hx`, so call sites name the packages in full while everything else
  comes from `import flighthq.sdk.Sdk.*`.
- **SWF entry points take `_UInt8Array`.** Both SWF samples copy `haxe.io.Bytes` element by element
  first. Accepting `haxe.io.Bytes` deletes that loop.
- **`VertexAttributeLayout` is a sub-type of `flighthq.types.MeshGeometry`**, so the import is not
  guessable from the name.
- **Window lifecycle.** `createApplicationWindow` + `attachWindowResize(win, document.documentElement)`
  + `attachWindowVisibility` bind to DOM elements. `LimeCursor` set the precedent for what the
  host-neutral version looks like.

## D. What should stay different

Not everything should collapse, and this list should not be read as "make Lime disappear":

- **Backend selection.** `ts/` picks one at build time (`render.ts` re-exports a single module); Lime
  reports the context it created, so `Main.hx` switches on `window.context.type`.
- **The frame.** `requestAnimationFrame` versus Lime's `update` / `render` overrides.
- **Input.** DOM listeners versus Lime's `onKeyDown` / `onMouseDown` overrides.

Those three are the irreducible glue. Sections A through C are not.
