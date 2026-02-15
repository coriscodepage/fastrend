use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Interpolation {
    Flat,
    Smooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataType {
    Float32,
    Int32,
    Uint32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VaryingSlot {
    pub offset: usize,
    pub size: usize,
    pub interpolation: Interpolation,
    pub data_type: DataType,
}

impl VaryingSlot {
    pub fn new(offset: usize, size: usize, interpolation: Interpolation, data_type: DataType) -> Self {
        Self {
            offset,
            size,
            interpolation,
            data_type,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VaryingLayout {
    pub slots: Arc<[VaryingSlot]>,
    pub stride: usize,
}

impl VaryingLayout {
    pub fn new(slots: Arc<[VaryingSlot]>, stride: usize) -> Self {
        Self {
            slots: slots,
            stride,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VaryingBuffer {
    pub bits: Vec<u32>, 
}

impl VaryingBuffer {
    pub fn new(size: usize) -> Self {
        Self {
            bits: vec![0; size],
        }
    }

    pub fn set_f32(&mut self, index: usize, val: f32) {
        self.bits[index] = val.to_bits();
    }

    pub fn set_i32(&mut self, index: usize, val: i32) {
        self.bits[index] = val as u32;
    }

    pub fn set_u32(&mut self, index: usize, val: u32) {
        self.bits[index] = val;
    }

    pub fn get_f32(&self, index: usize) -> f32 {
        f32::from_bits(self.bits[index])
    }

    pub fn get_i32(&self, index: usize) -> i32 {
        self.bits[index] as i32
    }

    pub fn get_u32(&self, index: usize) -> u32 {
        self.bits[index]
    }

    pub fn set_data(&mut self, layout: &VaryingLayout, slot_index: usize, vertex_index: usize, data: &[u32]) {
        let slot = &layout.slots[slot_index];
        let offset = vertex_index * layout.stride / 4 + slot.offset / 4;
        self.bits[offset..offset + slot.size / 4].copy_from_slice(&data[0..slot.size / 4]);
    }

    /*pub fn get_data(&self, layout: &VaryingLayout, slot_index: usize, vertex_index: usize) -> &[f32] {
        let slot = &layout.slots[slot_index];
        let offset = vertex_index * layout.stride + slot.offset;
        &self.bits[offset..offset + slot.size]
    }*/
}

