use macroquad::prelude::*;

pub struct Grid {
    pub cell_size: f32,
    pub width: usize,
    pub height: usize,
}

impl Grid {
    pub fn new(cell_size: f32, width: usize, height: usize) -> Self {
        Self {
            cell_size,
            width,
            height,
        }
    }

    pub fn draw(&self) {
        let pixel_width = self.width as f32 * self.cell_size;
        let pixel_height = self.height as f32 * self.cell_size;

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

    pub fn find_path(&self, start: IVec2, target: IVec2) -> Vec<IVec2> {
        let mut current = start;
        let mut path = vec![IVec2::new(current.x, current.y)];

        while current != target {
            let dx = (target.x - current.x).signum();
            let dy = (target.y - current.y).signum();

            current.x += dx;
            current.y += dy;

            path.push(current);
        }

        path
    }

    pub fn draw_path(&self, path: &Vec<IVec2>) {
        for pair in path.windows(2) {
            let from = self.cell_to_world(pair[0]);
            let to = self.cell_to_world(pair[1]);

            draw_line(from.x, from.y, to.x, to.y, 2.0, YELLOW);
        }
    }
}
