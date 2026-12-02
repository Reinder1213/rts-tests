use macroquad::prelude::*;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Faction {
    Player,
    Enemy,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnitKind {
    Swordman,
    Spearman,
    Archer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UnitId(pub usize);

pub enum UnitOrder {
    Idle,
    MoveTo(Vec2),
    Attack(UnitId),
}

pub struct AttackEvent {
    pub target: UnitId,
    pub damage: f32,
}

pub struct Unit {
    id: UnitId,
    position: Vec2,
    order: UnitOrder,
    path: VecDeque<Vec2>,
    path_target_cell: Option<IVec2>,
    current_cell: IVec2,
    next_cell: Option<IVec2>,
    radius: f32,
    speed: f32,
    kind: UnitKind,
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
    pub fn get(&self, kind: UnitKind) -> &Texture2D {
        match kind {
            UnitKind::Swordman => &self.swordman,
            UnitKind::Spearman => &self.spearman,
            UnitKind::Archer => &self.archer,
        }
    }
}

const COLOR_UNIT_FRIENDLY: Color = BLUE;
const COLOR_UNIT_ENEMY: Color = RED;
const COLOR_HEALTHBAR: Color = Color::from_rgba(145, 252, 73, 255);

impl Unit {
    pub fn new(id: UnitId, position: Vec2, kind: UnitKind, faction: Faction) -> Self {
        Self {
            id,
            position,
            order: UnitOrder::Idle,
            path: VecDeque::new(),
            path_target_cell: None,
            current_cell: IVec2::ZERO,
            next_cell: None,
            radius: 16.0,
            speed: 75.0,
            kind,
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
        is_blocked: bool,
    ) -> Option<AttackEvent> {
        match &mut self.order {
            UnitOrder::Idle => {
                // Just chilling
                None
            }

            UnitOrder::MoveTo(_target) => {
                if let Some(next_point) = self.path.front().copied() {
                    if !is_blocked {
                        let difference_path = next_point - self.position;
                        let distance_path = difference_path.length();

                        if distance_path > 1.0 {
                            self.position.x +=
                                (difference_path.x / distance_path) * self.speed * delta_time;
                            self.position.y +=
                                (difference_path.y / distance_path) * self.speed * delta_time;
                        } else {
                            self.path.pop_front();
                        }
                    }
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
                        if let Some(next_point) = self.path.front().copied() {
                            let difference = next_point - self.position;
                            let distance = difference.length();
                            let step = self.speed * delta_time;

                            if distance <= step {
                                self.position = next_point;
                                self.path.pop_front();
                            } else {
                                self.position += (difference / distance) * step;
                            }
                        }
                        None
                    } else {
                        // do some damage the target, or create a damage-to event
                        // ideally also have a sub attack mode or some way to tell the world what animation and/or sound should be played

                        if self.attack_timer <= 0.0 {
                            // signal that we want to damage target
                            self.attack_timer = self.attack_cooldown;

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
        match self.kind {
            UnitKind::Swordman => "Swordman",
            UnitKind::Spearman => "Spearman",
            UnitKind::Archer => "Archer",
        }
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

    pub fn kind(&self) -> UnitKind {
        self.kind
    }

    pub fn id(&self) -> UnitId {
        self.id
    }

    pub fn path(&self) -> &VecDeque<Vec2> {
        &self.path
    }

    pub fn path_target_cell(&self) -> Option<IVec2> {
        self.path_target_cell
    }

    pub fn current_cell(&self) -> IVec2 {
        self.current_cell
    }

    pub fn next_cell(&self) -> Option<IVec2> {
        self.next_cell
    }

    // Orders
    pub fn move_to(&mut self, position: Vec2, path: VecDeque<Vec2>) {
        self.order = UnitOrder::MoveTo(position);
        self.path = path;
        self.path_target_cell = None;
    }

    pub fn attack(&mut self, target: UnitId, path: VecDeque<Vec2>, target_cell: IVec2) {
        self.order = UnitOrder::Attack(target);
        self.path = path;
        self.path_target_cell = Some(target_cell);
    }

    pub fn take_damage(&mut self, damage: f32) {
        self.health -= damage;
    }

    pub fn set_current_cell(&mut self, cell: IVec2) {
        self.current_cell = cell;
    }

    pub fn set_next_cell(&mut self, cell: Option<IVec2>) {
        self.next_cell = cell;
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

    pub fn draw_path(&self, end: Vec2) {
        let color = Color::from_rgba(255, 255, 255, 150);

        let mut previous = self.position;

        for point in &self.path {
            draw_line(previous.x, previous.y, point.x, point.y, 2.0, color);

            previous = *point;
        }

        draw_line(previous.x, previous.y, end.x, end.y, 2.0, color);
    }
}
