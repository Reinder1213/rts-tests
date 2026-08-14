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

pub struct AttackEvent {
    pub target: usize,
    pub damage: f32,
}

pub struct Unit {
    position: Vec2,
    order: UnitOrder,
    radius: f32,
    speed: f32,
    display_name: String,
    faction: Faction,
    health: f32,
    max_health: f32,
    attack_damage: f32,
    attack_range: f32,
    attack_cooldown: f32,
    attack_timer: f32,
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

const COLOR_UNIT_FRIENDLY: Color = BLUE;
const COLOR_UNIT_ENEMY: Color = RED;
const COLOR_HEALTHBAR: Color = Color::from_rgba(145, 252, 73, 255);

impl Unit {
    pub fn new(position: Vec2, display_name: &str, faction: Faction) -> Self {
        Self {
            position,
            order: UnitOrder::Idle,
            radius: 25.0,
            speed: 75.0,
            display_name: display_name.to_string(),
            faction,
            // hardcoded for now
            health: 10.0,
            max_health: 10.0,
            attack_damage: 2.0,
            attack_range: 25.0,
            attack_cooldown: 1.0,
            attack_timer: 1.0,
        }
    }

    pub fn update(
        &mut self,
        delta_time: f32,
        target_position: Option<Vec2>,
    ) -> Option<AttackEvent> {
        match &mut self.order {
            UnitOrder::Idle => {
                // Just chilling
                None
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

                None
            }

            UnitOrder::Attack(target) => {
                self.attack_timer -= delta_time;

                // here come the attack logic, whatever it might do?
                if let Some(target_position) = target_position {
                    let difference = target_position - self.position;
                    let distance = difference.length();

                    if distance > self.attack_range {
                        // Move towards target if not already there
                        self.position.x += (difference.x / distance) * self.speed * delta_time;
                        self.position.y += (difference.y / distance) * self.speed * delta_time;

                        None
                    } else {
                        // do some damage the target, or create a damage-to event
                        // ideally also have a sub attack mode or some way to tell the world what animation and/or sound should be played

                        if self.attack_timer <= 0.0 {
                            // signal that we want to damage target

                            self.attack_timer = self.attack_cooldown;

                            println!("CREATE attack event: target {}", target);
                            Some(AttackEvent {
                                target: *target,
                                damage: self.attack_damage,
                            })
                        } else {
                            None
                        }
                    }
                } else {
                    // Something may have gone wrong, back to Idle?
                    None
                }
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

    pub fn position(&self) -> Vec2 {
        self.position
    }

    // Orders
    pub fn move_to(&mut self, position: Vec2) {
        self.order = UnitOrder::MoveTo(position);
    }

    pub fn attack(&mut self, target: usize) {
        self.order = UnitOrder::Attack(target);
    }

    pub fn take_damage(&mut self, damage: f32) {
        println!("health before: {}, damage: {}", self.health, damage);

        self.health -= damage;

        println!("health after: {}", self.health);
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
        let color = if self.is_player_controlled() {
            COLOR_UNIT_FRIENDLY
        } else {
            COLOR_UNIT_ENEMY
        };

        draw_circle(self.position.x, self.position.y, self.radius, color);

        if is_selected {
            draw_circle_lines(self.position.x, self.position.y, self.radius, 2.0, WHITE);
        }

        if self.health < self.max_health || is_selected {
            let health_ratio = (self.health / self.max_health).clamp(0.0, 1.0);
            let health_bar_width = (self.radius * 2.0) * health_ratio;

            draw_rectangle(
                self.position.x - self.radius,
                self.position.y - self.radius - 20.0,
                self.radius * 2.0,
                10.0,
                RED,
            );
            draw_rectangle(
                self.position.x - self.radius,
                self.position.y - self.radius - 20.0,
                health_bar_width,
                10.0,
                COLOR_HEALTHBAR,
            );
        }
    }
}
