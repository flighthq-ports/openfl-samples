// ts/src/drawing-shapes/render.canvas.ts.
//
// html5 only — Lime hands out a 2D canvas context on `lime build html5 -Dcanvas`, or when the window
// asks for hardware="false". Cairo is the native software context and gets its own file.
package;

import flighthq.render.RenderProxy.prepareScene2DRender;
import flighthq.render.Renderer.registerRenderer;
import flighthq.scene2dCanvas.CanvasBackground.renderCanvasBackground;
import flighthq.scene2dCanvas.CanvasNode2D.renderCanvasScene2D;
import flighthq.scene2dCanvas.CanvasRenderState.createCanvasRenderState;
import flighthq.scene2dCanvas.CanvasShape.defaultCanvasShapeRenderer;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasBeginFill;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasCurveTo;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasDrawCircle;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasDrawEllipse;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasDrawRectangle;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasDrawRoundRectangle;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasLineStyle;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasLineTo;
import flighthq.scene2dCanvas.CanvasShapeCommands.defaultCanvasMoveTo;
import flighthq.scene2dCanvas.CanvasShapeRegistry.registerCanvasShapeCommands;
import flighthq.types.DisplayObject;
import flighthq.types.Types.ShapeKind;
import lime.ui.Window;

class RenderCanvas {
  public static var state:Dynamic;
  public static var scale:Float = 1;

  public static function init(window:Window):Void {
    #if js
    scale = window.scale;
    // The 2D context's own canvas element is what createCanvasRenderState wants: it calls
    // getContext('2d') on it and reads width/height off it.
    final context2D:Dynamic = window.context.canvas2D;
    state = createCanvasRenderState(context2D.canvas, {
      pixelRatio: scale,
      sceneGraphSyncPolicy: 'requiresInvalidation',
      backgroundColor: 0xffffffff,
    });
    registerRenderer(state, ShapeKind, defaultCanvasShapeRenderer);
    registerCanvasShapeCommands(state, [
      defaultCanvasBeginFill,
      defaultCanvasCurveTo,
      defaultCanvasDrawCircle,
      defaultCanvasDrawEllipse,
      defaultCanvasDrawRectangle,
      defaultCanvasDrawRoundRectangle,
      defaultCanvasLineStyle,
      defaultCanvasLineTo,
      defaultCanvasMoveTo,
    ]);
    #else
    throw 'The canvas backend is html5 only.';
    #end
  }

  public static function render(root:DisplayObject):Bool {
    #if js
    if (!prepareScene2DRender(state, root)) return false;
    renderCanvasBackground(state);
    renderCanvasScene2D(state, root);
    return true;
    #else
    return false;
    #end
  }
}
