pub trait VertexShader {
    fn run(&self, input: &[f32], output: &mut [f32]);
}