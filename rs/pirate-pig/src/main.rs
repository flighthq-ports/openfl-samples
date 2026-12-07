// Rust port of ts/src/pirate-pig/app.ts. Swap neighboring tiles to line up three or more.

mod game;
mod sounds;
mod tile;

use std::sync::Arc;

use flight_sdk::*;
use game::PiratePigGame;
use stage::{Image, Sample, Stage, StageOptions, load_image};

const OPTIONS: StageOptions = StageOptions {
    title: "Pirate Pig",
    width: 800,
    height: 800,
    smoothing: true,
};

struct PiratePig {
    background: Ref<Sprite>,
    background_image: Image,
    footer: Ref<Sprite>,
    footer_image: Image,
    game: PiratePigGame,
    root: NodeRef,
}

impl PiratePig {
    fn new(stage: &Stage) -> Self {
        let background_image =
            load_image(include_bytes!("../../../assets/images/background_tile.png"));
        let footer_image = load_image(include_bytes!("../../../assets/images/center_bottom.png"));
        let logo_image = load_image(include_bytes!("../../../assets/images/logo.png"));
        let tile_images = [
            load_image(include_bytes!("../../../assets/images/game_bear.png")),
            load_image(include_bytes!("../../../assets/images/game_bunny_02.png")),
            load_image(include_bytes!("../../../assets/images/game_carrot.png")),
            load_image(include_bytes!("../../../assets/images/game_lemon.png")),
            load_image(include_bytes!("../../../assets/images/game_panda.png")),
            load_image(include_bytes!("../../../assets/images/game_piratePig.png")),
        ];

        let root: NodeRef = create_display_object();
        let background = add_sprite(&root, &background_image);
        let footer = add_sprite(&root, &footer_image);

        let interaction = create_interaction_manager(root.clone(), None);
        register_hit_test(
            &mut interaction.write().unwrap().hit_test_ctx,
            SPRITE_KIND.to_string(),
            Arc::new(hit_test_graph_local_bounds),
        );
        connect_input_to_interaction(&stage.input, interaction.clone(), 1.0);

        let mut game = PiratePigGame::new(interaction, tile_images, !stage.headless);
        add_sprite(&game.root(), &logo_image);
        add_node_child(&root, &game.root());
        game.new_game();

        Self {
            background,
            background_image,
            footer,
            footer_image,
            game,
            root,
        }
    }
}

impl Sample for PiratePig {
    fn root(&self) -> NodeRef {
        self.root.clone()
    }

    fn resize(&mut self, width: f64, height: f64) {
        {
            let mut background = self.background.write().unwrap();
            background.scale_x = width / self.background_image.width;
            background.scale_y = height / self.background_image.height;
        }
        self.game.resize(width, height);
        {
            let scale = self.game.scale();
            let mut footer = self.footer.write().unwrap();
            footer.scale_x = scale;
            footer.scale_y = scale;
            footer.x = (width - self.footer_image.width * scale) / 2.0;
            footer.y = height - self.footer_image.height * scale;
        }
        for sprite in [&self.background, &self.footer] {
            let node: NodeRef = sprite.clone();
            invalidate_node_render(&node);
        }
    }

    fn update(&mut self, delta: f64) {
        self.game.update(delta);
    }
}

fn add_sprite(parent: &NodeRef, image: &Image) -> Ref<Sprite> {
    let sprite = create_sprite();
    sprite.write().unwrap().data.texture = Some(image.to_texture());
    let node: NodeRef = sprite.clone();
    add_node_child(parent, &node);
    sprite
}

fn main() {
    stage::run(OPTIONS, PiratePig::new);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_the_board() {
        let frame = stage::render_headless(OPTIONS, 3000.0, PiratePig::new).expect("GPU adapter");
        assert!(
            stage::count_colors(&frame) > 1000,
            "the frame is missing its artwork"
        );
    }

    #[test]
    fn dragging_a_tile_into_a_match_scores() {
        let stage = Stage {
            input: create_input_manager(),
            headless: true,
        };
        let mut sample = PiratePig::new(&stage);
        sample.resize(800.0, 800.0);
        let settle = |sample: &mut PiratePig| (0..1200).for_each(|_| sample.update(1000.0 / 60.0));
        settle(&mut sample);

        let before = sample.game.score();
        let (from, to) = sample.game.find_move().expect("the board has a legal move");
        let (from, to) = (sample.game.tile_center(from), sample.game.tile_center(to));
        let pointer = |(x, y): (f64, f64)| InputPointerData {
            x,
            y,
            is_primary: true,
            ..Default::default()
        };
        let (down, up) = {
            let input = stage.input.read().unwrap();
            (input.on_pointer_down.clone(), input.on_pointer_up.clone())
        };
        emit_signal(&down, &pointer(from));
        emit_signal(&up, &pointer(to));
        settle(&mut sample);

        assert!(sample.game.score() > before, "the swap did not score");
    }
}
