// The portable stand-in for ts/'s loadImageResourceFromUrl / loadFontFromUrl.
//
// The window adapters that used to live beside this are gone: flighthq.hostLime.GlSurface
// .createGlSurface and flighthq.scene2dCairo.CairoSurface.createCairoSurface now do that job
// upstream. Asset loading is what is left, because it still has no host-neutral entry point:
// loadImageResourceFromUrl and loadFontFromUrl drive `new Image()` and the FontFace API through the
// JS global object, which does not exist on neko. Lime decodes PNG and TTF on every target, so
// assets are declared in project.xml, read through lime.utils.Assets, and handed to Flight as raw
// bytes. Every Flight call site downstream is unchanged.
package;

import flighthq.bitmap.Bitmap.createBitmap;
import flighthq.image.ImageResourceFrom.createImageResourceFromBitmap;
import flighthq.types.Bitmap;

class LimeAssets {
  // Decode a bundled image into a Flight ImageResource backed by real RGBA bytes. The `data` upload
  // path (source stays null) is what the GL renderer's 9-argument texImage2D overload wants; handing
  // it a bare {width, height} object instead lands on the DOM-element overload and is rejected.
  public static function image(id:String):Dynamic {
    lime.utils.Assets.list();
    final source = lime.utils.Assets.getImage(id);
    if (source == null) throw 'Missing asset: ' + id;
    return fromLimeImage(source);
  }

  public static function fromLimeImage(source:lime.graphics.Image):Dynamic {
    final bitmap:Bitmap = createBitmap(source.width, source.height);
    final pixels = source.getPixels(new lime.math.Rectangle(0, 0, source.width, source.height), RGBA32);
    for (i in 0...source.width * source.height * 4) bitmap.data[i] = pixels.get(i);
    return createImageResourceFromBitmap(bitmap);
  }

  // Raw bytes for the formats Flight parses itself (SWF, spritesheet JSON, sounds).
  public static function bytes(id:String):haxe.io.Bytes {
    final data = lime.utils.Assets.getBytes(id);
    if (data == null) throw 'Missing asset: ' + id;
    return data;
  }

  public static function text(id:String):String {
    final data = lime.utils.Assets.getText(id);
    if (data == null) throw 'Missing asset: ' + id;
    return data;
  }
}
