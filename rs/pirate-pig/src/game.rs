// Rust port of ts/src/pirate-pig/game.ts.

use flight_host_text::*;
use flight_sdk::*;
use stage::Image;

use crate::sounds::{Sound, Sounds};
use crate::tile::{TILE_STEP, Tile, TileEvent, TileEvents, TileId};

const NUM_COLUMNS: usize = 8;
const NUM_ROWS: usize = 8;
const CONTENT_WIDTH: f64 = 75.0 * NUM_COLUMNS as f64;
const CONTENT_HEIGHT: f64 = 75.0 * NUM_ROWS as f64;
const BACKGROUND_Y: f64 = 85.0;
const TILE_CONTAINER_X: f64 = 14.0;
const TILE_CONTAINER_Y: f64 = BACKGROUND_Y + 14.0;
const SCORE_WIDTH: f64 = 200.0;

type Cell = (usize, usize);

pub struct PiratePigGame {
    board: [[Option<TileId>; NUM_COLUMNS]; NUM_ROWS],
    events: TileEvents,
    interaction: Ref<InteractionManager>,
    need_to_check_matches: bool,
    root: Ref<DisplayObject>,
    scale: f64,
    score: u32,
    score_text: Ref<BitmapText>,
    sounds: Sounds,
    tile_container: NodeRef,
    tile_images: [Image; 6],
    /// Every tile ever created, indexed by id. Tiles that have left the stage are reused.
    tiles: Vec<Tile>,
    tweens: TweenManager,
}

impl PiratePigGame {
    pub fn new(
        interaction: Ref<InteractionManager>,
        tile_images: [Image; 6],
        audible: bool,
    ) -> Self {
        let root = create_display_object();
        let root_node: NodeRef = root.clone();

        let score_text = create_score_text();
        let score_node: NodeRef = score_text.clone();
        add_node_child(&root_node, &score_node);

        // As on the other GPU backends, the panel is drawn without OpenFL's blur filter.
        let panel = create_shape();
        let bounds = panel.read().unwrap().data.bounds_state.clone();
        register_default_shape_bounds_commands(&bounds);
        append_shape_begin_fill(&panel, 0xffffffff, Some(0.4));
        append_shape_rectangle(&panel, 0.0, 0.0, CONTENT_WIDTH, CONTENT_HEIGHT);
        append_shape_end_fill(&panel);
        panel.write().unwrap().y = BACKGROUND_Y;
        let panel: NodeRef = panel;
        add_node_child(&root_node, &panel);

        let tile_container = create_display_object();
        {
            let mut container = tile_container.write().unwrap();
            container.x = TILE_CONTAINER_X;
            container.y = TILE_CONTAINER_Y;
        }
        let tile_container: NodeRef = tile_container;
        add_node_child(&root_node, &tile_container);

        Self {
            board: [[None; NUM_COLUMNS]; NUM_ROWS],
            events: TileEvents::default(),
            interaction,
            need_to_check_matches: false,
            root,
            scale: 1.0,
            score: 0,
            score_text,
            sounds: Sounds::new(audible),
            tile_container,
            tile_images,
            tiles: Vec::new(),
            tweens: create_tween_manager(None),
        }
    }

