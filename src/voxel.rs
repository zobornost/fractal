use anyhow::Result;
use bevy::prelude::*;
use oktree::prelude::*;

// Voxel structure for the single octree with 4 levels
#[derive(Clone, Debug)]
pub struct Voxel {
    pub material: u8,
    pub position: TUVec3<u32>,
    pub level: VoxelLevel, // Track which level this voxel represents
}

#[derive(Clone, Debug)]
pub enum VoxelLevel {
    Level0, // Level 0: Top level (1024x1024x1024 units)
    Level1, // Level 1: (512x512x512 units each)
    Level2, // Level 2: (256x256x256 units each)
    Level3, // Level 3: (128x128x128 units each)
    Level4, // Level 4: (64x64x64 units each)
    Level5, // Level 5: (32x32x32 units each)
    Level6, // Level 6: (16x16x16 units each)
    Level7, // Level 7: (8x8x8 units each)
    Bit,    // Level 8: Bit level (1x1x1 units each)
}

impl VoxelLevel {
    pub fn depth(&self) -> u32 {
        match self {
            VoxelLevel::Level0 => 0,
            VoxelLevel::Level1 => 1,
            VoxelLevel::Level2 => 2,
            VoxelLevel::Level3 => 3,
            VoxelLevel::Level4 => 4,
            VoxelLevel::Level5 => 5,
            VoxelLevel::Level6 => 6,
            VoxelLevel::Level7 => 7,
            VoxelLevel::Bit => 8,
        }
    }
    
    pub fn size(&self) -> u32 {
        match self {
            VoxelLevel::Level0 => 1024,  // 1024x1024x1024 world
            VoxelLevel::Level1 => 512,   // 512x512x512
            VoxelLevel::Level2 => 256,   // 256x256x256
            VoxelLevel::Level3 => 128,   // 128x128x128
            VoxelLevel::Level4 => 64,    // 64x64x64
            VoxelLevel::Level5 => 32,    // 32x32x32
            VoxelLevel::Level6 => 16,    // 16x16x16
            VoxelLevel::Level7 => 8,     // 8x8x8
            VoxelLevel::Bit => 1,        // 1x1x1 bits
        }
    }
}

impl Position for Voxel {
    type U = u32;
    fn position(&self) -> TUVec3<u32> {
        self.position
    }
}

// World voxel structure containing a single octree with all 4 levels
pub struct WorldVoxel {
    octree: Octree<u32, Voxel>,
}

impl WorldVoxel {
    pub fn new(aabb: Aabb<u32>) -> Self {
        Self {
            octree: Octree::from_aabb_with_capacity(aabb, 1024), // Large capacity for all levels
        }
    }
    
    pub fn add_voxel(&mut self, voxel: Voxel) -> Result<()> {
        self.octree.insert(voxel)?;
        Ok(())
    }
    
    pub fn get_all_voxels(&self) -> Vec<(Vec3, Color, VoxelLevel)> {
        self.octree.iter()
            .map(|voxel| {
                let pos = Vec3::new(voxel.position.x as f32, voxel.position.y as f32, voxel.position.z as f32);
                let color = crate::rendering::level_to_color(&voxel.level);
                (pos, color, voxel.level.clone())
            })
            .collect()
    }
}
