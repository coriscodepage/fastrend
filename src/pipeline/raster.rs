use crate::pipeline::{ assembly::Triangle, varyings::{VaryingLayout, VaryingSlot} };

pub struct Rasterize {}

impl Rasterize {
    #[inline(always)]
    fn edge_function(ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> f32 {
        (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
    }

    #[inline]
    fn interpolate_triangle(
        src0: &[u32],
        src1: &[u32],
        src2: &[u32],
        alpha: f32,
        beta: f32,
        gamma: f32,
        dst: &mut [u32],
        slots: &[VaryingSlot],
        
    ) {
        for slot in slots.iter() {
            match slot.interpolation {
                super::varyings::Interpolation::Flat => {
                    let idx = slot.offset;
                    dst[slot.offset..slot.offset + slot.size].copy_from_slice(
                        &src0[idx..idx + slot.size]
                    );
                }
                super::varyings::Interpolation::Smooth => {
                    if slot.data_type != super::varyings::DataType::Float32 {
                        let idx = slot.offset;
                        dst[slot.offset..slot.offset + slot.size].copy_from_slice(
                            &src0[idx..idx + slot.size]
                        );
                    }
                    let mut component = 0;
                    while component < slot.size {
                        unsafe {
                            let idx = slot.offset.unchecked_add(component);
                            let val0 = f32::from_bits(*src0.get_unchecked(idx));
                            let val1 = f32::from_bits(*src1.get_unchecked(idx));
                            let val2 = f32::from_bits(*src2.get_unchecked(idx));
                            let interpolated = alpha * val0 + beta * val1 + gamma * val2;
                            *dst.get_unchecked_mut(idx) = interpolated.to_bits();
                        }
                        component = unsafe { component.unchecked_add(1) };
                    }
                }
            }
        }
    }

    pub fn triangle(
        triangle: &Triangle,
        layout: &VaryingLayout,
        target: &mut [u8],
        width: usize,
        height: usize,
        tex: &[u8]
    ) {
        let ax = ((triangle.positions[0].x + 1.0) * (width as f32)) / 2.0;
        let bx = ((triangle.positions[1].x + 1.0) * (width as f32)) / 2.0;
        let cx = ((triangle.positions[2].x + 1.0) * (width as f32)) / 2.0;
        let ay = ((triangle.positions[0].y + 1.0) * (height as f32)) / 2.0;
        let by = ((triangle.positions[1].y + 1.0) * (height as f32)) / 2.0;
        let cy = ((triangle.positions[2].y + 1.0) * (height as f32)) / 2.0;

        let bbminx = ax.min(bx).min(cx).floor() as i32;
        let bbminy = ay.min(by).min(cy).floor() as i32;
        let bbmaxx = ax.max(bx).max(cx).ceil() as i32;
        let bbmaxy = ay.max(by).max(cy).ceil() as i32;

        let area = Self::edge_function(ax, ay, bx, by, cx, cy);
        if area > -1.0 {
            return;
        }

        let inv_area = 1.0 / area;

        // let min_x = bbminx.clamp(0, width as i32 - 1);
        // let min_y = bbminy.clamp(0, height as i32 - 1);
        // let max_x = bbmaxx.clamp(0, width as i32 - 1);
        // let max_y = bbmaxy.clamp(0, height as i32 - 1);


        let varyings_data = &mut [0u32; 32]; // INFO: Magic number

        let e0_dx = -(cy - by);
        let e0_dy = cx - bx;
        let e1_dx = -(ay - cy);
        let e1_dy = ax - cx;
        let e2_dx = -(by - ay);
        let e2_dy = bx - ax;

        let start_x = bbminx as f32;
        let start_y = bbminy as f32;
        let mut w0_row = Self::edge_function(bx, by, cx, cy, start_x, start_y);
        let mut w1_row = Self::edge_function(cx, cy, ax, ay, start_x, start_y);
        let mut w2_row = Self::edge_function(ax, ay, bx, by, start_x, start_y);

        let mut y_i = bbminy as usize;
        let slots = &layout.slots;
        while y_i <= bbmaxy as usize {
            let base_idx = ( y_i * width ) * 3;
            let mut w0 = w0_row;
            let mut w1 = w1_row;
            let mut w2 = w2_row;
            let mut x_i = bbminx;
            while x_i <= bbmaxx {
                let inside = w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0;
                if !inside {
                    w0 += e0_dx;
                    w1 += e1_dx;
                    w2 += e2_dx;
                    x_i += 1;
                    continue;
                }
                let alpha = w0 * inv_area;
                let beta = w1 * inv_area;
                let gamma = w2 * inv_area;
                unsafe {
                    let depth =
                        alpha * triangle.positions.get_unchecked(0).z +
                        beta * triangle.positions.get_unchecked(1).z +
                        gamma * triangle.positions.get_unchecked(2).z;
                    let z_idx = (y_i as usize).unchecked_mul(width as usize).unchecked_add(x_i as usize);
                    /*if depth < *zbuffer.get_unchecked(z_idx) {
                        w0 += e0_dx;
                        w1 += e1_dx;
                        w2 += e2_dx;
                        x_i += 1;
                        continue;
                    }
                    *zbuffer.get_unchecked_mut(z_idx) = depth;*/
                }
                Self::interpolate_triangle(
                    unsafe { triangle.varyings.get_unchecked(0) },
                    unsafe { triangle.varyings.get_unchecked(1) },
                    unsafe { triangle.varyings.get_unchecked(2) },
                    alpha,
                    beta,
                    gamma,
                    varyings_data,
                    slots,
                );

                let idx = base_idx + (x_i as usize) * 3;
                let u = f32::from_bits(varyings_data[0]);
                let v = f32::from_bits(varyings_data[1]);
                let tex_x = unsafe { (u * 1023.0).to_int_unchecked::<usize>() };
                let tex_y = unsafe { (v * 1023.0).to_int_unchecked::<usize>() };
                let tex_idx = (tex_y * 1024 + tex_x) * 3;
                unsafe  {
                let r = *tex.get_unchecked(tex_idx);
                let g = *tex.get_unchecked(tex_idx.unchecked_add(1));
                let b = *tex.get_unchecked(tex_idx.unchecked_add(2));
                *target.get_unchecked_mut(idx) = r;
                *target.get_unchecked_mut(idx.unchecked_add(1)) = g;
                *target.get_unchecked_mut(idx.unchecked_add(2)) = b;
                }
                w0 += e0_dx;
                w1 += e1_dx;
                w2 += e2_dx;
                x_i = unsafe { x_i.unchecked_add(1) };
            }

            w0_row += e0_dy;
            w1_row += e1_dy;
            w2_row += e2_dy;
            y_i = unsafe { y_i.unchecked_add(1) };
        }
    }
}
