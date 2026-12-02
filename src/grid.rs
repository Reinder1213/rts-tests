use macroquad::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};

pub struct Grid {
    pub cell_size: f32,
    pub width: usize,
    pub height: usize,
    blocked: Vec<IVec2>,
}

impl Grid {
    pub fn new(cell_size: f32, width: usize, height: usize) -> Self {
        Self {
            cell_size,
            width,
            height,
            blocked: Vec::new(),
        }
    }

    pub fn draw(&self) {
        let pixel_width = self.width as f32 * self.cell_size;
        let pixel_height = self.height as f32 * self.cell_size;

        for cell in &self.blocked {
            let top_left = vec2(
                cell.x as f32 * self.cell_size,
                cell.y as f32 * self.cell_size,
            );

            draw_rectangle(
                top_left.x,
                top_left.y,
                self.cell_size,
                self.cell_size,
                DARKGRAY,
            );
        }

        for x_line in 0..=self.width {
            let x = x_line as f32 * self.cell_size;

            draw_line(x, 0.0, x, pixel_height, 1.0, WHITE);
        }

        for y_line in 0..=self.height {
            let y = y_line as f32 * self.cell_size;

            draw_line(0.0, y, pixel_width, y, 1.0, WHITE);
        }
    }

    pub fn world_to_cell(&self, position: Vec2) -> IVec2 {
        ivec2(
            (position.x / self.cell_size).floor() as i32,
            (position.y / self.cell_size).floor() as i32,
        )
    }

    pub fn cell_to_world(&self, cell: IVec2) -> Vec2 {
        vec2(
            cell.x as f32 * self.cell_size + self.cell_size / 2.0,
            cell.y as f32 * self.cell_size + self.cell_size / 2.0,
        )
    }

    pub fn find_path(&self, start: IVec2, target: IVec2) -> Option<Vec<IVec2>> {
        let mut frontier = VecDeque::new();
        let mut came_from: HashMap<IVec2, IVec2> = HashMap::new();

        frontier.push_back(start);
        came_from.insert(start, start);

        while let Some(current) = frontier.pop_front() {
            if current == target {
                break;
            }

            for next in self.neighbors(current) {
                if !self.in_bounds(next) {
                    continue;
                }

                if self.is_blocked(next) {
                    // println!("Skipping blocked cell {:?}", next);
                    continue;
                }

                if came_from.contains_key(&next) {
                    continue;
                }

                frontier.push_back(next);
                came_from.insert(next, current);
            }
        }

        if !came_from.contains_key(&target) {
            return None;
        }

        let mut current = target;
        let mut path = Vec::new();

        while current != start {
            path.push(current);
            current = came_from[&current];
        }

        path.reverse();
        Some(path)
    }

    pub fn find_path_avoiding(
        &self,
        start: IVec2,
        target: IVec2,
        dynamic_blocked: &HashSet<IVec2>,
    ) -> Option<Vec<IVec2>> {
        let mut frontier = VecDeque::new();
        let mut came_from: HashMap<IVec2, IVec2> = HashMap::new();

        frontier.push_back(start);
        came_from.insert(start, start);

        while let Some(current) = frontier.pop_front() {
            if current == target {
                break;
            }

            for next in self.neighbors(current) {
                if !self.in_bounds(next) {
                    continue;
                }

                if self.is_blocked(next) || dynamic_blocked.contains(&next) {
                    // println!("Skipping blocked cell {:?}", next);
                    continue;
                }

                if came_from.contains_key(&next) {
                    continue;
                }

                frontier.push_back(next);
                came_from.insert(next, current);
            }
        }

        if !came_from.contains_key(&target) {
            return None;
        }

        let mut current = target;
        let mut path = Vec::new();

        while current != start {
            path.push(current);
            current = came_from[&current];
        }

        path.reverse();
        Some(path)
    }

    pub fn block_cell(&mut self, cell: IVec2) {
        self.blocked.push(cell)
    }

    pub fn is_blocked(&self, cell: IVec2) -> bool {
        self.blocked.contains(&cell)
    }

    // -- HELPERS -- //

    fn neighbors(&self, cell: IVec2) -> Vec<IVec2> {
        vec![
            cell + ivec2(0, -1),  // N
            cell + ivec2(1, 0),   // E
            cell + ivec2(0, 1),   // S
            cell + ivec2(-1, 0),  // W
            cell + ivec2(1, -1),  // NE
            cell + ivec2(1, 1),   // SE
            cell + ivec2(-1, 1),  // SW
            cell + ivec2(-1, -1), // NW
        ]
    }

    fn in_bounds(&self, cell: IVec2) -> bool {
        cell.x >= 0 && cell.y >= 0 && cell.x < self.width as i32 && cell.y < self.height as i32
    }
}
