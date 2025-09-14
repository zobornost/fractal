use bevy::prelude::*;

pub fn add_cube_mesh(vertices: &mut Vec<Vec3>, indices: &mut Vec<u32>, pos: Vec3) {
    add_cube_mesh_with_size(vertices, indices, pos, 1.0);
}

pub fn add_cube_mesh_with_size(vertices: &mut Vec<Vec3>, indices: &mut Vec<u32>, pos: Vec3, size: f32) {
    let base_vertex = vertices.len() as u32;
    
    // Define cube vertices (8 corners)
    let cube_vertices = [
        pos + Vec3::new(0.0, 0.0, 0.0),    // 0: bottom-left-front
        pos + Vec3::new(size, 0.0, 0.0),   // 1: bottom-right-front
        pos + Vec3::new(size, size, 0.0),  // 2: top-right-front
        pos + Vec3::new(0.0, size, 0.0),   // 3: top-left-front
        pos + Vec3::new(0.0, 0.0, size),   // 4: bottom-left-back
        pos + Vec3::new(size, 0.0, size),  // 5: bottom-right-back
        pos + Vec3::new(size, size, size), // 6: top-right-back
        pos + Vec3::new(0.0, size, size),  // 7: top-left-back
    ];

    vertices.extend_from_slice(&cube_vertices);

    // Define cube faces with correct counter-clockwise winding when viewed from outside
    let cube_indices = [
        // Front face (z = 0) - counter-clockwise
        0, 3, 2, 0, 2, 1,
        // Back face (z = size) - counter-clockwise
        4, 5, 6, 4, 6, 7,
        // Left face (x = 0) - counter-clockwise
        4, 7, 3, 4, 3, 0,
        // Right face (x = size) - counter-clockwise
        1, 2, 6, 1, 6, 5,
        // Bottom face (y = 0) - counter-clockwise
        4, 0, 1, 4, 1, 5,
        // Top face (y = size) - counter-clockwise
        3, 7, 6, 3, 6, 2,
    ];

    indices.extend(cube_indices.iter().map(|&i| i + base_vertex));
}

pub fn add_wireframe_cube(vertices: &mut Vec<Vec3>, indices: &mut Vec<u32>, pos: Vec3, size: Vec3) {
    let base_vertex = vertices.len() as u32;
    
    // Define the 8 corners of the wireframe cube
    let corners = [
        pos + Vec3::new(0.0, 0.0, 0.0),           // 0: bottom-left-front
        pos + Vec3::new(size.x, 0.0, 0.0),        // 1: bottom-right-front
        pos + Vec3::new(size.x, size.y, 0.0),     // 2: top-right-front
        pos + Vec3::new(0.0, size.y, 0.0),        // 3: top-left-front
        pos + Vec3::new(0.0, 0.0, size.z),        // 4: bottom-left-back
        pos + Vec3::new(size.x, 0.0, size.z),     // 5: bottom-right-back
        pos + Vec3::new(size.x, size.y, size.z),  // 6: top-right-back
        pos + Vec3::new(0.0, size.y, size.z),     // 7: top-left-back
    ];
    
    vertices.extend_from_slice(&corners);
    
    // Define the 12 edges of the wireframe cube
    let edges = [
        // Bottom face edges
        0, 1, 1, 5, 5, 4, 4, 0,
        // Top face edges
        3, 2, 2, 6, 6, 7, 7, 3,
        // Vertical edges
        0, 3, 1, 2, 4, 7, 5, 6,
    ];
    
    indices.extend(edges.iter().map(|&i| i + base_vertex));
}
