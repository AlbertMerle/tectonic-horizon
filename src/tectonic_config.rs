//! Full Tectonic configuration model and presets (ported from `ConfigState.java` & `ConfigPresets.java`).

pub const MIN_Y_LIMIT: i32 = -2032;
pub const MAX_Y_LIMIT: i32 = 2031;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseConfig {
    pub scale: f64,
    pub multiplier: f64,
    pub offset: f64,
}

impl Default for NoiseConfig {
    fn default() -> Self {
        Self {
            scale: 0.25,
            multiplier: 1.0,
            offset: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TectonicConfig {
    // Global Terrain
    pub min_y: i32,
    pub max_y: i32,
    pub vertical_scale: f64,
    pub elevation_boost: f64,
    pub lava_tunnels: bool,

    // Continents
    pub ocean_offset: f64,
    pub continents_scale: f64,
    pub erosion_scale: f64,
    pub ridge_scale: f64,
    pub underground_rivers: bool,
    pub flat_terrain_skew: f64,
    pub rolling_hills: bool,
    pub jungle_pillars: bool,

    // Islands & Oceans
    pub islands_enabled: bool,
    pub island_scale: f64,
    pub ocean_depth: f64,
    pub deep_ocean_depth: f64,

    // Biomes
    pub temperature: NoiseConfig,
    pub vegetation: NoiseConfig,

    // Caves
    pub depth_cutoff_start: f64,
    pub depth_cutoff_size: f64,
    pub cheese_enabled: bool,
    pub cheese_additive: f64,
    pub noodle_enabled: bool,
    pub noodle_additive: f64,
    pub spaghetti_enabled: bool,
}

impl Default for TectonicConfig {
    fn default() -> Self {
        Self::preset_default()
    }
}

impl TectonicConfig {
    pub fn normalized(mut self) -> Self {
        self.min_y = (self.min_y.clamp(MIN_Y_LIMIT, 0) / 16) * 16;
        let min_allowed_max = self.min_y + 15;
        let raw_height = (self.max_y - self.min_y + 1).clamp(16, 4064);
        let aligned_height = ((raw_height + 8) / 16) * 16;
        let clamped_height = aligned_height.clamp(16, 4064);
        self.max_y = (self.min_y + clamped_height - 1).clamp(min_allowed_max, MAX_Y_LIMIT);

        self.vertical_scale = self.vertical_scale.clamp(0.1, 12.0);
        self.elevation_boost = self.elevation_boost.clamp(0.0, 8.0);
        self.ocean_offset = self.ocean_offset.clamp(-1.5, 0.5);
        self.continents_scale = self.continents_scale.clamp(0.01, 1.0);
        self.erosion_scale = self.erosion_scale.clamp(0.01, 1.0);
        self.ridge_scale = self.ridge_scale.clamp(0.01, 1.0);
        self.flat_terrain_skew = self.flat_terrain_skew.clamp(-1.0, 1.0);
        self.island_scale = self.island_scale.clamp(0.01, 1.0);
        self.ocean_depth = self.ocean_depth.clamp(-2.0, 0.0);
        self.deep_ocean_depth = self.deep_ocean_depth.clamp(-2.0, 0.0);
        self.temperature.scale = self.temperature.scale.clamp(0.0, 1.0);
        self.temperature.multiplier = self.temperature.multiplier.clamp(0.0, 2.0);
        self.temperature.offset = self.temperature.offset.clamp(-1.0, 1.0);
        self.vegetation.scale = self.vegetation.scale.clamp(0.0, 1.0);
        self.vegetation.multiplier = self.vegetation.multiplier.clamp(0.0, 2.0);
        self.vegetation.offset = self.vegetation.offset.clamp(-1.0, 1.0);
        self.depth_cutoff_start = self.depth_cutoff_start.clamp(0.0, 1.0);
        self.depth_cutoff_size = self.depth_cutoff_size.clamp(0.001, 1.0);
        self.cheese_additive = self.cheese_additive.clamp(-0.5, 1.0);
        self.noodle_additive = self.noodle_additive.clamp(-0.5, 0.5);
        self
    }

    pub fn height(self) -> i32 {
        self.max_y - self.min_y + 1
    }

    pub fn preset_default() -> Self {
        Self {
            min_y: -64,
            max_y: 319,
            vertical_scale: 1.125,
            elevation_boost: 0.0,
            lava_tunnels: true,
            ocean_offset: -0.8,
            continents_scale: 0.13,
            erosion_scale: 0.25,
            ridge_scale: 0.25,
            underground_rivers: true,
            flat_terrain_skew: 0.1,
            rolling_hills: true,
            jungle_pillars: true,
            islands_enabled: true,
            island_scale: 0.11,
            ocean_depth: -0.22,
            deep_ocean_depth: -0.45,
            temperature: NoiseConfig::default(),
            vegetation: NoiseConfig::default(),
            depth_cutoff_start: 0.1,
            depth_cutoff_size: 0.1,
            cheese_enabled: true,
            cheese_additive: 0.27,
            noodle_enabled: true,
            noodle_additive: -0.075,
            spaghetti_enabled: true,
        }
    }

    pub fn preset_scaled_up() -> Self {
        Self {
            min_y: -64,
            max_y: 1007,
            vertical_scale: 3.5,
            elevation_boost: 2.8,
            ocean_offset: -0.65,
            continents_scale: 0.045,
            erosion_scale: 0.085,
            ridge_scale: 0.085,
            flat_terrain_skew: 0.0,
            island_scale: 0.04,
            ocean_depth: -0.25,
            deep_ocean_depth: -0.50,
            temperature: NoiseConfig {
                scale: 0.08,
                multiplier: 1.05,
                offset: 0.0,
            },
            vegetation: NoiseConfig {
                scale: 0.08,
                multiplier: 1.05,
                offset: 0.0,
            },
            ..Self::preset_default()
        }
    }

    pub fn preset_large_biomes() -> Self {
        Self {
            temperature: NoiseConfig {
                scale: 0.06,
                multiplier: 1.1,
                offset: 0.0,
            },
            vegetation: NoiseConfig {
                scale: 0.06,
                multiplier: 1.1,
                offset: 0.0,
            },
            ..Self::preset_default()
        }
    }

    pub fn preset_deserted() -> Self {
        Self {
            temperature: NoiseConfig {
                scale: 0.0,
                multiplier: 0.0,
                offset: 1.0,
            },
            ..Self::preset_default()
        }
    }

    pub fn preset_frozen() -> Self {
        Self {
            min_y: -64,
            max_y: 383,
            vertical_scale: 1.2,
            elevation_boost: 0.5,
            flat_terrain_skew: 0.0,
            jungle_pillars: false,
            temperature: NoiseConfig {
                scale: 0.0,
                multiplier: 0.0,
                offset: -0.69,
            },
            vegetation: NoiseConfig {
                scale: 0.15,
                multiplier: 0.1,
                offset: -0.1,
            },
            ..Self::preset_default()
        }
    }

    pub fn preset_overkill() -> Self {
        Self {
            min_y: -64,
            max_y: 575,
            vertical_scale: 2.5,
            elevation_boost: 1.6,
            lava_tunnels: false,
            ocean_offset: -0.5,
            continents_scale: 0.1,
            erosion_scale: 0.08,
            ridge_scale: 0.2,
            underground_rivers: false,
            flat_terrain_skew: 0.5,
            rolling_hills: false,
            jungle_pillars: false,
            temperature: NoiseConfig {
                scale: 0.1,
                multiplier: 1.1,
                offset: 0.0,
            },
            vegetation: NoiseConfig {
                scale: 0.1,
                multiplier: 1.1,
                offset: -0.2,
            },
            ..Self::preset_default()
        }
    }

    pub fn preset_abyss_and_peaks() -> Self {
        Self {
            min_y: -64,
            max_y: 2031,
            vertical_scale: 6.0,
            elevation_boost: 4.5,
            ..Self::preset_default()
        }
    }
}
