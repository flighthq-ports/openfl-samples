import type { MovieClip } from '@flighthq/sdk';
import {
  connectSignal,
  createApplication,
  createScene2DFromSwf,
  getNodeChildren,
  getNodeHeight,
  getNodeWidth,
  invalidateNodeLocalTransform,
  loadScene2DImageResources,
  MovieClipKind,
  playMovieClip,
  registerDeflateDecompressor,
  registerSwfImageDecoders,
  startApplicationLoop,
  updateMovieClip,
} from '@flighthq/sdk';

import { render, scale } from './render';

const STAGE_W = 600;
const STAGE_H = 600;

registerDeflateDecompressor();
registerSwfImageDecoders();

const response = await fetch('swf/library.swf');
if (!response.ok) throw new Error(`Unable to load Nyan Cat SWF: ${response.status}`);

const document = createScene2DFromSwf(new Uint8Array(await response.arrayBuffer()));
if (document === null) throw new Error('Unable to decode Nyan Cat SWF');

// Importing a SWF leaves its embedded bitmaps undecoded, and every frame of this clip is a bitmap fill.
const images = await loadScene2DImageResources(document);
if (images.unresolved.length > 0) throw new Error('Unable to decode Nyan Cat SWF images');

const root = document.root;
const clipNode = getNodeChildren(root)[0];
if (clipNode?.kind !== MovieClipKind) throw new Error('Nyan Cat SWF is missing its animated clip');

const clip = clipNode as MovieClip;
root.x = (STAGE_W - getNodeWidth(root)) / 2;
root.y = (STAGE_H - getNodeHeight(root)) / 2;
root.scaleX = scale;
root.scaleY = scale;
invalidateNodeLocalTransform(root);
playMovieClip(clip);

const app = createApplication();
connectSignal(app.onUpdate, (delta) => updateMovieClip(clip, delta));
connectSignal(app.onRender, () => {
  render(root);
});
startApplicationLoop(app);
