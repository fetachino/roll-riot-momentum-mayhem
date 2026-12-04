use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Title,
    Playing,
    Paused,
    Completed,
}

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct GameSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub effects_volume: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            master_volume: 1.0,
            music_volume: 0.8,
            effects_volume: 0.9,
        }
    }
}

pub struct StatePlugin;

impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .insert_resource(GameSettings::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::MinimalPlugins;
    use bevy::state::app::StatesPlugin;

    #[test]
    fn app_starts_at_title_with_default_settings() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .add_plugins(StatePlugin);

        app.update();

        let state = app.world().resource::<State<AppState>>();
        assert_eq!(*state, AppState::Title);

        let settings = app.world().resource::<GameSettings>();
        assert_eq!(*settings, GameSettings::default());
    }
}
