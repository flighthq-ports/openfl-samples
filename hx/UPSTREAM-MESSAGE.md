# For flight-hx

From porting all 26 `openfl-samples` to Haxe/Lime. Measured at flight-hx `6152b997`, neko target:
**16 of 26 compile, 11 of those 16 run clean.**

Everything below was reached by writing the ordinary Flight call and nothing else — no stubs, no
casts around a type, no workarounds. Where we did work around something, it is called out as ours.

## First, what landed and what it bought

The host-seam campaign is visibly working from down here. `GlSurface` and `CairoSurface` let us
delete a hand-written window adapter that had been copied into all 26 projects — including the
reflective `width`/`height` trap, which is now yours to carry rather than ours to re-derive. The
named Cairo surface, `LimeCursor`, `LimeAudio`, `LimeLoop` and real `measureText` between them
unblock four adoption jobs on our side that we are starting now.

The typing work is the big one: across `generated/`, `:Dynamic` 34,292 → 5,227 and `_Runtime.field`
18,343 → 10,227. `constrain generic any arguments` is the model fix — an exported value that did not
satisfy the exported function consuming it, found and closed in one commit.

Also: your `agents/host-seams.md` corrected one of our asks. We had reported `stepApplicationLoop`
not running the fixed-step accumulator as a bug; it is documented as an explicit-delta driver that
bypasses accumulation by design. Withdrawn — that was our misuse, and `LimeLoop` is the answer.

## Two type bugs, both cheap, both blocking otherwise-complete samples

### 1. `physics2DMouseJointSolver` does not satisfy `Physics2DJointSolver`

It exports `clearAccumulatedImpulses`; the type wants `scaleAccumulatedImpulses`. Its three siblings
(`physics2DPrismaticJointSolver`, `…Revolute…`, `…Wheel…`) all have the latter. The compiler suggests
the swap.

You already work around it internally —
`generated/flighthq/physics2d/RegisterBuiltInPhysics2DJointSolvers.hx:32` passes
`(cast physics2DMouseJointSolver)`. A sample cannot, and should not have to. Same class as the
`defaultGlShapeCommands` fix.

**Blocks:** `SimpleBox2D`.

### 2. Tween property bags reject canonical usage

```haxe
createTween(manager, circle, duration, {x: targetX, y: targetY}, {ease: easeOutQuadratic});
// { y : Float, x : Float } has extra field y
```

`circle` is a `Shape`, which has both. This is the exact call the TypeScript sample makes.
`NumericProps<T>` is `_Mapped<_Any, Float>` with `T` unused, so the narrowing is happening elsewhere
than that typedef.

**Blocks 6 of our 26 samples** — every one that uses `createTween`: `ActuateExample`,
`AddingAnimation`, `HandlingMouseEvents`, `PiratePig`, `PlayingSound`, `PlayingVideo`. It is the
single highest-value fix on this list.

It also hides behind other work. `PlayingSound` and `PiratePig` were previously blocked on the
removed `_Runtime.globalValue`; adopting `LimeAudio.createLimeAudioContext()` fixed that cleanly and
both immediately landed on this instead — `{ gain : Int } has extra field gain`,
`{ y : Float, x : Float, scaleY : Int, scaleX : Int, alpha : Int } has extra field y`.

## Two runtime bugs, five samples between them

### 3. ~~`Invalid call` — every Scene3D sample~~ — WITHDRAWN, it was ours

You were right that it does not reproduce. The neko trace localised it to our own code, not to
Scene3D at all:

```
Called from Main.hx line 84
Called from RenderGl.hx line 40      <-- state.gl.clearDepth(1)
Uncaught exception - Invalid call
```

Our render module copied `state.gl.depthMask(...)` / `clearDepth(...)` / `clear(...)` straight from
the TypeScript `render.webgl.ts`, where `state.gl` is a WebGL context object and those are instance
methods. On Lime they are statics on `lime.graphics.opengl.GL` (and it is `clearDepthf`, not
`clearDepth`). Because `state.gl` is `Dynamic`, the instance-style call compiles fine and dies at
runtime on native.

