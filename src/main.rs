mod presentation;

use bevy::prelude::*;
use presentation::PresentationPlugin;

fn main() -> AppExit {
    App::new().add_plugins(PresentationPlugin).run()
}
