use crate::{sampler::Sampler, texture::TextureBinding};


pub struct Resources<'a> {
    pub uniforms: &'a [u32], // INFO: Unmutable shared data.
    pub storage_buffers: &'a [BufferView], // INFO: Mutable shared data.
    pub bindings: &'a [TextureBinding<'a>], // INFO: Textures and optional Sampler Objects.
}

impl Resources<'_> {
    pub fn new<'a>(bindings: &'a [TextureBinding<'a>]) -> Resources<'a> {
        Resources {
            uniforms: &[], // TODO!
            storage_buffers: &[], // TODO!
            bindings,
        }
    }

}

#[derive(Debug, Copy, Clone)]
pub struct BufferView {
    pub ptr: *mut u32,
    pub len: usize,
}

unsafe impl Send for BufferView {}
unsafe impl Sync for BufferView {}

impl BufferView {
    // TODO: Sync + Bariers.
    /// # FIXME: WILD abuse of Rust's safety system. Complete type erasure. Like Any but worse.
    pub unsafe fn from_vec<T>(vec: &mut Vec<T>) -> Self {
        let ptr = vec.as_mut_ptr() as *mut u32;
        let len = vec.len() * std::mem::size_of::<T>();
        Self { ptr, len }
    }

    /// # Safety: The caller must ensure that the type T is correct and that the buffer is not mutated while the slice exists. 
    pub unsafe fn as_slice<T>(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.ptr as *const T, self.len / size_of::<T>()) }
    }

    /// # Safety: Well, it has none. Just be careful
    pub unsafe fn as_mut_slice<T>(&self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr as *mut T, self.len / size_of::<T>()) }
    }
}