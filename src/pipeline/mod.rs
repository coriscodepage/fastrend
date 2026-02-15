pub mod raster;
pub mod varyings;
pub mod shaders;
pub mod assembly;

use std::sync::Arc;

use crate::pipeline::{shaders::{fragment::FragmentShader, vertex::VertexShader}, varyings::VaryingLayout};


pub struct Pipeline<VS: VertexShader, FS: FragmentShader> {
    active_layout: Arc<VaryingLayout>,
    vertex_shader: VS,
    fragment_shader: FS,
}

impl<VS: VertexShader, FS: FragmentShader> Pipeline<VS, FS> {
    pub fn new(vertex_shader: VS, fragment_shader: FS, layout: Arc<VaryingLayout>) -> Self {
        Self {
            active_layout: layout,
            vertex_shader,
            fragment_shader,
        }
    }

    pub fn run(&self) {
        //self.vertex_shader.run(vertex_input, vertex_output);
        //self.fragment_shader.run(fragment_input, fragment_output);
    }
}