use crate::{ pipeline::varyings::{ VaryingBuffer, VaryingLayout }, vec::Vec4 };

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessedVertecies {
    pub positions: Vec<Vec4>,
    pub buffer: VaryingBuffer,
    pub layout: VaryingLayout,
}

impl ProcessedVertecies {
    pub fn new(positions: Vec<Vec4>, buffer: VaryingBuffer, layout: VaryingLayout) -> Self {
        let (clipped_positions, clipped_buffer) = Self::clip(&positions, &buffer, &layout);
        Self {
            positions: clipped_positions,
            buffer: clipped_buffer,
            layout,
        }
    }
    pub fn get_vertex(&self, index: usize) -> &[u32] {
        let start = (index * self.layout.stride) / 4; // FIXME: Kinda bad vro
        let end = start + self.layout.stride / 4;
        &self.buffer.bits[start..end]
    }

    #[inline]
    fn clip(
        positions: &Vec<Vec4>,
        buffer: &VaryingBuffer,
        layout: &VaryingLayout
    ) -> (Vec<Vec4>, VaryingBuffer) {
        let mut clipped_positions = Vec::new();
        let mut clipped_buffer = VaryingBuffer::new(buffer.bits.len() / 2); // FIXME: Assuming half of the vertices will be clipped, which is not always the case
        for (i, position) in positions.into_iter().enumerate() {
            if
                position.x >= -position.w &&
                position.x <= position.w &&
                position.y >= -position.w &&
                position.y <= position.w &&
                position.z >= -position.w &&
                position.z <= position.w
            {
                clipped_positions.push(*position);

                let start = (i * layout.stride) / 4; // FIXME: Kinda bad vro
                let end = start + layout.stride / 4;
                let vertex_data = &buffer.bits[start..end];
                clipped_buffer.bits.extend_from_slice(vertex_data);
            }
        }
        (clipped_positions, clipped_buffer)
    }
}

pub trait VertexShader {
    fn run(&self, input: &[f32], output: &mut [f32]);
}
