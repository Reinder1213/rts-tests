use macroquad::prelude::*;

mod assets;
mod game;
mod grid;
mod hud;
mod unit;

use crate::assets::Assets;
use crate::game::Game;
use crate::grid::Grid;
use crate::unit::{Faction, Unit, UnitId, UnitKind};

#[macroquad::main("RTS POC")]
async fn main() {
    let units = vec![
        Unit::new(
            UnitId(1),
            vec2(100.0, 100.0),
            UnitKind::Swordman,
            Faction::Player,
        ),
        Unit::new(
            UnitId(2),
            vec2(220.0, 140.0),
            UnitKind::Spearman,
            Faction::Player,
        ),
        Unit::new(
            UnitId(3),
            vec2(340.0, 220.0),
            UnitKind::Archer,
            Faction::Player,
        ),
        Unit::new(
            UnitId(4),
            vec2(150.0, 290.0),
            UnitKind::Swordman,
            Faction::Enemy,
        ),
    ];

    let assets = Assets::load().await;
    let mut game = Game::new(units);
    let mut grid = Grid::new(32.0, 20, 20);

    for y in 4..12 {
        grid.block_cell(ivec2(8, y));
    }

    for x in 8..11 {
        grid.block_cell(ivec2(x, 4));
    }

    for y in 4..10 {
        grid.block_cell(ivec2(11, y));
    }

    for y in 0..10 {
        grid.block_cell(ivec2(16, y));
    }

    loop {
        clear_background(DARKGREEN);

        let delta_time = get_frame_time();

        grid.draw();

        game.handle_input(&grid);
        game.update(&grid, delta_time);
        game.draw();

        hud::draw(game.selected_unit(), &assets.units);

        next_frame().await;
    }
}
