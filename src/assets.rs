use macroquad::prelude::*;

use crate::unit::UnitSprites;

pub struct Assets {
    pub units: UnitSprites,
}

impl Assets {
    pub async fn load() -> Self {
        let units = UnitSprites {
            swordman: load_texture("assets/swordman.png").await.unwrap(),
            spearman: load_texture("assets/spearman.png").await.unwrap(),
            archer: load_texture("assets/archer.png").await.unwrap(),
        };

        for texture in [&units.swordman, &units.spearman, &units.archer] {
            texture.set_filter(FilterMode::Nearest);
        }

        Self { units }
    }
}
