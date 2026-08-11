// ts/src/hello-triangle: render.webgl.ts.
//
// GL only, and not for want of porting effort: the sample is Scene3D content, and flight-hx ships
// scene3dGl and scene3dWgpu but nothing equivalent for the DOM or canvas backends. That is the same
// boundary ts/ hits, which is why hello-triangle has no render.dom.ts or render.canvas.ts there.
package;

import flighthq.effectsGl.GlRenderEffectPipeline.beginGlRenderEffectPipeline;
import flighthq.effectsGl.GlRenderEffectPipeline.createGlRenderEffectPipeline;
import flighthq.effectsGl.GlRenderEffectPipeline.endGlRenderEffectPipeline;
import flighthq.renderGl.GlBackground.renderGlBackground;
import flighthq.renderGl.GlRenderState.createGlRenderState;
import flighthq.scene3dGl.DrawGlScene3D.drawGlScene3D;
import flighthq.scene3dGl.VertexColorGlMeshMaterialRenderer.registerGlVertexColorMaterial;
import flighthq.types.Camera3D;
import flighthq.types.Node3D;
import flighthq.types.Scene3DLights;
import lime.ui.Window;

class RenderGl {
  public static var state:Dynamic;
  public static var scale:Float = 1;

  static var pipeline:Dynamic;

  public static function init(window:Window):Void {
    scale = window.scale;
    state = createGlRenderState(flighthq.hostLime.GlSurface.createGlSurface(window), {
      backgroundColor: 0xffffffff,
      contextAttributes: {alpha: false, depth: true, preserveDrawingBuffer: false},
      pixelRatio: scale,
    });

    registerGlVertexColorMaterial(state);

    pipeline = createGlRenderEffectPipeline(state, {
      depth: 'depth-stencil',
      format: 'rgba8',
    });
  }

  public static function render(scene:Node3D, camera:Camera3D, lights:Scene3DLights):Void {
    beginGlRenderEffectPipeline(state, pipeline);
    renderGlBackground(state);
    // ts/ calls these on the WebGL context object. On Lime they are statics on
    // lime.graphics.opengl.GL, not members of the context, so an instance-style call through the
    // Dynamic `state.gl` compiles fine and dies at runtime with "Invalid call" on native.
    lime.graphics.opengl.GL.depthMask(true);
    lime.graphics.opengl.GL.clearDepthf(1.0);
    lime.graphics.opengl.GL.clear(lime.graphics.opengl.GL.DEPTH_BUFFER_BIT);
    drawGlScene3D(state, scene, camera, lights);
    // Scene3D leaves depth testing enabled. Flight's fullscreen presentation pass does not reset
    // it, so the final quad is rejected by the default framebuffer's depth buffer on native GL.
    lime.graphics.opengl.GL.disable(lime.graphics.opengl.GL.DEPTH_TEST);
    endGlRenderEffectPipeline(state, pipeline, []);
  }
}
