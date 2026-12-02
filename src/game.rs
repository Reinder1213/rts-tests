use macroquad::prelude::*;
use std::collections::HashMap;

use crate::{
    grid::Grid,
    unit::{Unit, UnitId, UnitOrder},
};

pub struct Game {
    units: Vec<Unit>,
    selected_unit: Option<UnitId>,
}

impl Game {
    pub fn new(units: Vec<Unit>) -> Self {
        Self {
            units,
            selected_unit: None,
        }
    }

    pub fn handle_input(&mut self, grid: &Grid) {
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse: Vec2 = mouse_position().into();

            self.selected_unit = self
                .units
                .iter()
                .find(|unit| unit.contains_point(mouse))
                .map(|unit| unit.id());
        }

        if is_mouse_button_pressed(MouseButton::Right) {
            // state selected_unit (id) -> index of unit with id -> player
            if let Some(selected_id) = self.selected_unit
                && let Some(selected_index) = self.unit_index(selected_id)
            // && self.units[selected_index].is_player_controlled()
            {
                let mouse: Vec2 = mouse_position().into();

                let target_unit = self
                    .units
                    .iter()
                    .find(|unit| unit.contains_point(mouse))
                    .map(|unit| unit.id());

                if let Some(target_id) = target_unit
                    && let Some(target_index) = self.unit_index(target_id)
                    && self.units[selected_index].is_enemy_of(&self.units[target_index])
                {
                    // ATTACK LOGIC
                    let target_position = self.units[target_index].position();

                    let start = grid.world_to_cell(self.units[selected_index].position());
                    let end = grid.world_to_cell(target_position);

                    if let Some(path) = grid.find_path(start, end) {
                        let converted_path = path
                            .into_iter()
                            .map(|cell| grid.cell_to_world(cell))
                            .collect();

                        self.units[selected_index].attack(target_id, converted_path, end);
                    }
                } else {
                    // MOVE LOGIC
                    let start = grid.world_to_cell(self.units[selected_index].position());
                    let end: IVec2 = grid.world_to_cell(mouse);

                    if let Some(path) = grid.find_path(start, end) {
                        let converted_path = path
                            .into_iter()
                            .map(|cell| grid.cell_to_world(cell))
                            .collect();
                        self.units[selected_index].move_to(mouse, converted_path);
                    } else {
                        println!("Path not found");
                    }
                }
            }
        }
    }

    pub fn update(&mut self, grid: &Grid, delta_time: f32) {
        let mut attacks = Vec::new();
        let mut occupied_cells = HashMap::new();

        for unit in &self.units {
            occupied_cells.insert(unit.current_cell(), unit.id());
        }

        for unit in &self.units {
            if let Some(next_cell) = unit.next_cell() {
                if let Some(other_unit_id) = occupied_cells.get(&next_cell) {
                    if *other_unit_id != unit.id() {
                        println!(
                            "Unit {:?} want {:?}, but unit {:?} is there",
                            unit.id(),
                            next_cell,
                            other_unit_id
                        )
                    }
                }
            }
        }

        for index in 0..self.units.len() {
            // -- set occupancy -- //
            let cell_position = grid.world_to_cell(self.units[index].position());
            self.units[index].set_current_cell(cell_position);

            if let Some(next_waypoint) = self.units[index].path().front() {
                let next_cell_position = grid.world_to_cell(*next_waypoint);
                self.units[index].set_next_cell(Some(next_cell_position));
            } else {
                self.units[index].set_next_cell(None);
            }

            // -- target logic -- //
            let attack_target_id = match self.units[index].order() {
                UnitOrder::Attack(target_id) => Some(*target_id),
                _ => None,
            };

            let mut target_position: Option<Vec2> = None;

            if let Some(target_id) = attack_target_id {
                if let Some(target_index) = self.unit_index(target_id) {
                    let position = self.units[target_index].position();
                    target_position = Some(position);
                    let target_cell = grid.world_to_cell(position);

                    if self.units[index].path_target_cell() != Some(target_cell) {
                        // calculate replacement path
                        let current_unit_cell = grid.world_to_cell(self.units[index].position());
                        if let Some(path) = grid.find_path(current_unit_cell, target_cell) {
                            let converted_path = path
                                .into_iter()
                                .map(|cell| grid.cell_to_world(cell))
                                .collect();

                            self.units[index].attack(target_id, converted_path, target_cell);
                        }
                    }
                }
            }

            // -- update logic -- //
            let mut is_blocked = false;
            if let Some(next_cell) = self.units[index].next_cell() {
                if let Some(other_unit_id) = occupied_cells.get(&next_cell) {
                    if *other_unit_id != self.units[index].id() {
                        is_blocked = true;

                        if let Some(target_position) = target_position {
                            let target_cell = grid.world_to_cell(target_position);

                            if target_cell == next_cell {
                                is_blocked = false;
                            }
                        }
                    }
                }
            }
            if let Some(attack_event) =
                self.units[index].update(delta_time, target_position, is_blocked)
            {
                attacks.push(attack_event);
            }
        }

        for attack in &attacks {
            if let Some(target_index) = self.unit_index(attack.target) {
                println!("APPLY damage: {}", attack.damage);
                self.units[target_index].take_damage(attack.damage);
            }
        }
    }

    pub fn draw(&self) {
        for unit in self.units.iter() {
            let is_selected = self.selected_unit == Some(unit.id());

            unit.draw(is_selected);

            if is_selected {
                match unit.order() {
                    UnitOrder::MoveTo(target) => {
                        unit.draw_path(*target);
                    }

                    UnitOrder::Attack(target_id) => {
                        if let Some(target_index) = self.unit_index(*target_id) {
                            let target_position = self.units[target_index].position();
                            unit.draw_path(target_position);
                        }
                    }

                    UnitOrder::Idle => {}
                }
            }
        }
    }

    // -- helper -- //

    fn unit_index(&self, id: UnitId) -> Option<usize> {
        self.units.iter().position(|unit| unit.id() == id)
    }

    pub fn selected_unit(&self) -> Option<&Unit> {
        if let Some(selected_unit_id) = self.selected_unit {
            self.units.iter().find(|unit| unit.id() == selected_unit_id)
        } else {
            None
        }
    }
}
