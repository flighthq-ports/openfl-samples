// Rust port of ts/src/nyan-cat/app.ts.

use std::sync::{Arc, RwLock};

use flight_sdk::*;
use stage::{Sample, Stage, StageOptions};

const OPTIONS: StageOptions = StageOptions {
    title: "Nyan Cat",
    width: 600,
    height: 600,
    smoothing: false,
};

struct NyanCat {
    root: NodeRef,
    timeline: Ref<Timeline>,
}

impl NyanCat {
    fn new(_stage: &Stage) -> Self {
        let bytes: Box<[u8]> = include_bytes!("../../../assets/swf/library.swf")
            .as_slice()
            .into();
        // The SDK does not export the options type by name, but merging nothing returns an empty one.
        let mut options = merge_swf_parse_options(&[]);
        options.deflate = Some(SDK_HOST_DECOMPRESS.deflate.clone());
        options.tags = Some(SWF_ALL_TAG_HANDLERS.clone());
        let document = create_scene2d_from_swf(&Arc::new(RwLock::new(bytes)), &options, None)
            .expect("decode the Nyan Cat SWF");
        load_images(&document);

        let root: NodeRef = document.read().unwrap().root.clone();
        let mut children = Vec::new();
        get_node_children(&mut children, &root);
        let timeline = children
            .first()
            .and_then(|node| {
                let node = node.read().unwrap();
                node.as_any()
                    .downcast_ref::<MovieClip>()?
                    .data
                    .timeline
                    .clone()
            })
            .expect("the Nyan Cat SWF has an animated clip");

        let x = (f64::from(OPTIONS.width) - get_node_width(&root)) / 2.0;
        let y = (f64::from(OPTIONS.height) - get_node_height(&root)) / 2.0;
        if let Some(node) = root.write().unwrap().as_transform2d_node_mut() {
            *node.transform2d_mut().x = x;
            *node.transform2d_mut().y = y;
        }
        invalidate_node_local_transform(&root);
        draw_texture_fills_as_sprites(&timeline);
        play_timeline(&timeline);

        Self { root, timeline }
    }
}

impl Sample for NyanCat {
    fn root(&self) -> NodeRef {
        self.root.clone()
    }

    fn update(&mut self, delta: f64) {
        update_timeline(&self.timeline, delta);
    }
}

// Each frame of the clip is a rectangle filled with an image of the same size. Flight draws a texture
// fill by replaying the shape onto a 2D canvas, and no native host provides one, so the shapes would
// come out blank. A sprite child showing the same texture inherits the shape's place in the timeline.
fn draw_texture_fills_as_sprites(timeline: &Ref<Timeline>) {
    let clip: NodeRef = timeline
        .read()
        .unwrap()
        .target
        .clone()
        .expect("the timeline drives a clip");
    let total_frames = {
        let source = timeline
            .read()
            .unwrap()
            .source
            .clone()
            .expect("the timeline has frames");
        source.read().unwrap().total_frames
    };
    for frame in 1..=total_frames {
        goto_and_stop_timeline(timeline, &TimelineFrameArg::Frame(frame));
        let mut shapes = Vec::new();
        get_node_children(&mut shapes, &clip);
        for shape in shapes {
            let mut children = Vec::new();
            get_node_children(&mut children, &shape);
            if !children.is_empty() {
                continue; // A shape held over several frames already has its sprite.
            }
            let texture = {
                let node = shape.read().unwrap();
                let shape = node
                    .as_any()
                    .downcast_ref::<Shape>()
                    .expect("each frame is a shape");
                shape.data.commands.iter().find_map(|token| match token {
                    ShapeCommandToken::Texture(texture) => Some(texture.clone()),
                    _ => None,
                })
            };
            let sprite = create_sprite();
            sprite.write().unwrap().data.texture = texture;
            let sprite: NodeRef = sprite;
            add_node_child(&shape, &sprite);
        }
    }
    goto_and_stop_timeline(timeline, &TimelineFrameArg::Frame(1));
}

// Importing a SWF leaves its embedded bitmaps undecoded, and every frame of this clip is a bitmap fill.
fn load_images(document: &Ref<Scene2DDocument>) {
    let deflate = SDK_HOST_DECOMPRESS
        .deflate
        .clone()
        .expect("the SDK host has deflate");
    let decode: ImageDecodeFallback = Arc::new(move |bytes, mime_type, options| {
        let deflate = deflate.clone();
        Box::pin(async move {
            let bytes = bytes.read().unwrap().clone();
            pollster::block_on(decode_swf_image(
                &bytes,
                &mime_type,
                &deflate,
                options.as_ref(),
            ))
        })
    });
    let images = pollster::block_on(load_scene2d_image_resources(
        &HostImageDecodeCapabilities::default(),
        document,
        Some(&LoadScene2DImageResourcesOptions {
            decode: Some(decode),
            fetch: None,
            progress: None,
            select: None,
            signal: None,
        }),
        &create_image_resolver_state(),
        &Arc::new(RwLock::new(Scene2DResourceFailureGuardState {
            enabled: false,
            guard: None,
        })),
    ));
    assert!(
        images.unresolved.is_empty(),
        "every Nyan Cat SWF image decodes"
    );
}

fn main() {
    stage::run(OPTIONS, NyanCat::new);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_the_cat() {
        let frame = stage::render_headless(OPTIONS, 500.0, NyanCat::new).expect("GPU adapter");
        assert!(stage::count_colors(&frame) > 8, "the frame is blank");
    }

    #[test]
    fn animates() {
        let first = stage::render_headless(OPTIONS, 0.0, NyanCat::new).expect("GPU adapter");
        let later = stage::render_headless(OPTIONS, 500.0, NyanCat::new).expect("GPU adapter");
        assert!(first.data != later.data, "the timeline is not advancing");
    }
}
