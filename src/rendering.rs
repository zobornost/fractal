use bevy::prelude::*;
use bevy::pbr::MeshMaterial3d;
use crate::voxel::{Voxel, VoxelLevel, WorldVoxel};
use crate::mesh::add_cube_mesh_with_size;
use crate::noise::{NestedNoiseConfig, should_fill_child, generate_complete_hierarchy};
use oktree::prelude::*;

// Color mapping function based on voxel level
pub fn level_to_color(level: &VoxelLevel) -> Color {
    match level {
        VoxelLevel::Level0 => Color::srgb(1.0, 0.0, 0.0),     // Red - level 0 (solid)
        VoxelLevel::Level1 => Color::srgb(1.0, 0.5, 0.0),     // Orange - level 1
        VoxelLevel::Level2 => Color::srgb(1.0, 0.5, 0.0),     // Orange - level 2
        VoxelLevel::Level3 => Color::srgb(1.0, 0.75, 0.0),    // Orange-yellow - level 3
        VoxelLevel::Level4 => Color::srgb(1.0, 1.0, 0.0),     // Yellow - level 4
        VoxelLevel::Level5 => Color::srgb(0.5, 1.0, 0.0),     // Yellow-green - level 5
        VoxelLevel::Level6 => Color::srgb(0.0, 1.0, 0.0),     // Green - level 6
        VoxelLevel::Level7 => Color::srgb(0.0, 1.0, 0.5),     // Green-cyan - level 7
        VoxelLevel::Bit => Color::srgb(0.0, 1.0, 1.0),        // Cyan - bit level
    }
}

/// Generate voxels using the new nested noise system
/// Only renders the highest level (most detailed) voxels that should be filled
fn generate_nested_voxels(world: &mut WorldVoxel, config: &NestedNoiseConfig) {
    // Generate the complete hierarchy using nested noise
    let hierarchy = generate_complete_hierarchy(8, config);
    
    // Only render the highest level (Level 7) - the most detailed voxels
    let highest_level = 7;
    let level_size = 2_u32.pow(highest_level);
    let voxel_level = VoxelLevel::Level7;
    
    let level_data = &hierarchy[highest_level as usize];
    
    for x in 0..level_size {
        for y in 0..level_size {
            for z in 0..level_size {
                let fill_percentage = level_data[x as usize][y as usize][z as usize];
                
                // Only create voxels if they should be filled
                if should_fill_child(x, y, z, fill_percentage, highest_level, config) {
                    // Calculate world position - all levels should be perfectly aligned
                    // Each Level 7 voxel is 8x8x8 units, positioned at the center of its space
                    let voxel_size = 8u32; // Level 7 voxel size
                    let world_x = x * voxel_size + voxel_size / 2;
                    let world_y = y * voxel_size + voxel_size / 2;
                    let world_z = z * voxel_size + voxel_size / 2;
                    
                    let voxel = Voxel {
                        material: 1,
                        position: TUVec3::new(world_x, world_y, world_z),
                        level: voxel_level.clone(),
                    };
                    
                    world.add_voxel(voxel).unwrap();
                }
            }
        }
    }
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let aabb = Aabb::new(TUVec3::splat(1024), 1024u32).unwrap();
    let mut world = WorldVoxel::new(aabb);
    
    // Configure the nested noise system
    let config = NestedNoiseConfig {
        base_frequency: 0.02,
        frequency_multiplier: 1.8,
        amplitude_decay: 0.6,
        min_fill_percentage: 0.1,
        max_fill_percentage: 0.9,
    };
    
    // Generate voxels using the new nested noise system
    generate_nested_voxels(&mut world, &config);

    // Position camera to look at the center of the world
    // Level 7 voxels are 8x8x8, so we need to be closer to see them
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(200.0, 200.0, 200.0).looking_at(Vec3::new(64.0, 64.0, 64.0), Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::ZYX, 0.0, 1.0, -std::f32::consts::FRAC_PI_4)),
    ));

    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut colors = Vec::new();

    // Generate mesh for Level 7 voxels only (the highest detail level)
    for (pos, color, level) in world.get_all_voxels() {
        // Only render Level 7 voxels
        match level {
            VoxelLevel::Level7 => {},
            _ => continue,
        }
        
        let cube_size = 8.0; // Level 7: 8x8x8 units
        
        add_cube_mesh_with_size(&mut vertices, &mut indices, pos, cube_size);
        
        // Add color for each vertex of this cube
        for _ in 0..8 { // 8 vertices per cube
            let color_rgba = color.to_srgba();
            colors.push([color_rgba.red, color_rgba.green, color_rgba.blue, color_rgba.alpha]);
        }
    }

    // Create the solid mesh with proper Bevy 0.16.1 syntax
    let mut solid_mesh = Mesh::new(
        bevy::render::mesh::PrimitiveTopology::TriangleList,
        bevy::render::render_asset::RenderAssetUsages::default(),
    );
    let vertex_count = vertices.len();
    solid_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    solid_mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; vertex_count]);
    solid_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    solid_mesh.insert_indices(bevy::render::mesh::Indices::U32(indices));
    
    // Generate proper normals
    solid_mesh.duplicate_vertices();
    solid_mesh.compute_flat_normals();

    // Spawn the solid mesh with a material that uses vertex colors
    let solid_material = StandardMaterial {
        base_color: Color::WHITE, // This will be overridden by vertex colors
        ..default()
    };
    
    commands.spawn((
        Mesh3d(meshes.add(solid_mesh)),
        MeshMaterial3d(materials.add(solid_material)),
    ));
}
