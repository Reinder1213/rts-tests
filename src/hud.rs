use macroquad::prelude::*;

use crate::unit::{Unit, UnitOrder, UnitSprites};

pub fn draw(selected_unit: Option<&Unit>, textures: &UnitSprites) {
    let hud_height = 160.0;
    let hud_y = screen_height() - hud_height;

    draw_rectangle(0.0, hud_y, screen_width(), hud_height, GRAY);

    if let Some(unit) = selected_unit {
        let faction = if unit.is_player_controlled() {
            "(YOU)"
        } else {
            "(ENEMY)"
        };
        let faction_color = if unit.is_player_controlled() {
            BLUE
        } else {
            RED
        };

        let order = match unit.order() {
            UnitOrder::Idle => "Idle".to_string(),

            UnitOrder::MoveTo(target) => {
                format!("Moving to: {:.0}, {:.0}", target.x, target.y)
            }

            UnitOrder::Attack(target) => {
                format!("Attacking unit: {}", target.0)
            }
        };

        draw_text(unit.display_name(), 180.0, hud_y + 30.0, 20.0, WHITE);
        draw_text(faction, 180.0, hud_y + 50.0, 20.0, faction_color);
        draw_text(&order, 180.0, hud_y + 70.0, 20.0, WHITE);
        draw_text(
            format!("current_cell: {}", unit.current_cell()),
            180.0,
            hud_y + 90.0,
            20.0,
            WHITE,
        );

        let texture = textures.get(unit.kind());

        draw_texture_ex(
            texture,
            20.0,
            hud_y + 20.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(120.0, 120.0)),
                ..Default::default()
            },
        );
    }
}
