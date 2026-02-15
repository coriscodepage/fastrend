use std::fmt::Debug;

use crate::sampler::Sampler;

pub trait Texture: Sync + Send + Debug {
    fn sample_texel(&self, u: f32, v: f32, sampler: &Sampler) -> [f32; 4];
    fn get_default_sampler(&self) -> &Sampler;
}

#[derive(Debug, Clone)]
pub struct TextureBinding<'a> {
    pub texture: &'a dyn Texture,
    pub sampler: Option<&'a Sampler>,
}

impl<'a> TextureBinding<'a> {
    pub fn new(texture: &'a dyn Texture, sampler: Option<&'a Sampler>) -> Self {
        Self {
            texture,
            sampler,
        }
    }

    pub fn get_sampler(&self) -> &Sampler {
        self.sampler.unwrap_or_else(|| self.texture.get_default_sampler())
    }
}

#[derive(Debug, Clone)]
pub struct RGBA8Texture {
    data: Vec<u8>,
    width: i32,
    height: i32,
    default_sampler: Sampler,
}

impl Texture for RGBA8Texture {
    fn sample_texel(&self, u: f32, v: f32, sampler: &Sampler) -> [f32; 4] {
        let u = u.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);
        let x = (u * (self.width as f32)) as usize;
        let y = (v * (self.height as f32)) as usize;
        let index = (y * (self.width as usize) + x) * 4;
        [
            (self.data[index] as f32) / 255.0,
            (self.data[index + 1] as f32) / 255.0,
            (self.data[index + 2] as f32) / 255.0,
            (self.data[index + 3] as f32) / 255.0,
        ]
    }
    
    fn get_default_sampler(&self) -> &Sampler {
        &self.default_sampler
    }
}

impl RGBA8Texture {
    pub fn new(data: Vec<u8>, width: i32, height: i32) -> Self {
        Self { data, width, height, default_sampler: Sampler::new() }
    }
    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }
}