    pub fn root(&self) -> NodeRef {
        self.root.clone()
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn new_game(&mut self) {
        self.score = 0;
        self.update_score();
        for row in 0..NUM_ROWS {
            for column in 0..NUM_COLUMNS {
                self.add_tile(row, column, false);
            }
        }
        self.sounds.play(Sound::Theme);
    }

    pub fn resize(&mut self, stage_width: f64, stage_height: f64) {
        let mut bounds = create_rectangle(0.0, 0.0, 0.0, 0.0);
        compute_node_root_local_bounds_rectangle(&mut bounds, &self.root());
        self.scale = (stage_width * 0.9 / bounds.width)
            .min(stage_height * 0.86 / bounds.height)
            .min(1.0);
        {
            let mut root = self.root.write().unwrap();
            root.scale_x = self.scale;
            root.scale_y = self.scale;
            root.x = (stage_width - bounds.width * self.scale) / 2.0;
        }
        invalidate_node_render(&self.root());
    }

    pub fn update(&mut self, delta: f64) {
        self.sounds.update();
        update_tweens(&self.tweens, delta);

        let events = std::mem::take(&mut *self.events.lock().unwrap());
        for event in events {
            match event {
                TileEvent::Dragged { id, dx, dy } => self.drag_tile(id, dx, dy),
                TileEvent::FadedOut { id } => {
                    remove_node_child(&self.tile_container, &self.tiles[id].node());
                    self.tiles[id].on_stage = false;
                }
            }
        }

        if std::mem::take(&mut self.need_to_check_matches) {
            let mut matched = self.find_matches(true);
            matched.extend(self.find_matches(false));
            self.score_matches(&matched);
            for run in &matched {
                for &id in run {
                    self.remove_tile(id);
                }
            }
            if !matched.is_empty() {
                self.update_score();
                self.drop_tiles();
            }
        }

        for tile in self.tiles.iter().filter(|tile| tile.on_stage) {
            invalidate_node_render(&tile.node());
        }
    }

    fn add_tile(&mut self, row: usize, column: usize, animate: bool) {
        // Rounding makes the first and last kinds half as likely as the rest, as in the original.
        let kind = (fastrand::f64() * (self.tile_images.len() - 1) as f64).round() as usize;

        let reusable = self
            .tiles
            .iter()
            .position(|tile| !tile.on_stage && tile.kind == kind);
        let id = reusable.unwrap_or_else(|| {
            let id = self.tiles.len();
            self.tiles.push(Tile::new(
                id,
                kind,
                &self.tile_images[kind],
                &self.interaction,
                &self.events,
            ));
            id
        });

        let tile = &mut self.tiles[id];
        tile.row = row;
        tile.column = column;
        tile.on_stage = true;
        if animate {
            tile.reset(tile_x(column), -TILE_STEP, 0.0);
            tile.move_to(
                &self.tweens,
                150.0 * (row + 1) as f64,
                tile_x(column),
                tile_y(row),
            );
            tile.fade_in(&self.tweens, (150.0 * (row as f64 - 2.0)).max(0.0));
        } else {
            tile.reset(tile_x(column), tile_y(row), 1.0);
        }
        add_node_child(&self.tile_container, &tile.node());
        self.board[row][column] = Some(id);
        self.need_to_check_matches = true;
    }

    fn drag_tile(&mut self, id: TileId, dx: f64, dy: f64) {
        let tile = &self.tiles[id];
        let from = (tile.row, tile.column);
        // The tile may have started moving, or been matched, since the pointer went down.
        if tile.is_moving() || self.board[from.0][from.1] != Some(id) {
            return;
        }
        let to = if dx.abs() > dy.abs() {
            (
                Some(from.0),
                if dx < 0.0 {
                    from.1.checked_sub(1)
                } else {
                    Some(from.1 + 1)
                },
            )
        } else {
            (
                if dy < 0.0 {
                    from.0.checked_sub(1)
                } else {
                    Some(from.0 + 1)
                },
                Some(from.1),
            )
        };
        if let (Some(row), Some(column)) = to
            && row < NUM_ROWS
            && column < NUM_COLUMNS
        {
            self.swap_tiles(from, (row, column));
        }
    }

    fn drop_tiles(&mut self) {
        for column in 0..NUM_COLUMNS {
            let mut spaces = 0;
            for row in (0..NUM_ROWS).rev() {
                let Some(id) = self.board[row][column] else {
                    spaces += 1;
                    continue;
                };
                if spaces > 0 {
                    let new_row = row + spaces;
                    self.board[row][column] = None;
                    self.board[new_row][column] = Some(id);
                    let tile = &mut self.tiles[id];
                    tile.row = new_row;
                    tile.move_to(
                        &self.tweens,
                        150.0 * spaces as f64,
                        tile_x(column),
                        tile_y(new_row),
                    );
                    self.need_to_check_matches = true;
                }
            }
            for row in (0..spaces).rev() {
                self.add_tile(row, column, true);
            }
        }
    }

    /// Runs of three or more equal, settled tiles along every row or every column.
    fn find_matches(&mut self, by_row: bool) -> Vec<Vec<TileId>> {
        let (lines, length) = if by_row {
            (NUM_ROWS, NUM_COLUMNS)
        } else {
            (NUM_COLUMNS, NUM_ROWS)
        };
        let mut matches = Vec::new();
        for line in 0..lines {
            let mut run: Vec<TileId> = Vec::new();
            for index in 0..length {
                let cell = if by_row {
                    self.board[line][index]
                } else {
                    self.board[index][line]
                };
                let settled = cell.filter(|&id| !self.tiles[id].is_moving());
                if cell.is_some() && settled.is_none() {
                    self.need_to_check_matches = true;
                }
                let continues = settled.is_some_and(|id| {
                    run.first()
                        .is_none_or(|&first| self.tiles[first].kind == self.tiles[id].kind)
                });
                if !continues {
                    keep_match(&mut matches, std::mem::take(&mut run));
                }
                run.extend(settled);
            }
            keep_match(&mut matches, run);
        }
        matches
    }

    fn remove_tile(&mut self, id: TileId) {
        let tile = &self.tiles[id];
        // A tile in both a row and a column match is listed twice.
        if self.board[tile.row][tile.column] != Some(id) {
            return;
        }
        self.board[tile.row][tile.column] = None;
        add_node_child_at(&self.tile_container, &tile.node(), 0);
        tile.fade_out(&self.tweens, &self.events);
    }

    fn score_matches(&mut self, matches: &[Vec<TileId>]) {
        for run in matches {
            self.sounds.play(match run.len() {
                3 => Sound::Match3,
                4 => Sound::Match4,
                _ => Sound::Match5,
            });
            self.score += (run.len() as u32 - 1).pow(2) * 50;
        }
    }

    fn swap_tiles(&mut self, from: Cell, to: Cell) {
        let (Some(tile), Some(other)) = (self.board[from.0][from.1], self.board[to.0][to.1]) else {
            return;
        };
        if self.tiles[other].is_moving() {
            return;
        }
        self.swap_cells(from, to);
        if self.find_matches(true).is_empty() && self.find_matches(false).is_empty() {
            self.swap_cells(from, to);
            return;
        }
        for (id, (row, column)) in [(tile, to), (other, from)] {
            let tile = &mut self.tiles[id];
            tile.row = row;
            tile.column = column;
            tile.move_to(&self.tweens, 300.0, tile_x(column), tile_y(row));
        }
        self.need_to_check_matches = true;
    }

    fn swap_cells(&mut self, a: Cell, b: Cell) {
        let previous = self.board[a.0][a.1];
        self.board[a.0][a.1] = self.board[b.0][b.1];
        self.board[b.0][b.1] = previous;
    }

    fn update_score(&mut self) {
        {
            let mut text = self.score_text.write().unwrap();
            set_bitmap_text_text(&mut text, &self.score.to_string());
            update_bitmap_text(&mut text, &BitmapTextGuardState::default());
        }
        let node: NodeRef = self.score_text.clone();
        invalidate_node_render(&node);
    }
}

#[cfg(test)]
impl PiratePigGame {
    pub fn score(&self) -> u32 {
        self.score
    }

