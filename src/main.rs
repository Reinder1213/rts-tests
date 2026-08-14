use macroquad::prelude::*;

mod hud;
mod unit;

use crate::unit::{AttackEvent, Faction, Unit, UnitOrder, UnitSprites};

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
        let mut attacks: Vec<AttackEvent> = Vec::new();

        clear_background(DARKGREEN);

        let delta_time = get_frame_time();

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

        // for unit in &mut units {
        // if unit.order() = UnitOrder::Attack(target) {
        //     unit.update(get_frame_time(), units[target])
        // } else {
        //     unit.update(get_frame_time(), None);
        // }

        // match unit.order() {
        //     UnitOrder::Attack(target) => {
        //         let target_unit = units[*target];

        //         unit.update(get_frame_time(), Some(target_unit));
        //     }

        //     _ => {
        //         unit.update(get_frame_time(), None);
        //     }
        // };
        // }

        for index in 0..units.len() {
            let target_position = match units[index].order() {
                UnitOrder::Attack(target_index) => Some(units[*target_index].position()),
                _ => None,
            };

            if let Some(attack_event) = units[index].update(delta_time, target_position) {
                attacks.push(attack_event);
            }
        }

        for attack in &attacks {
            println!("APPLY damage: {}", attack.damage);
            units[attack.target].take_damage(attack.damage);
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
