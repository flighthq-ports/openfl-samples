// Rust port of ts/src/bunnymark/app.ts. Hold the mouse button to add bunnies. The web version's
// stats.js panel and bunny counter are DOM overlays; here both are in the title bar.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

use flight_sdk::*;
use stage::{Sample, Stage, StageOptions, load_image};

const OPTIONS: StageOptions = StageOptions {
    title: "BunnyMark",
    width: 800,
    height: 600,
    smoothing: true,
};
const GRAVITY: f64 = 0.5;
const INITIAL_COUNT: usize = 100;
const BATCH_SIZE: usize = 100;

struct Bunny {
    x: f64,
    y: f64,
    speed_x: f64,
    speed_y: f64,
}

struct BunnyMark {
    adding_bunnies: Arc<AtomicBool>,
    bunnies: Vec<Bunny>,
    max_x: f64,
    max_y: f64,
    quad_batch: Ref<QuadBatch>,
}

impl BunnyMark {
    fn new(stage: &Stage) -> Self {
        let image = load_image(include_bytes!("../../../assets/images/wabbit_alpha.png"));

        let atlas = create_texture_atlas();
        {
            let mut atlas = atlas.write().unwrap();
            atlas.texture = Some(Arc::new(RwLock::new(image.to_texture_2d())));
            let (width, height) = (image.width as f32, image.height as f32);
            add_texture_atlas_region(&mut atlas, 0.0, 0.0, width, height, None, None, None);
        }
        let quad_batch = create_quad_batch();
        quad_batch.write().unwrap().data.atlas = Some(atlas);

        let adding_bunnies = Arc::new(AtomicBool::new(false));
        let input = stage.input.read().unwrap();
        for (signal, adding) in [
            (&input.on_pointer_down, true),
            (&input.on_pointer_up, false),
            (&input.on_pointer_cancel, false),
        ] {
            let flag = adding_bunnies.clone();
            connect_signal(
                signal,
                Arc::new(move |_| flag.store(adding, Ordering::Relaxed)),
                None,
            );
        }

        let mut sample = Self {
            adding_bunnies,
            bunnies: Vec::new(),
            max_x: f64::from(OPTIONS.width) - image.width,
            max_y: f64::from(OPTIONS.height) - image.height,
            quad_batch,
        };
        sample.add_bunnies(INITIAL_COUNT);
        sample
    }

    fn add_bunnies(&mut self, count: usize) {
        self.bunnies.extend((0..count).map(|_| Bunny {
            x: 0.0,
            y: 0.0,
            speed_x: fastrand::f64() * 5.0,
            speed_y: fastrand::f64() * 5.0 - 2.5,
        }));
        resize_quad_batch(&mut self.quad_batch.write().unwrap(), self.bunnies.len());
    }
}

impl Sample for BunnyMark {
    fn root(&self) -> NodeRef {
        self.quad_batch.clone()
    }

    // As in the original, the simulation advances per frame rather than by elapsed time.
    fn update(&mut self, _delta: f64) {
        {
            let mut quad_batch = self.quad_batch.write().unwrap();
            let transforms = quad_batch.data.transforms.as_chunks_mut::<2>().0;
            for (bunny, position) in self.bunnies.iter_mut().zip(transforms) {
                bunny.x += bunny.speed_x;
                bunny.y += bunny.speed_y;
                bunny.speed_y += GRAVITY;

                if bunny.x > self.max_x {
                    bunny.speed_x *= -1.0;
                    bunny.x = self.max_x;
                } else if bunny.x < 0.0 {
                    bunny.speed_x *= -1.0;
                    bunny.x = 0.0;
                }

                if bunny.y > self.max_y {
                    bunny.speed_y *= -0.8;
                    bunny.y = self.max_y;
                    if fastrand::bool() {
                        bunny.speed_y -= 3.0 + fastrand::f64() * 4.0;
                    }
                } else if bunny.y < 0.0 {
                    bunny.speed_y = 0.0;
                    bunny.y = 0.0;
                }

                position[0] = bunny.x as f32;
                position[1] = bunny.y as f32;
            }
        }

        if self.adding_bunnies.load(Ordering::Relaxed) {
            self.add_bunnies(BATCH_SIZE);
        }
        invalidate_node_appearance(&self.root());
    }

    fn status(&self) -> Option<String> {
        Some(format!("{} bunnies", self.bunnies.len()))
    }
}

fn main() {
    stage::run(OPTIONS, BunnyMark::new);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_bunnies() {
        let frame = stage::render_headless(OPTIONS, 1000.0, BunnyMark::new).expect("GPU adapter");
        assert!(stage::count_colors(&frame) > 8, "the frame is blank");
    }
}
