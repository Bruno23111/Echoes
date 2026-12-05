use bevy::prelude::*;

pub(crate) struct PresentationPlugin;

impl Plugin for PresentationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Echoes".into(),
                        resolution: (960, 540).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            CameraStartupPlugin,
        ));
    }
}

struct CameraStartupPlugin;

impl Plugin for CameraStartupPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb_u8(19, 23, 32)))
            .add_systems(Startup, spawn_camera);
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_spawns_exactly_one_2d_camera() {
        let mut app = App::new();
        app.add_plugins(CameraStartupPlugin);

        app.update();
        app.update();

        let world = app.world_mut();
        let mut cameras = world.query::<&Camera2d>();
        assert_eq!(cameras.iter(world).count(), 1);
    }
}
