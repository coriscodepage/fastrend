//#![feature(portable_simd)]
extern crate sdl3;
mod pipeline;
mod vec;
mod sampler;
mod texture;

use sdl3::pixels::{Color, PixelFormat};
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::rect::Rect;
use sdl3::surface::Surface;
use sdl3::sys::metadata::process;
use std::fs::{self, File};
use std::io::BufReader;
use std::sync::Arc;
use std::time::Duration;

use crate::pipeline::assembly::PrimitiveAssembly;
use crate::pipeline::raster::Rasterize;
use crate::pipeline::shaders::vertex::ProcessedVertecies;
use crate::pipeline::varyings::{DataType, Interpolation, VaryingBuffer, VaryingLayout, VaryingSlot};

struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

pub fn main() {

    let read = fs::read_to_string("african_head.obj").unwrap();
    let mut base_vertices = Vec::new();
    let mut indecies = Vec::new();
    let mut resulting_vertices = Vec::new();
    let mut base_uvs = Vec::new();
    let mut expanded_vertices = Vec::new();
    let mut expanded_uvs = Vec::new();
    read.lines().for_each(|line| {
        if line.starts_with("v ") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let x: f32 = parts[1].parse().unwrap();
            let y: f32 = -parts[2].parse::<f32>().unwrap();
            let z: f32 = parts[3].parse().unwrap();
            base_vertices.push(Vec3 { x, y, z });
        } else if line.starts_with("f ") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            for part in parts.iter().skip(1) {
                let face_parts: Vec<&str> = part.split('/').collect();
                let index: usize = face_parts[0].parse().unwrap();
                let texture_index: usize = face_parts[1].parse().unwrap();
                let vertex = &base_vertices[index - 1];
                expanded_vertices.push(Vec3 {
                    x: vertex.x,
                    y: vertex.y,
                    z: vertex.z,
                });
                let (u, v) = base_uvs[texture_index - 1];
                expanded_uvs.push((u, 1.0 - v));
                indecies.push(expanded_vertices.len() - 1);
            }
        } else if line.starts_with("vt ") {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let u: f32 = parts[1].parse().unwrap();
            let v: f32 = parts[2].parse().unwrap();
            base_uvs.push((u, v));
        }

    });
    let vertices = expanded_vertices;
    let texture_vers = expanded_uvs;

    for indecies in indecies.chunks(3) {
        let vert1 = &vertices[indecies[0]];
        resulting_vertices.push(vert1);
        let vert2 = &vertices[indecies[1]];
        resulting_vertices.push(vert2);
        let vert3 = &vertices[indecies[2]];
        resulting_vertices.push(vert3);
    }



    let decoder = png::Decoder::new(BufReader::new(File::open("african_head_diffuse.png").unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();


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
    let mut zbuffer = vec![-f32::INFINITY; 800 * 600];
    let mut event_pump = sdl_context.event_pump().unwrap();
    let mut buffer = VaryingBuffer::new(vertices.len() * 2);
    for (index, (u, v)) in texture_vers.iter().enumerate() {
        let base = index * 2;
        buffer.bits[base] = u.to_bits();
        buffer.bits[base + 1] = v.to_bits();
    }

    /*let vertices: [f32; 9] = [
        -0.5, -0.5, 0.0,
         0.5, -0.5, 0.0,
         0.0,  0.5, 0.0
    ];*/ 

    let layout = VaryingLayout::new(Arc::new([VaryingSlot::new(0, 2, Interpolation::Smooth, DataType::Float32)]), 4 * 2);
    let processed_vertices = ProcessedVertecies {
        positions: vertices.iter().map(|vert| vec::Vec4 { x: vert.x, y: vert.y, z: vert.z, w: 1.0 }).collect(),
        buffer,
        layout,
    };


    let mut start_time = std::time::Instant::now();
    let mut frame_count = 0;

    'running: loop {
        frame_count += 1;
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
        /*for (ind,tri) in resulting_vertices.chunks(3).enumerate() {
            let vert1 = tri[0];
            let vert2 = tri[1];
            let vert3 = tri[2];
            Rasterize::triangle(vert1.x, vert1.y, vert1.z, vert2.x, vert2.y, vert2.z, vert3.x, vert3.y, vert3.z, &mut target, 800, 600, (0, (ind*50) as u8, 255 - ind as u8));
        }*/
        //Rasterize::triangle(vertices[0], vertices[1], vertices[2], vertices[3], vertices[4], vertices[5], vertices[6], vertices[7], vertices[8], &mut target, 800, 600, (255, 0, 0));
        zbuffer.fill(-f32::INFINITY);
        let triangles = PrimitiveAssembly::assemble_triangles(&processed_vertices, &indecies);
        triangles.for_each(|tri| {
            Rasterize::triangle(&tri, &processed_vertices.layout, &mut target, 800, 600, &buf);
        });
        tex.update(Rect::new(0, 0, 800, 600), &target, 800 * 3).unwrap();
        canvas.copy(&tex, None, None).unwrap();
        canvas.present();
        if start_time.elapsed() > Duration::from_secs(1) {
            std::println!("FPS: {}", frame_count);
            start_time = std::time::Instant::now();
            frame_count = 0;
        }
        //return;
    }
}