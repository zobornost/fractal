use bevy::prelude::*;

// Add this resource to track orbital angles
#[derive(Resource)]
pub struct CameraOrbit {
    pub azimuth: f32,   // horizontal angle (around Y axis)
    pub elevation: f32, // vertical angle (above/below horizontal)
    pub distance: f32,  // distance from center
}

impl Default for CameraOrbit {
    fn default() -> Self {
        Self {
            azimuth: 0.0,
            elevation: 0.5, // Start slightly above horizontal
            distance: 5000.0, // Distance from center (appropriate for large world)
        }
    }
}

pub fn rotate_camera(
    mut query: Query<&mut Transform, With<Camera3d>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut orbit: ResMut<CameraOrbit>,
) {
    let rotation_speed = 2.0; // radians per second
    let mesh_center = Vec3::new(512.0, 512.0, 512.0); // Center of the Level 0 cube
    
    // Update orbital angles based on input
    if keyboard_input.pressed(KeyCode::KeyW) {
        // Increase elevation (look up)
        orbit.elevation += rotation_speed * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        // Decrease elevation (look down)
        orbit.elevation -= rotation_speed * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        // Decrease azimuth (rotate left)
        orbit.azimuth -= rotation_speed * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        // Increase azimuth (rotate right)
        orbit.azimuth += rotation_speed * time.delta_secs();
    }
    
    // Clamp elevation to prevent camera from going too far up/down
    orbit.elevation = orbit.elevation.clamp(-std::f32::consts::FRAC_PI_2 + 0.1, std::f32::consts::FRAC_PI_2 - 0.1);
    
    // Calculate camera position based on orbital angles
    let camera_position = mesh_center + Vec3::new(
        orbit.azimuth.cos() * orbit.elevation.cos() * orbit.distance,
        orbit.elevation.sin() * orbit.distance,
        orbit.azimuth.sin() * orbit.elevation.cos() * orbit.distance,
    );
    
    // Set camera position and make it look at the mesh center
    let mut transform = query.single_mut().unwrap();
    transform.translation = camera_position;
    transform.look_at(mesh_center, Vec3::Y);
}

pub fn zoom_camera(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut orbit: ResMut<CameraOrbit>,
) {
    let zoom_speed = 500.0; // units per second (appropriate for large world)
    if keyboard_input.pressed(KeyCode::KeyQ) {
        orbit.distance -= zoom_speed * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyE) {
        orbit.distance += zoom_speed * time.delta_secs();
    }
    
    // Clamp distance to reasonable bounds for the large world
    orbit.distance = orbit.distance.clamp(100.0, 50000.0);
}