Replacing them with the static Lime forms fixes all three: `HelloTriangle`, `Stage3DCamera` and
`Stage3DMipmap` now build and run clean, five runs each.

The only thing here that might interest you is that `state.gl` being `Dynamic` is what let a
browser-shaped call survive compilation. If the GL context gets a typed host surface the way the
window did, this class of mistake stops being possible.

### 4. SWF parsing — a missing reader method

```
_Runtime.callProperty: { end => 8, pos => 0,
  source => { kind => uint8, nativeView => UInt8Array [byteLength:10171, length:10171], length => 10171 } }
  has no method readUint32
```

Identical from both entry points on both files: `createScene2DFromSwf` (`NyanCat`) and
`createScene2DSymbolFromSwf` (`UsingSwfAssets`). The reader object threaded through the parser
carries `end`, `pos` and a `uint8` `source` but no `readUint32`.

This previously presented as "decodes without raising, yields an empty scene", which said nothing
about cause — the typing work turned it into a named missing method. Good example of the payoff.

### 5. Smaller runtime gaps

*(Withdrawn since first draft: we had a `QuadBatch` `Unsupported operation` here. It turned out to be
downstream of `instanceCount` becoming `Float` — narrowing once with `Std.int` at the loop bound
cleared the runtime fault too. Not an SDK bug.)*

- `Number.isSafeInteger` is absent from the runtime's number namespace (it has
  `isNaN`/`parseInt`/`isFinite`/`isInteger`/`parseFloat`). Blocks `SimpleBox2D` alongside #1.
- Bitmap ops: `Invalid field access : width`. Blocks `UsingBitmapData`.

## Host surface — the asks that remain

Your `host-seams.md` already has most of this and we are not going to restate your own list. Two
things worth adding from downstream:

**Image decode is the highest-value remaining seam for us.** It is the reason this tree still carries
one locally-authored shim (`LimeAssets`, 41 files) — the only one left after `GlSurface` /
`CairoSurface` retired the others. `LimeNet` landing does not retire it on its own: we checked, and
`generated/flighthq/image/ImageResourceFrom.hx` still reaches the browser `Image` global rather than
`getNetBackend`. Your Pattern B entry has this right — the change is in upstream Flight, funnelling
loader transport through the net seam, not in flight-hx.

It would also close a structural difference: the TypeScript samples build their scene after a
top-level `await`, while 19 of our 26 split construction across `onWindowCreate` and
`onPreloadComplete` because Lime only guarantees assets at preload completion.

**`_internal` reach-throughs — all but one now closed.** The public escapes landed and we have
adopted them: `flighthq.Float32Array` / `UInt16Array` / `UInt8Array`, `flighthq.Union2`, and
`flighthq.hostLime.LimeFonts.registerLimeFont`. The typed arrays wrapping `haxe.io.Bytes` without a
copy also deleted the byte-by-byte loop both SWF samples carried, which was a separate item on this
list.

One reach remains, and it is the one you removed on purpose: `_Runtime.globalValue`, in
`UsingBitmapData`, for `document.createElement('canvas')`. It needs the scratch-surface seam rather
than an escape.

## Three small consistency items

- **`createGlSurface` / `createCairoSurface` are not in the `Sdk` facade** (zero hits in
  `generated/flighthq/sdk/Sdk.hx`), so call sites name the packages in full. The other Flight calls
  use exact static imports from their generated source modules to avoid typing the root facade.
- **SWF entry points take `_UInt8Array`**, so both SWF samples copy `haxe.io.Bytes` element by
  element first. Accepting `haxe.io.Bytes` deletes that loop.
- **`VertexAttributeLayout` is a sub-type of `flighthq.types.MeshGeometry`**, so the import is not
  guessable from the name.

## One thing that is ours, in case it is useful

`-dce full` is not optional on neko. Without it the whole generated SDK links in, the module reaches
~8.9 MB, and every binary dies at load with `module.c(560) : Stack check failed for function scope`.
With it, ~630 KB and it runs. Your `examples/shapes` has always had it on, which is why yours loaded
and ours did not. Might be worth a line in the porting notes — the failure looks nothing like its
cause.
