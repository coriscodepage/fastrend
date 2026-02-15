use crate::{pipeline::shaders::vertex::ProcessedVertecies, vec::Vec4};

#[derive(Debug, Clone, PartialEq)]
pub struct Triangle<'a> {
    pub positions: [&'a Vec4; 3],
    pub varyings: [&'a [u32]; 3],
    //pub clockwise: bool,
}

pub struct PrimitiveAssembly {
    
}

impl PrimitiveAssembly {
    fn winding_order(p0: &Vec4, p1: &Vec4, p2: &Vec4) -> bool {
        let edge1_x = p1.x - p0.x;
        let edge1_y = p1.y - p0.y;
        let edge2_x = p2.x - p0.x;
        let edge2_y = p2.y - p0.y;
        edge1_x * edge2_y - edge1_y * edge2_x < 0.0
    }

    pub fn assemble_triangles<'a>(vertices: &'a ProcessedVertecies, indecies: &'a [usize]) -> impl Iterator<Item = Triangle<'a>> {
        indecies.chunks_exact(3).map(move |chunk| {
            let p0 = &vertices.positions[chunk[0]];
            let p1 = &vertices.positions[chunk[1]];
            let p2 = &vertices.positions[chunk[2]];
            let v0 = vertices.get_vertex(chunk[0]);
            let v1 = vertices.get_vertex(chunk[1]);
            let v2 = vertices.get_vertex(chunk[2]);
            Triangle {
                positions: [p0, p1, p2],
                varyings: [v0, v1, v2],
                //clockwise: Self::winding_order(p0, p1, p2),
            }
        })
    }
}