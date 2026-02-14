extern crate sdl3;
mod pipeline;

use sdl3::pixels::{Color, PixelFormat};
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::rect::Rect;
use sdl3::surface::Surface;
use std::sync::Arc;
use std::time::Duration;
use std::vec;

use crate::pipeline::raster::Rasterize;
use crate::pipeline::varyings::get_data;


pub fn main() {
    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("Render bender", 800, 600)
        .position_centered()
        .build()
        .unwrap();
    let mut canvas = window.into_canvas();
    let texture_creator = canvas.texture_creator();
    let mut tex = texture_creator.create_texture(PixelFormat::RGB24, sdl3::render::TextureAccess::Static, 800, 600).unwrap();
    let mut target = vec![0u8; 800 * 600 * 3];
    let mut event_pump = sdl_context.event_pump().unwrap();
    
    let slot = pipeline::varyings::VaryingSlot {
        offset: 0,
        size: 3,
        interpolation: pipeline::varyings::Interpolation::Smooth,
    }; 
    let layout = pipeline::varyings::VaryingLayout {
        slots: Arc::new([slot]),
        stride: 3,
    };
    let vertices: [f32; 9] = [
        -0.5, -0.5, 0.0,
         0.5, -0.5, 0.0,
         0.0,  0.5, 0.0
    ]; 
    'running: loop {
        let frame_start = std::time::Instant::now();
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }
        let vert1 = get_data(&layout, 0, 0, &vertices);
        let vert2 = get_data(&layout, 0, 1, &vertices);
        let vert3 = get_data(&layout, 0, 2, &vertices);
        Rasterize::triangle(vert1[0], vert1[1], vert1[2], vert2[0], vert2[1], vert2[2], vert3[0], vert3[1], vert3[2], &mut target, 800, 600);
        tex.update(Rect::new(0, 0, 800, 600), &target, 800 * 3).unwrap();
        canvas.copy(&tex, None, None).unwrap();
        canvas.present();
        let frame_time = frame_start.elapsed();
        std::println!("Frame time: {} ms", frame_time.as_millis());
        if frame_time < Duration::from_millis(16) {
            std::thread::sleep(Duration::from_millis(16) - frame_time);
        }
    }
}