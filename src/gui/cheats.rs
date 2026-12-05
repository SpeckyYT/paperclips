use paperclips::Float;

pub struct Cheats {
    pub time_speed: Float,
}

impl Default for Cheats {
    fn default() -> Self {
        Self {
            time_speed: 1.0,
        }
    }
}
