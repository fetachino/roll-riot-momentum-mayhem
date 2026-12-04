mod movement;
mod state;

use bevy::prelude::*;
use movement::MovementPlugin;
use state::StatePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "ROLL RIOT: Momentum Mayhem".to_owned(),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(StatePlugin)
        .add_plugins(MovementPlugin)
        .run();
}
