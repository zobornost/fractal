// Simple noise function for height generation
pub fn simple_noise(x: f32, z: f32) -> f32 {
    let x = x * 0.1;
    let z = z * 0.1;
    (x.sin() * z.cos() + x.cos() * z.sin()) * 0.5 + 0.5
}

// Simple 3D noise function for bit-level generation
pub fn simple_noise_3d(x: f32, z: f32, y: f32) -> f32 {
    let x = x * 0.1;
    let z = z * 0.1;
    let y = y * 0.1;
    (x.sin() * z.cos() * y.sin() + x.cos() * z.sin() * y.cos()) * 0.5 + 0.5
}

// Generate chunk height based on position
pub fn generate_chunk_height(chunk_x: usize, chunk_z: usize, _num_chunks: usize) -> u32 {
    let noise_val = simple_noise(chunk_x as f32, chunk_z as f32);
    // Height ranges from 0 to 7 (8 levels max)
    (noise_val * 7.0) as u32
}

// Generate local height within a chunk with heightmap-based incompleteness
pub fn generate_local_height(x: usize, z: usize, _chunk_size: usize, base_height: u32) -> u32 {
    let local_noise = simple_noise(x as f32, z as f32);
    
    // Create heightmap-based incompleteness
    // Upper 4 children (y=4-7) are more likely to be missing
    // Lower 4 children (y=0-3) are more likely to be present
    let mut height = base_height;
    
    // Apply heightmap-based probability reduction
    for y in (0..=7).rev() {
        if y > height {
            continue;
        }
        
        // Calculate probability based on height and existing voxels
        let height_factor = if y >= 4 { 0.3 } else { 0.8 }; // Upper half less likely
        let noise_factor = local_noise;
        let probability = height_factor * noise_factor;
        
        if probability > 0.5 {
            height = y;
            break;
        }
    }
    
    height
}

// ===== NESTED NOISE SYSTEM =====

/// Configuration for the nested noise system
#[derive(Debug, Clone)]
pub struct NestedNoiseConfig {
    /// Base frequency for noise generation
    pub base_frequency: f32,
    /// Frequency multiplier for each level (higher = more detail)
    pub frequency_multiplier: f32,
    /// Amplitude decay for each level (0.0-1.0, lower = more influence from parent)
    pub amplitude_decay: f32,
    /// Minimum fill percentage for any level
    pub min_fill_percentage: f32,
    /// Maximum fill percentage for any level
    pub max_fill_percentage: f32,
}

impl Default for NestedNoiseConfig {
    fn default() -> Self {
        Self {
            base_frequency: 0.01,
            frequency_multiplier: 2.0,
            amplitude_decay: 0.7,
            min_fill_percentage: 0.0,
            max_fill_percentage: 1.0,
        }
    }
}

/// Generate nested noise value for a specific level and position
/// Returns a value between 0.0 and 1.0 representing the fill percentage
pub fn nested_noise(
    x: f32, 
    y: f32, 
    z: f32, 
    level: u32, 
    parent_fill: f32,
    config: &NestedNoiseConfig
) -> f32 {
    // Calculate frequency for this level
    let frequency = config.base_frequency * config.frequency_multiplier.powi(level as i32);
    
    // Generate base noise for this level
    let base_noise = simple_noise_3d(x * frequency, y * frequency, z * frequency);
    
    // Apply parent influence with amplitude decay
    let parent_influence = parent_fill * config.amplitude_decay;
    
    // Combine base noise with parent influence
    let combined_noise = (base_noise + parent_influence) / (1.0 + config.amplitude_decay);
    
    // Clamp to configured range
    let fill_percentage = combined_noise
        .max(config.min_fill_percentage)
        .min(config.max_fill_percentage);
    
    fill_percentage
}

/// Generate hierarchical voxel structure using nested noise
/// Returns a 3D array where each cell contains the fill percentage for that position
pub fn generate_nested_voxels(
    start_x: u32,
    start_y: u32, 
    start_z: u32,
    level: u32,
    size: u32,
    parent_fill: f32,
    config: &NestedNoiseConfig
) -> Vec<Vec<Vec<f32>>> {
    let mut result = vec![vec![vec![0.0; size as usize]; size as usize]; size as usize];
    
    for x in 0..size {
        for y in 0..size {
            for z in 0..size {
                let world_x = start_x as f32 + x as f32;
                let world_y = start_y as f32 + y as f32;
                let world_z = start_z as f32 + z as f32;
                
                let fill_percentage = nested_noise(world_x, world_y, world_z, level, parent_fill, config);
                result[x as usize][y as usize][z as usize] = fill_percentage;
            }
        }
    }
    
    result
}

/// Determine if a child voxel should be filled based on parent fill percentage and noise
pub fn should_fill_child(
    child_x: u32,
    child_y: u32,
    child_z: u32,
    parent_fill: f32,
    level: u32,
    config: &NestedNoiseConfig
) -> bool {
    let world_x = child_x as f32;
    let world_y = child_y as f32;
    let world_z = child_z as f32;
    
    let fill_percentage = nested_noise(world_x, world_y, world_z, level, parent_fill, config);
    
    // Use a random-like function based on position for deterministic results
    let seed = (child_x.wrapping_mul(73856093)) ^ (child_y.wrapping_mul(19349663)) ^ (child_z.wrapping_mul(83492791));
    let pseudo_random = ((seed as f32) / 4294967296.0).fract().abs();
    
    pseudo_random < fill_percentage
}

/// Generate a complete hierarchical structure starting from level 0
pub fn generate_complete_hierarchy(
    _world_size: u32,
    config: &NestedNoiseConfig
) -> Vec<Vec<Vec<Vec<f32>>>> {
    // 8 levels: 0-7, each level has 2x2x2 children
    let mut hierarchy = Vec::new();
    
    // Level 0: Single root node
    let level0_fill = nested_noise(0.0, 0.0, 0.0, 0, 1.0, config);
    hierarchy.push(vec![vec![vec![level0_fill]]]);
    
    // Generate each subsequent level
    for level in 1..8 {
        let parent_size = 2_u32.pow(level - 1);
        let current_size = 2_u32.pow(level);
        let mut level_data = vec![vec![vec![0.0; current_size as usize]; current_size as usize]; current_size as usize];
        
        for x in 0..parent_size {
            for y in 0..parent_size {
                for z in 0..parent_size {
                    let parent_fill = hierarchy[level as usize - 1][x as usize][y as usize][z as usize];
                    
                    // Generate 2x2x2 children for this parent
                    for child_x in 0..2 {
                        for child_y in 0..2 {
                            for child_z in 0..2 {
                                let child_world_x = x * 2 + child_x;
                                let child_world_y = y * 2 + child_y;
                                let child_world_z = z * 2 + child_z;
                                
                                let child_fill = nested_noise(
                                    child_world_x as f32,
                                    child_world_y as f32,
                                    child_world_z as f32,
                                    level,
                                    parent_fill,
                                    config
                                );
                                
                                level_data[child_world_x as usize][child_world_y as usize][child_world_z as usize] = child_fill;
                            }
                        }
                    }
                }
            }
        }
        
        hierarchy.push(level_data);
    }
    
    hierarchy
}
