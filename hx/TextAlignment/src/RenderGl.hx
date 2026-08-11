// ts/src/TextAlignment: render.webgl.ts.
package;

import flighthq.render.RenderProxy.prepareScene2DRender;
import flighthq.render.Renderer.registerRenderer;
import flighthq.renderGl.GlBackground.renderGlBackground;
import flighthq.renderGl.GlRenderState.createGlRenderState;
import flighthq.renderGl.GlTextureResolver.registerStandardGlTextureResolvers;
import flighthq.scene2dGl.GlNode2D.renderGlScene2D;
import flighthq.scene2dGl.GlRichText.defaultGlRichTextRenderer;
import flighthq.scene2dGl.GlSprite.defaultGlSpriteRenderer;
import flighthq.scene2dGl.GlStandardMaterial.registerGlStandardMaterial;
import flighthq.types.DisplayObject;
import flighthq.types.Types.RichTextKind;
import flighthq.types.Types.SpriteKind;
import lime.ui.Window;

class RenderGl {
  public static var state:Dynamic;
  public static var scale:Float = 1;

  public static function init(window:Window):Void {
    scale = window.scale;
    state = createGlRenderState(flighthq.hostLime.GlSurface.createGlSurface(window), {
      pixelRatio: scale,
      sceneGraphSyncPolicy: 'requiresInvalidation',
      backgroundColor: 0xa0a0a0ff,
    });
    registerRenderer(state, RichTextKind, defaultGlRichTextRenderer);
    registerGlStandardMaterial(state);
    registerStandardGlTextureResolvers(state);
    registerRenderer(state, SpriteKind, defaultGlSpriteRenderer);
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
