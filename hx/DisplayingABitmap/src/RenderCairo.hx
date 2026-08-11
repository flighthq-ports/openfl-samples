// Cairo — Lime's native software context, from a window with hardware="false".
//
// Kept apart from RenderCanvas even though it currently calls the same Flight entry points, because
// cairo-specific entry points are being commissioned upstream. When they land, only this file
// changes; the html5 canvas path stays where it is.
package;

import flighthq.render.RenderProxy.prepareScene2DRender;
import flighthq.render.Renderer.registerRenderer;
import flighthq.scene2dCanvas.CanvasBackground.renderCanvasBackground;
import flighthq.scene2dCanvas.CanvasBitmapTextureResolver.registerCanvasBitmapTextureResolver;
import flighthq.scene2dCanvas.CanvasImageTextureResolver.registerCanvasImageTextureResolver;
import flighthq.scene2dCanvas.CanvasNode2D.renderCanvasScene2D;
import flighthq.scene2dCanvas.CanvasRenderState.createCanvasRenderState;
import flighthq.scene2dCanvas.CanvasRenderState.getCanvasRenderStateTextureResolvers;
import flighthq.scene2dCanvas.CanvasSprite.defaultCanvasSpriteRenderer;
import flighthq.types.DisplayObject;
import flighthq.types.Types.SpriteKind;
import lime.ui.Window;

class RenderCairo {
  public static var state:Dynamic;
  public static var scale:Float = 1;

  public static function init(window:Window):Void {
    #if (lime && !js && lime_cairo)
    scale = window.scale;
    state = createCanvasRenderState(flighthq.scene2dCairo.CairoSurface.createCairoSurface(window), {
      pixelRatio: scale,
      sceneGraphSyncPolicy: 'requiresInvalidation',
      backgroundColor: 0xffffffff,
    });
    registerRenderer(state, SpriteKind, defaultCanvasSpriteRenderer);
    registerCanvasImageTextureResolver(getCanvasRenderStateTextureResolvers(state));
    registerCanvasBitmapTextureResolver(getCanvasRenderStateTextureResolvers(state));
    #else
    throw 'The cairo backend needs a native Lime build with cairo support.';
    #end
  }

  public static function render(root:DisplayObject):Bool {
    #if (lime && !js && lime_cairo)
    if (!prepareScene2DRender(state, root)) return false;
    renderCanvasBackground(state);
    renderCanvasScene2D(state, root);
    return true;
    #else
    return false;
    #end
  }
}
