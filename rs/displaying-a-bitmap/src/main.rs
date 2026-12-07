// Rust port of ts/src/displaying-a-bitmap/app.ts.

use flight_sdk::*;
use stage::{Sample, Stage, StageOptions, load_image};

const OPTIONS: StageOptions = StageOptions {
    title: "Displaying a Bitmap",
    width: 800,
    height: 600,
    smoothing: true,
};

struct DisplayingABitmap {
    root: NodeRef,
}

impl DisplayingABitmap {
    fn new(_stage: &Stage) -> Self {
        let root: NodeRef = create_display_object();

        let image = load_image(include_bytes!(
            "../../../assets/images/openfl_icon_large.png"
        ));
        let bitmap = create_sprite();
        {
            let mut bitmap = bitmap.write().unwrap();
            bitmap.x = (f64::from(OPTIONS.width) - image.width) / 2.0;
            bitmap.y = (f64::from(OPTIONS.height) - image.height) / 2.0;
            bitmap.data.texture = Some(image.to_texture());
        }
        let bitmap: NodeRef = bitmap;
        add_node_child(&root, &bitmap);

        Self { root }
    }
}

impl Sample for DisplayingABitmap {
    fn root(&self) -> NodeRef {
        self.root.clone()
    }
}

fn main() {
    stage::run(OPTIONS, DisplayingABitmap::new);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_the_image() {
        let frame =
            stage::render_headless(OPTIONS, 0.0, DisplayingABitmap::new).expect("GPU adapter");
        assert!(stage::count_colors(&frame) > 8, "the frame is blank");
    }
}
