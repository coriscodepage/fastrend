use std::sync::Arc;

pub enum Interpolation {
    Flat,
    Smooth,
}

pub struct VaryingSlot {
    pub offset: usize,
    pub size: usize,
    pub interpolation: Interpolation,
}

pub struct VaryingLayout {
    pub slots: Arc<[VaryingSlot]>,
    pub stride: usize,
}

pub fn get_data<'a>(layout: &VaryingLayout, slot_index: usize, vertex_index: usize, data: &'a [f32]) -> &'a [f32] {
    let slot = &layout.slots[slot_index];
    let offset = vertex_index * layout.stride + slot.offset;
    &data[offset..offset + slot.size]
}
