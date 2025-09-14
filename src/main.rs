use bevy::prelude::*;
use fracture::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(CameraOrbit::default())
        .add_systems(Startup, setup)
        .add_systems(Update, rotate_camera)
        .add_systems(Update, zoom_camera)
        .run();
}

