use macroquad::prelude::*;

mod hud;
mod unit;

use crate::{unit::Faction, unit::Unit, unit::UnitSprites};

#[macroquad::main("RTS POC")]
async fn main() {
    let mut units = vec![
        Unit::new(vec2(100.0, 100.0), "swordman", Faction::Player),
        Unit::new(vec2(220.0, 140.0), "spearman", Faction::Player),
        Unit::new(vec2(340.0, 220.0), "archer", Faction::Player),
        Unit::new(vec2(150.0, 290.0), "archer", Faction::Enemy),
    ];
    let mut selected_unit: Option<usize> = None;

    let unit_textures = UnitSprites {
        swordman: load_texture("assets/swordman.png").await.unwrap(),
        spearman: load_texture("assets/spearman.png").await.unwrap(),
        archer: load_texture("assets/archer.png").await.unwrap(),
    };

    for texture in [
        &unit_textures.swordman,
        &unit_textures.spearman,
        &unit_textures.archer,
    ] {
        texture.set_filter(FilterMode::Nearest);
    }

    loop {
        clear_background(DARKGREEN);

        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse: Vec2 = mouse_position().into();

            selected_unit = units.iter().position(|unit| unit.contains_point(mouse));
        }

        if is_mouse_button_pressed(MouseButton::Right) {
            if let Some(index) = selected_unit
                && units[index].is_player_controlled()
            {
                let mouse: Vec2 = mouse_position().into();

                let target_unit = units.iter().position(|unit| unit.contains_point(mouse));

                if let Some(target) = target_unit
                    && units[index].is_enemy_of(&units[target])
                {
                    units[index].attack(target);
                } else {
                    units[index].move_to(mouse);
                }
            }
        }

        for unit in &mut units {
            unit.update(get_frame_time());
        }

        for (index, unit) in units.iter().enumerate() {
            let is_selected = selected_unit == Some(index);

            unit.draw(is_selected);
        }

        // Draw HUD
        let selected = selected_unit.and_then(|index| units.get(index));
        hud::draw(selected, &unit_textures);

        next_frame().await;
    }
}
