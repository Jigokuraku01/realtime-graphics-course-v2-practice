mod app;
mod camera;
mod lights;
mod pipelines;
mod renderer;
mod scene;

use wgpu_app::AppConfig;

use crate::app::App;

fn main() {
    wgpu_app::run::<App>(AppConfig {
        title: "Homework 3: The Wooden Staircase",
        width: 1280,
        height: 720,
        srgb: true,
    });
}
