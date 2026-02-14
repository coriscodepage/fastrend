pub struct Rasterize {

}

impl Rasterize {
    pub fn new() -> Self {
        Self {

        }
    }

    #[inline(always)]
    fn signed_triangle_area(ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> f64 {
        0.5 * ((by - ay) * (bx + ax) + (cy - by) * (cx + bx) + (ay - cy) * (ax + cx)) as f64
    }

    pub fn triangle(ax_f: f32, ay_f: f32, az_f: f32, bx_f: f32, by_f: f32, bz_f: f32, cx_f: f32, cy_f: f32, cz_f: f32, target: &mut [u8], width: usize, height: usize) {
        let ax = (ax_f + 1.0) * width as f32 / 2.0;
        let bx = (bx_f + 1.0) * width as f32 / 2.0;
        let cx = (cx_f + 1.0) * width as f32 / 2.0;
        let ay = (ay_f + 1.0) * height as f32 / 2.0;
        let by = (by_f + 1.0) * height as f32 / 2.0;
        let cy = (cy_f + 1.0) * height as f32 / 2.0;
        let bbminx = ax.min(bx).min(cx) as i32; // bounding box for the triangle
        let bbminy = ay.min(by).min(cy) as i32; // defined by its top left and bottom right corners
        let bbmaxx = ax.max(bx).max(cx) as i32;
        let bbmaxy = ay.max(by).max(cy) as i32;
        let total_area = Self::signed_triangle_area(ax, ay, bx, by, cx, cy);
        if total_area < 1.0 { return; }
        for x_i in bbminx..=bbmaxx {
            for y_i in bbminy..=bbmaxy {
                let x = x_i as f32;
                let y = y_i as f32;
                let alpha = Self::signed_triangle_area(x, y, bx, by, cx, cy) / total_area;
                let beta  = Self::signed_triangle_area(x, y, cx, cy, ax, ay) / total_area;
                let gamma = Self::signed_triangle_area(x, y, ax, ay, bx, by) / total_area;
                if alpha < 0.0 || beta < 0.0 || gamma < 0.0 { continue; } // negative barycentric coordinate => the pixel is outside the triangle
                let z = alpha * az_f as f64 + beta * bz_f as f64 + gamma * cz_f as f64; // interpolate the z value using barycentric coordinates
                let idx = (y_i * 800 + x_i) as usize * 3;
                target[idx] = 255; // set the pixel color to white
                target[idx + 1] = 255;
                target[idx + 2] = 255;
            }
        }
    }
}