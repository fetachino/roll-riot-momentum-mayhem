use bevy::prelude::*;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelSelection {
    pub index: usize,
}

#[derive(Resource, Default)]
pub struct CourseLoaded(pub bool);

#[derive(Resource, Default)]
pub struct RunObjectsLoaded(pub bool);

impl LevelSelection {
    pub fn name(self) -> &'static str {
        match self.index {
            1 => "SKYWAY START",
            2 => "BOOSTLINE",
            3 => "PRECISION PEAK",
            4 => "AERIAL CIRCUIT",
            _ => "MAYHEM ASCENT",
        }
    }

    pub fn start(self) -> Vec3 {
        match self.index {
            2 => Vec3::new(0.0, 2.0, 12.0),
            3 => Vec3::new(-8.0, 2.0, 10.0),
            4 => Vec3::new(8.0, 2.0, 10.0),
            5 => Vec3::new(0.0, 3.0, 14.0),
            _ => Vec3::new(0.0, 2.0, 8.0),
        }
    }

    pub fn finish(self) -> Vec3 {
        match self.index {
            2 => Vec3::new(0.0, 5.0, -38.0),
            3 => Vec3::new(-8.0, 7.0, -36.0),
            4 => Vec3::new(8.0, 6.0, -38.0),
            5 => Vec3::new(0.0, 8.0, -42.0),
            _ => Vec3::new(5.0, 6.0, -38.0),
        }
    }

    pub fn ring_positions(self) -> [Vec3; 8] {
        match self.index {
            2 => [
                Vec3::new(0.0, 2.0, 8.0),
                Vec3::new(0.0, 3.0, 0.0),
                Vec3::new(0.0, 4.0, -8.0),
                Vec3::new(0.0, 5.0, -16.0),
                Vec3::new(0.0, 6.0, -24.0),
                Vec3::new(0.0, 7.0, -30.0),
                Vec3::new(0.0, 7.0, -34.0),
                Vec3::new(0.0, 6.0, -38.0),
            ],
            3 => [
                Vec3::new(-8.0, 3.0, 6.0),
                Vec3::new(-8.0, 4.0, 0.0),
                Vec3::new(-4.0, 5.0, -6.0),
                Vec3::new(0.0, 6.0, -12.0),
                Vec3::new(4.0, 7.0, -18.0),
                Vec3::new(0.0, 8.0, -24.0),
                Vec3::new(-4.0, 8.0, -30.0),
                Vec3::new(-8.0, 8.0, -36.0),
            ],
            4 => [
                Vec3::new(8.0, 3.0, 6.0),
                Vec3::new(8.0, 5.0, -2.0),
                Vec3::new(4.0, 7.0, -10.0),
                Vec3::new(0.0, 9.0, -18.0),
                Vec3::new(4.0, 10.0, -26.0),
                Vec3::new(8.0, 8.0, -30.0),
                Vec3::new(8.0, 7.0, -34.0),
                Vec3::new(8.0, 7.0, -38.0),
            ],
            5 => [
                Vec3::new(0.0, 4.0, 10.0),
                Vec3::new(6.0, 6.0, 2.0),
                Vec3::new(10.0, 8.0, -8.0),
                Vec3::new(4.0, 10.0, -16.0),
                Vec3::new(-4.0, 12.0, -24.0),
                Vec3::new(-8.0, 10.0, -32.0),
                Vec3::new(-2.0, 9.0, -38.0),
                Vec3::new(0.0, 9.0, -42.0),
            ],
            _ => [
                Vec3::new(0.0, 2.0, 4.0),
                Vec3::new(0.0, 2.5, -4.0),
                Vec3::new(0.0, 3.5, -12.0),
                Vec3::new(-4.0, 4.0, -18.0),
                Vec3::new(-7.0, 4.5, -20.0),
                Vec3::new(1.0, 5.5, -25.0),
                Vec3::new(5.0, 5.5, -28.0),
                Vec3::new(5.0, 5.5, -34.0),
            ],
        }
    }
}

impl Default for LevelSelection {
    fn default() -> Self {
        Self { index: 1 }
    }
}

pub struct LevelsPlugin;

impl Plugin for LevelsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelSelection>()
            .init_resource::<CourseLoaded>()
            .init_resource::<RunObjectsLoaded>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_has_a_name_start_finish_and_eight_rings() {
        for index in 1..=5 {
            let level = LevelSelection { index };
            assert!(!level.name().is_empty());
            assert!(level.start().is_finite());
            assert!(level.finish().is_finite());
            assert_eq!(level.ring_positions().len(), 8);
        }
    }
}
