use bevy::prelude::*;

#[derive(Resource, Clone, Debug)]
pub struct Options {
    pub screenshot: Option<String>,
    pub size: (u32, u32),
    pub frames: u32,
    pub every: f32,
}
impl Options {
    pub fn read() -> Self {
        let a: Vec<String> = std::env::args().collect();
        Self {
            screenshot: a.get(1).cloned(),
            size: (1280, 720),
            frames: 1,
            every: 0.04,
        }
    }
    pub fn run_up(&self) -> f32 {
        0.2
    }
}
