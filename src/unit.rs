use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Faction {
    Player,
    Enemy,
}

pub enum UnitOrder {
    Idle,
    MoveTo(Vec2),
    Attack(usize),
}

pub struct Unit {
    position: Vec2,
    order: UnitOrder,
    radius: f32,
    speed: f32,
    display_name: String,
    faction: Faction,
}

pub struct UnitSprites {
    pub swordman: Texture2D,
    pub spearman: Texture2D,
    pub archer: Texture2D,
}

impl UnitSprites {
    pub fn by_name(&self, display_name: &str) -> Option<&Texture2D> {
        match display_name {
            "swordman" => Some(&self.swordman),
            "spearman" => Some(&self.spearman),
            "archer" => Some(&self.archer),
            _ => None,
        }
    }
}

impl Unit {
    pub fn new(position: Vec2, display_name: &str, faction: Faction) -> Self {
        Self {
            position,
            order: UnitOrder::Idle,
            radius: 25.0,
            speed: 75.0,
            display_name: display_name.to_string(),
            faction,
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        match &mut self.order {
            UnitOrder::Idle => {
                // Just chilling
            }

            UnitOrder::MoveTo(target) => {
                // # Prevent division by zero if already at the point
                let difference = *target - self.position;
                let distance = difference.length();

                if distance > 5.0 {
                    // Move towards target if not already there
                    self.position.x += (difference.x / distance) * self.speed * delta_time;
                    self.position.y += (difference.y / distance) * self.speed * delta_time;
                } else {
                    self.order = UnitOrder::Idle;
                }
            }

            UnitOrder::Attack(target) => {
                // here come the attack logic, whatever it might do?
            }
        }
    }

    // Getters
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn is_player_controlled(&self) -> bool {
        self.faction == Faction::Player
    }

    pub fn order(&self) -> &UnitOrder {
        &self.order
    }

    // Orders
    pub fn move_to(&mut self, position: Vec2) {
        self.order = UnitOrder::MoveTo(position);
    }

    pub fn attack(&mut self, target: usize) {
        self.order = UnitOrder::Attack(target);
    }

    // Helpers
    pub fn contains_point(&self, point: Vec2) -> bool {
        self.position.distance(point) < self.radius
    }

    pub fn is_enemy_of(&self, other: &Unit) -> bool {
        self.faction != other.faction
    }

    // Drawing
    pub fn draw(&self, is_selected: bool) {
        let color = if is_selected {
            YELLOW
        } else {
            if self.is_player_controlled() {
                BLUE
            } else {
                RED
            }
        };

        draw_circle(self.position.x, self.position.y, self.radius, color);
    }
}
