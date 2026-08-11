// ts/src/Stage3DCamera: render.webgl.ts.
//
// GL only: Scene3D content, and flight-hx ships scene3dGl and scene3dWgpu but nothing equivalent for
// the DOM or canvas backends. Same boundary ts/ hits.
package;

import flighthq.effectsGl.GlRenderEffectPipeline.beginGlRenderEffectPipeline;
import flighthq.effectsGl.GlRenderEffectPipeline.createGlRenderEffectPipeline;
import flighthq.effectsGl.GlRenderEffectPipeline.endGlRenderEffectPipeline;
import flighthq.renderGl.GlBackground.renderGlBackground;
import flighthq.renderGl.GlRenderState.createGlRenderState;
import flighthq.renderGl.GlTextureResolver.registerStandardGlTextureResolvers;
import flighthq.scene3dGl.DrawGlScene3D.drawGlScene3D;
import flighthq.scene3dGl.UnlitGlMeshMaterialRenderer.registerGlUnlitMaterial;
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
    registerStandardGlTextureResolvers(state);
    registerGlUnlitMaterial(state);

    pipeline = createGlRenderEffectPipeline(state, {depth: 'depth-stencil', format: 'rgba8'});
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
    endGlRenderEffectPipeline(state, pipeline, []);
  }
}