    /// The first swap of neighbors that would make a match.
    pub fn find_move(&mut self) -> Option<(Cell, Cell)> {
        for row in 0..NUM_ROWS {
            for column in 0..NUM_COLUMNS {
                for to in [(row, column + 1), (row + 1, column)] {
                    if to.0 >= NUM_ROWS || to.1 >= NUM_COLUMNS {
                        continue;
                    }
                    self.swap_cells((row, column), to);
                    let matches =
                        !self.find_matches(true).is_empty() || !self.find_matches(false).is_empty();
                    self.swap_cells((row, column), to);
                    if matches {
                        return Some(((row, column), to));
                    }
                }
            }
        }
        None
    }

    /// A cell's center in window coordinates.
    pub fn tile_center(&self, (row, column): Cell) -> (f64, f64) {
        let root = self.root.read().unwrap();
        let x = TILE_CONTAINER_X + tile_x(column) + crate::tile::TILE_SIZE / 2.0;
        let y = TILE_CONTAINER_Y + tile_y(row) + crate::tile::TILE_SIZE / 2.0;
        (root.x + x * self.scale, root.y + y * self.scale)
    }
}

// Flight's TextLabel rasterizes through a 2D canvas, which no native host provides. BitmapText draws
// from a glyph atlas on the GPU instead, and the score only ever needs ten glyphs.
fn create_score_text() -> Ref<BitmapText> {
    const FAMILY: &str = "FreebooterUpdated";
    let host = create_text_host(None);
    let font = include_bytes!("../../../assets/fonts/FreebooterUpdated.ttf");
    load_font_bytes_with_text_host(&host, FAMILY, font, None).expect("load the score font");

    let rasterizer = get_text_host_glyph_capabilities(&host)
        .rasterizer
        .as_ref()
        .expect("rasterizer");
    let mut options = create_glyph_atlas_options(rasterizer);
    options.font_family = FAMILY.to_string();
    options.font_size = 60.0;
    options.width = 512;
    options.height = 256;
    let atlas = create_glyph_atlas(&options);
    // The host stops serving glyphs once dropped, so rasterize the digits while it is alive.
    for digit in '0'..='9' {
        get_glyph_atlas_entry(&atlas, digit.into()).expect("the score font has every digit");
    }

    let text = create_bitmap_text(Some(create_glyph_source_from_glyph_atlas(&atlas)));
    {
        let mut text = text.write().unwrap();
        set_bitmap_text_align(&mut text, BitmapTextAlign::Right);
        set_bitmap_text_wrap_width(&mut text, Some(SCORE_WIDTH as f32));
        text.x = CONTENT_WIDTH - SCORE_WIDTH;
        // The web version's 12, plus the space a TextLabel leaves above its first line.
        text.y = 19.0;
    }
    // Atlas glyphs are white.
    let node: NodeRef = text.clone();
    set_node_color_adjustments_tint(&node, 0x000000ff);
    text
}

fn keep_match(matches: &mut Vec<Vec<TileId>>, run: Vec<TileId>) {
    if run.len() >= 3 {
        matches.push(run);
    }
}

fn tile_x(column: usize) -> f64 {
    column as f64 * TILE_STEP
}

fn tile_y(row: usize) -> f64 {
    row as f64 * TILE_STEP
}
