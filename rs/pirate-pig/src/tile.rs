use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use flight_sdk::*;
use stage::Image;

pub const TILE_SIZE: f64 = 57.0;
pub const TILE_STEP: f64 = TILE_SIZE + 16.0;

const DRAG_THRESHOLD: f64 = 10.0;

pub type TileId = usize;

/// Things that happened inside a signal callback. The game applies them on its next update, when no
/// tween or pointer dispatch is still holding the nodes involved.
pub enum TileEvent {
    Dragged { id: TileId, dx: f64, dy: f64 },
    FadedOut { id: TileId },
}

pub type TileEvents = Arc<Mutex<Vec<TileEvent>>>;

pub struct Tile {
    pub id: TileId,
    pub sprite: Ref<Sprite>,
    pub kind: usize,
    pub row: usize,
    pub column: usize,
    pub on_stage: bool,
    moving: Arc<AtomicBool>,
}

impl Tile {
    pub fn new(
        id: TileId,
        kind: usize,
        image: &Image,
        interaction: &Ref<InteractionManager>,
        events: &TileEvents,
    ) -> Self {
        let sprite = create_sprite();
        sprite.write().unwrap().data.texture = Some(image.to_texture());
        let tile = Self {
            id,
            sprite,
            kind,
            row: 0,
            column: 0,
            on_stage: false,
            moving: Arc::new(AtomicBool::new(false)),
        };
        tile.connect_interaction(interaction, events);
        tile
    }

    pub fn node(&self) -> NodeRef {
        self.sprite.clone()
    }

    pub fn is_moving(&self) -> bool {
        self.moving.load(Ordering::Relaxed)
    }

    pub fn reset(&mut self, x: f64, y: f64, alpha: f32) {
        self.moving.store(false, Ordering::Relaxed);
        let mut sprite = self.sprite.write().unwrap();
        sprite.x = x;
        sprite.y = y;
        sprite.alpha = alpha;
        sprite.scale_x = 1.0;
        sprite.scale_y = 1.0;
    }

    pub fn move_to(&self, tweens: &TweenManager, duration: f64, x: f64, y: f64) {
        self.moving.store(true, Ordering::Relaxed);
        let tween = create_tween(
            tweens,
            &self.sprite,
            duration,
            &[prop_x(x), prop_y(y)],
            Some(&ease_out(0.0)),
        );
        let moving = self.moving.clone();
        connect_signal(
            &get_tween_on_complete(&tween),
            Arc::new(move |_| moving.store(false, Ordering::Relaxed)),
            None,
        );
    }

    pub fn fade_in(&self, tweens: &TweenManager, delay: f64) {
        create_tween(
            tweens,
            &self.sprite,
            300.0,
            &[prop_alpha(1.0)],
            Some(&ease_out(delay)),
        );
    }

    pub fn fade_out(&self, tweens: &TweenManager, events: &TileEvents) {
        let (x, y) = {
            let sprite = self.sprite.read().unwrap();
            (sprite.x - TILE_SIZE / 2.0, sprite.y - TILE_SIZE / 2.0)
        };
        let props = [
            prop_alpha(0.0),
            prop_scale_x(2.0),
            prop_scale_y(2.0),
            prop_x(x),
            prop_y(y),
        ];
        let tween = create_tween(tweens, &self.sprite, 600.0, &props, Some(&ease_out(0.0)));
        let (id, events) = (self.id, events.clone());
        connect_signal(
            &get_tween_on_complete(&tween),
            Arc::new(move |_| events.lock().unwrap().push(TileEvent::FadedOut { id })),
            None,
        );
    }

    fn connect_interaction(&self, interaction: &Ref<InteractionManager>, events: &TileEvents) {
        let node = self.node();
        // Hit testing is opt-in per node; without this, pointer events never reach the tile.
        set_node_hit_test_enabled(&node, true);
        let signals = enable_interaction_signals(&node);
        let signals = signals.read().unwrap();
        let drag_start = Arc::new(Mutex::new(None));

        // Weak: the node owns these signals, so a strong reference would keep the tile alive forever.
        let (weak_node, manager) = (Arc::downgrade(&self.sprite), interaction.clone());
        let (moving, start) = (self.moving.clone(), drag_start.clone());
        connect_signal(
            &signals.on_pointer_down,
            Arc::new(move |data: &PointerEventData| {
                let Some(sprite) = weak_node.upgrade() else {
                    return;
                };
                if moving.load(Ordering::Relaxed) {
                    return;
                }
                capture_interaction_pointer(&mut manager.write().unwrap(), data.pointer_id, sprite);
                *start.lock().unwrap() = Some((data.world_x, data.world_y));
            }),
            None,
        );

        let (id, manager, events) = (self.id, interaction.clone(), events.clone());
        connect_signal(
            &signals.on_pointer_up,
            Arc::new(move |data: &PointerEventData| {
                release_interaction_pointer(&mut manager.write().unwrap(), data.pointer_id);
                let Some((x, y)) = drag_start.lock().unwrap().take() else {
                    return;
                };
                let (dx, dy) = (data.world_x - x, data.world_y - y);
                if dx.abs() > DRAG_THRESHOLD || dy.abs() > DRAG_THRESHOLD {
                    events
                        .lock()
                        .unwrap()
                        .push(TileEvent::Dragged { id, dx, dy });
                }
            }),
            None,
        );
    }
}

fn ease_out(delay: f64) -> TweenOptions {
    TweenOptions {
        delay: Some(delay),
        ease: Some(ease_out_quadratic),
        ..Default::default()
    }
}

fn prop_alpha(to: f64) -> TweenProp<Sprite> {
    TweenProp {
        get: TweenPropertyAccessor::F32(|sprite| &mut sprite.alpha),
        key: "alpha",
        to,
    }
}

fn prop_scale_x(to: f64) -> TweenProp<Sprite> {
    TweenProp {
        get: TweenPropertyAccessor::F64(|sprite| &mut sprite.scale_x),
        key: "scaleX",
        to,
    }
}

fn prop_scale_y(to: f64) -> TweenProp<Sprite> {
    TweenProp {
        get: TweenPropertyAccessor::F64(|sprite| &mut sprite.scale_y),
        key: "scaleY",
        to,
    }
}

fn prop_x(to: f64) -> TweenProp<Sprite> {
    TweenProp {
        get: TweenPropertyAccessor::F64(|sprite| &mut sprite.x),
        key: "x",
        to,
    }
}

fn prop_y(to: f64) -> TweenProp<Sprite> {
    TweenProp {
        get: TweenPropertyAccessor::F64(|sprite| &mut sprite.y),
        key: "y",
        to,
    }
}
