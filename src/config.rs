#[derive(Clone)]
pub struct Config {
    pub width: usize,
    pub height: usize,
    pub tick_rate: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            width: 10,
            height: 20,
            tick_rate: 500,
        }
    }
}
