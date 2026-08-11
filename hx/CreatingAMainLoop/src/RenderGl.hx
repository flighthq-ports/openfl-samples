// the render.<backend>.ts of ts/src/CreatingAMainLoop.
//
// Registers exactly the pieces this sample draws with, and nothing else — the same explicit opt-in
// the TypeScript tree makes, for the same reason: what is never registered can be dropped.
package;

import flighthq.render.RenderProxy.prepareScene2DRender;
import flighthq.render.Renderer.registerRenderer;
import flighthq.renderGl.GlBackground.renderGlBackground;
import flighthq.renderGl.GlRenderState.createGlRenderState;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasShapeCommands as defaultGlShapeCommands;
import flighthq.scene2dCanvas.CanvasShapeRasterizer.createCanvasShapeRasterizer;
import flighthq.scene2dCanvas.CanvasShapeRegistry.registerCanvasShapeCommands as registerGlShapeCommands;
import flighthq.scene2dCanvas.CanvasTextureResolver.createCanvasTextureResolvers;
import flighthq.scene2dGl.GlNode2D.renderGlScene2D;
import flighthq.scene2dGl.GlShape.defaultGlShapeRenderer;
import flighthq.scene2dGl.GlShapeRasterizer.registerGlShapeRasterizer;
import flighthq.scene2dGl.GlStandardMaterial.registerGlStandardMaterial;
import flighthq.types.DisplayObject;
import flighthq.types.Types.ShapeKind;
import lime.ui.Window;

class RenderGl {
  public static var state:Dynamic;
  public static var scale:Float = 1;

  public static function init(window:Window):Void {
    scale = window.scale;
    state = createGlRenderState(flighthq.hostLime.GlSurface.createGlSurface(window), {
      pixelRatio: scale,
      sceneGraphSyncPolicy: 'requiresInvalidation',
      backgroundColor: 0xffffffff,
    });
    registerRenderer(state, ShapeKind, defaultGlShapeRenderer);
    registerGlShapeCommands(state, defaultGlShapeCommands);
    registerGlShapeRasterizer(state, createCanvasShapeRasterizer(createCanvasTextureResolvers()));
    registerGlStandardMaterial(state);
  }

  // ts/ returns void here; this returns whether anything was drawn, so the caller can cancel Lime's
  // present on a skipped frame instead of flipping to a never-drawn back buffer.
  public static function render(root:DisplayObject):Bool {
    if (!prepareScene2DRender(state, root)) return false;
    renderGlBackground(state);
    renderGlScene2D(state, root);
    return true;
  }
}
