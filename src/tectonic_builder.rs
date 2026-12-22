//! Dynamically resolves all Tectonic density functions and noises into a
//! self-contained Minecraft 26.3 `noise_settings` NBT compound and builds the
//! matching inline `dimension_type`.

use crate::json_tag::parse_json_compound;
use crate::tectonic_config::TectonicConfig;
use crate::tectonic_dfs::ALL_TECTONIC_DFS;
use mod_api::{Compound, Tag};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

const TECTONIC_NOISE_SETTINGS_JSON: &str =
    include_str!("../data/tectonic/worldgen/noise_settings/overworld.json");

const CUSTOM_OVERWORLD_DIMENSION_TYPE_JSON: &str =
    include_str!("../data/terrain/dimension_type/custom_overworld.json");

fn base_tectonic_noise_settings() -> &'static Compound {
    static BASE: OnceLock<Compound> = OnceLock::new();
    BASE.get_or_init(|| {
        parse_json_compound(TECTONIC_NOISE_SETTINGS_JSON)
            .expect("embedded tectonic noise_settings JSON is valid")
    })
}

fn base_dimension_type() -> &'static Compound {
    static BASE: OnceLock<Compound> = OnceLock::new();
    BASE.get_or_init(|| {
        parse_json_compound(CUSTOM_OVERWORLD_DIMENSION_TYPE_JSON)
            .expect("embedded custom_overworld dimension_type JSON is valid")
    })
}

fn parsed_tectonic_dfs() -> &'static HashMap<&'static str, Tag> {
    static DFS: OnceLock<HashMap<&'static str, Tag>> = OnceLock::new();
    DFS.get_or_init(|| {
        let mut map = HashMap::with_capacity(ALL_TECTONIC_DFS.len());
        for &(id, raw) in ALL_TECTONIC_DFS {
            let trimmed = raw.trim();
            if let Ok(c) = parse_json_compound(trimmed) {
                map.insert(id, Tag::Compound(c));
            } else if let Ok(v) = trimmed.parse::<f64>() {
                map.insert(id, Tag::Double(v.to_bits()));
            }
        }
        map
    })
}

fn map_tectonic_noise(id: &str) -> Option<(&'static str, f64)> {
    match id {
        "tectonic:blend_alpha" => Some(("minecraft:powder_snow", 1.0)),
        "tectonic:island/continents_a" => Some(("minecraft:gravel_layer", 1.0)),
        "tectonic:island/continents_b" => Some(("minecraft:soul_sand_layer", 1.0)),
        "tectonic:island/erosion" => Some(("minecraft:erosion", 1.0)),
        "tectonic:island/ridge" => Some(("minecraft:ridge", 1.0)),
        "tectonic:lava_tunnel/offset" => Some(("minecraft:gravel", 1.0)),
        "tectonic:lava_tunnel/ridges" => Some(("minecraft:calcite", 1.0)),
        "tectonic:lava_tunnel/shift_x" => Some(("minecraft:ice", 1.0)),
        "tectonic:lava_tunnel/shift_z" => Some(("minecraft:nether_state_selector", 1.0)),
        "tectonic:mountain_ridges/base" => Some(("minecraft:badlands_pillar_roof", 1.0)),
        "tectonic:mountain_ridges/detailed" => Some(("minecraft:pillar", 1.0)),
        "tectonic:mountain_ridges/weathering" => Some(("minecraft:ice", 1.0)),
        "tectonic:ocean1" => Some(("minecraft:badlands_surface", 1.0)),
        "tectonic:ocean2" => Some(("minecraft:iceberg_pillar", 1.0)),
        "tectonic:parameter/continentalness" => Some(("minecraft:continentalness_large", 2.0)),
        "tectonic:parameter/erosion" => Some(("minecraft:erosion_large", 2.0)),
        "tectonic:parameter/ridge" => Some(("minecraft:vegetation", 1.0)),
        "tectonic:region/club/badlands_ridge" => Some(("minecraft:clay_bands_offset", 1.0)),
        "tectonic:region/diamond/dune_base" => Some(("minecraft:ore_vein_a", 1.0)),
        "tectonic:region/diamond/dune_offset" => Some(("minecraft:spaghetti_2d_modulator", 1.0)),
        "tectonic:region/diamond/wetland" => Some(("minecraft:surface_secondary", 1.0)),
        "tectonic:region/heart/jungle_pillar" => Some(("minecraft:pillar_rareness", 1.0)),
        "tectonic:region/heart/rolling_hills" => Some(("minecraft:iceberg_surface", 1.0)),
        "tectonic:region/height_multiplier" => Some(("minecraft:pillar_thickness", 1.0)),
        "tectonic:region/selector" => Some(("minecraft:spaghetti_3d_rarity", 1.0)),
        "tectonic:region/spade/lower_tier" => Some(("minecraft:noodle_thickness", 1.0)),
        "tectonic:region/spade/upper_tier" => Some(("minecraft:ore_veininess", 1.0)),
        "tectonic:river_lanterns" => Some(("minecraft:spaghetti_2d_elevation", 1.0)),
        "tectonic:underground_river/density_additive" => {
            Some(("minecraft:sulfur_cave_gradient", 1.0))
        }
        "tectonic:underground_river/height" => Some(("minecraft:spaghetti_3d_thickness", 1.0)),
        "tectonic:underground_river/roof_sharpness" => {
            Some(("minecraft:spaghetti_roughness_modulator", 1.0))
        }
        "tectonic:underground_river/y_offset" => Some(("minecraft:noodle", 1.0)),
        _ => None,
    }
}

#[inline]
fn dbl(v: f64) -> Tag {
    Tag::Double(v.to_bits())
}

fn df_add(left: Tag, right: Tag) -> Tag {
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:add".into()));
    m.insert("left".into(), left);
    m.insert("right".into(), right);
    Tag::Compound(m)
}

fn df_mul(left: Tag, right: Tag) -> Tag {
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:mul".into()));
    m.insert("left".into(), left);
    m.insert("right".into(), right);
    Tag::Compound(m)
}

fn df_square(input: Tag) -> Tag {
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:square".into()));
    m.insert("input".into(), input);
    Tag::Compound(m)
}

fn df_clamp(input: Tag, min: f64, max: f64) -> Tag {
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:clamp".into()));
    m.insert("input".into(), input);
    m.insert("min".into(), dbl(min));
    m.insert("max".into(), dbl(max));
    Tag::Compound(m)
}

fn as_f64(tag: &Tag) -> Option<f64> {
    match tag {
        Tag::Double(bits) => Some(f64::from_bits(*bits)),
        Tag::Int(i) => Some(*i as f64),
        _ => None,
    }
}

fn is_cache_node(tag: &Tag) -> bool {
    matches!(
        tag,
        Tag::Compound(map)
            if map
                .get(&"type".into())
                .is_some_and(|v| matches!(v, Tag::String(s) if s.to_string_lossy() == "minecraft:cache"))
    )
}

fn df_cache(input: Tag) -> Tag {
    if as_f64(&input).is_some() || is_cache_node(&input) {
        return input;
    }
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:cache".into()));
    m.insert("input".into(), input);
    Tag::Compound(m)
}

fn df_range_choice(
    input: Tag,
    min_inclusive: f64,
    max_exclusive: f64,
    when_in_range: Tag,
    when_out_of_range: Tag,
) -> Tag {
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:range_choice".into()));
    m.insert("input".into(), input);
    m.insert("min_inclusive".into(), dbl(min_inclusive));
    m.insert("max_exclusive".into(), dbl(max_exclusive));
    m.insert("when_in_range".into(), when_in_range);
    m.insert("when_out_of_range".into(), when_out_of_range);
    Tag::Compound(m)
}

fn clamp_noodle_max_y(tag: &mut Tag, new_max: f64) {
    match tag {
        Tag::Compound(map) => {
            let is_range_choice = map
                .get(&"type".into())
                .is_some_and(|v| matches!(v, Tag::String(s) if s.to_string_lossy() == "minecraft:range_choice"));
            if is_range_choice
                && map
                    .get(&"max_exclusive".into())
                    .and_then(as_f64)
                    .is_some_and(|v| (v - 4064.0).abs() < 1e-6)
            {
                map.insert("max_exclusive".into(), dbl(new_max));
            }
            for v in map.values_mut() {
                clamp_noodle_max_y(v, new_max);
            }
        }
        Tag::List(items) => {
            for item in items {
                clamp_noodle_max_y(item, new_max);
            }
        }
        _ => {}
    }
}

fn is_feature_noise(id: &str) -> bool {
    matches!(
        id,
        "tectonic:region/selector"
            | "tectonic:region/height_multiplier"
            | "tectonic:region/club/badlands_ridge"
            | "tectonic:region/spade/lower_tier"
            | "tectonic:region/spade/upper_tier"
            | "tectonic:region/heart/rolling_hills"
            | "tectonic:region/diamond/wetland"
            | "tectonic:region/diamond/dune_base"
            | "tectonic:region/diamond/dune_offset"
            | "tectonic:mountain_ridges/base"
            | "tectonic:mountain_ridges/detailed"
            | "tectonic:mountain_ridges/weathering"
    )
}

fn is_mountain_ridge_noise(id: &str) -> bool {
    matches!(
        id,
        "tectonic:mountain_ridges/base"
            | "tectonic:mountain_ridges/detailed"
            | "tectonic:mountain_ridges/weathering"
    )
}

fn df_gradient_y(from_coord: i32, from_val: f64, to_coord: i32, to_val: f64) -> Tag {
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:gradient".into()));
    m.insert("axis".into(), Tag::String("y".into()));
    m.insert("from_coordinate".into(), Tag::Int(from_coord));
    m.insert("from_value".into(), dbl(from_val));
    m.insert("to_coordinate".into(), Tag::Int(to_coord));
    m.insert("to_value".into(), dbl(to_val));
    Tag::Compound(m)
}

fn df_shifted_noise(noise: &str, xz_scale: f64) -> Tag {
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:noise".into()));
    m.insert("noise".into(), Tag::String(noise.into()));
    m.insert("shift_x".into(), Tag::String("minecraft:shift_x".into()));
    m.insert("shift_z".into(), Tag::String("minecraft:shift_z".into()));
    m.insert("xz_scale".into(), dbl(xz_scale));
    m.insert("y_scale".into(), dbl(0.0));
    Tag::Compound(m)
}

fn df_noise(noise: &str, xz_scale: f64) -> Tag {
    let mut m = BTreeMap::new();
    m.insert("type".into(), Tag::String("minecraft:noise".into()));
    m.insert("noise".into(), Tag::String(noise.into()));
    m.insert("xz_scale".into(), dbl(xz_scale));
    m.insert("y_scale".into(), dbl(0.0));
    Tag::Compound(m)
}

struct Resolver<'a> {
    cfg: TectonicConfig,
    dfs: &'a HashMap<&'static str, Tag>,
    resolved_memo: HashMap<String, Tag>,
}

impl<'a> Resolver<'a> {
    fn new(cfg: TectonicConfig) -> Self {
        Self {
            cfg,
            dfs: parsed_tectonic_dfs(),
            resolved_memo: HashMap::new(),
        }
    }

    fn feature_xz_mult(&self) -> f64 {
        (self.cfg.erosion_scale / 0.25).clamp(0.2, 2.0)
    }

    fn cave_y_top(&self) -> i32 {
        (128.0 - 128.0 * self.cfg.depth_cutoff_start).round() as i32
    }

    fn resolve_constant(&mut self, id: &str, depth: usize) -> Option<Tag> {
        let cfg = self.cfg;
        match id {
            "tectonic:__constants/above_bottom_y" => {
                Some(df_add(Tag::String("minecraft:y".into()), dbl(-cfg.min_y as f64)))
            }
            "tectonic:__constants/slope_lower" => {
                Some(df_gradient_y(cfg.min_y, 0.0, cfg.min_y + 16, 1.0))
            }
            "tectonic:__constants/slope_upper" => {
                Some(df_gradient_y(cfg.max_y - 29, 1.0, cfg.max_y - 9, 0.0))
            }
            "tectonic:__constants/max_offset" => Some(dbl(0.0078 * (cfg.max_y as f64 - 80.0))),
            "tectonic:__constants/min_offset" => Some(dbl(0.0078 * (cfg.min_y as f64 - 25.0))),
            "tectonic:__constants/vertical_scale" => {
                if cfg.elevation_boost == 0.0 {
                    Some(dbl(cfg.vertical_scale))
                } else {
                    let cont = self.resolve_df("tectonic:noise/full_continents", depth + 1);
                    let shifted = df_clamp(df_add(cont, dbl(0.3)), 0.0, 1.5);
                    Some(df_add(
                        df_mul(dbl(cfg.elevation_boost), df_square(shifted)),
                        dbl(cfg.vertical_scale),
                    ))
                }
            }
            "tectonic:__constants/lava_tunnels" => {
                Some(dbl(if cfg.lava_tunnels { 1.0 } else { 0.0 }))
            }
            "tectonic:__constants/ocean_offset" => Some(dbl(cfg.ocean_offset)),
            "tectonic:__constants/underground_rivers" => {
                Some(dbl(if cfg.underground_rivers { -1.0 } else { 0.0 }))
            }
            "tectonic:__constants/flat_terrain_skew" => Some(dbl(cfg.flat_terrain_skew)),
            "tectonic:__constants/rolling_hills" => {
                Some(dbl(if cfg.rolling_hills { 1.0 } else { 0.0 }))
            }
            "tectonic:__constants/jungle_pillars" => {
                Some(dbl(if cfg.jungle_pillars { 1.0 } else { 0.0 }))
            }
            "tectonic:__constants/ocean_depth" => Some(dbl(cfg.ocean_depth)),
            "tectonic:__constants/deep_ocean_depth" => Some(dbl(cfg.deep_ocean_depth)),
            "tectonic:__constants/cave/depth_cutoff" => {
                let y_top = (128.0 - 128.0 * cfg.depth_cutoff_start).round() as i32;
                let y_bot_raw = (128.0
                    - 128.0 * (cfg.depth_cutoff_start + cfg.depth_cutoff_size.max(0.01)))
                    .round() as i32;
                let y_bot = y_bot_raw.min(y_top - 1);
                Some(df_gradient_y(y_bot, 1.0, y_top, 0.0))
            }
            "tectonic:__constants/cave/cheese_enabled" => {
                Some(dbl(if cfg.cheese_enabled { 1.0 } else { 0.0 }))
            }
            "tectonic:__constants/cave/cheese_additive" => Some(dbl(cfg.cheese_additive)),
            "tectonic:__constants/cave/noodle_enabled" => {
                Some(dbl(if cfg.noodle_enabled { 1.0 } else { 0.0 }))
            }
            "tectonic:__constants/cave/noodle_additive" => Some(dbl(cfg.noodle_additive)),
            "tectonic:__constants/cave/spaghetti_enabled" => {
                Some(dbl(if cfg.spaghetti_enabled { 1.0 } else { 0.0 }))
            }
            "tectonic:__constants/noise/continents" => Some(df_shifted_noise(
                "minecraft:continentalness",
                cfg.continents_scale,
            )),
            "tectonic:__constants/noise/erosion" => {
                Some(df_shifted_noise("minecraft:erosion", cfg.erosion_scale))
            }
            "tectonic:__constants/noise/ridge" => {
                Some(df_shifted_noise("minecraft:ridge", cfg.ridge_scale))
            }
            "tectonic:__constants/noise/temperature" => {
                let n = df_shifted_noise("minecraft:temperature", cfg.temperature.scale);
                Some(df_cache(df_add(
                    df_mul(n, dbl(cfg.temperature.multiplier)),
                    dbl(cfg.temperature.offset),
                )))
            }
            "tectonic:__constants/noise/vegetation" => {
                let n = df_shifted_noise("minecraft:vegetation", cfg.vegetation.scale);
                Some(df_cache(df_add(
                    df_mul(n, dbl(cfg.vegetation.multiplier)),
                    dbl(cfg.vegetation.offset),
                )))
            }
            "tectonic:__constants/noise/island_a" => {
                if cfg.islands_enabled {
                    Some(df_noise("minecraft:gravel_layer", cfg.island_scale))
                } else {
                    Some(dbl(-1.0))
                }
            }
            "tectonic:__constants/noise/island_b" => {
                if cfg.islands_enabled {
                    Some(df_noise("minecraft:soul_sand_layer", cfg.island_scale))
                } else {
                    Some(dbl(-1.0))
                }
            }
            _ => None,
        }
    }

    fn resolve_df(&mut self, id: &str, depth: usize) -> Tag {
        if depth > 256 {
            return Tag::String(id.into());
        }
        if let Some(cached) = self.resolved_memo.get(id) {
            return cached.clone();
        }
        let out = if let Some(c) = self.resolve_constant(id, depth) {
            c
        } else if id == "tectonic:caves" && !self.cfg.cheese_enabled && !self.cfg.spaghetti_enabled {
            dbl(1.0)
        } else if id == "tectonic:cave/noodle" && !self.cfg.noodle_enabled {
            dbl(0.2)
        } else if id == "tectonic:underground_river/total" && !self.cfg.underground_rivers {
            dbl(0.0002)
        } else if id == "tectonic:lava_tunnel/total" && !self.cfg.lava_tunnels {
            dbl(0.0)
        } else if let Some(tag) = self.dfs.get(id).cloned() {
            let mut resolved = self.resolve_tag(tag, depth + 1);
            if id == "tectonic:overworld/noise_router/preliminary_surface_level"
                && self.cfg.min_y < -64
                && let Tag::Compound(ref mut map) = resolved
            {
                map.insert("lower_bound".into(), Tag::Int(self.cfg.min_y));
            }
            if id == "tectonic:caves" {
                let cave_y_top = self.cave_y_top();
                resolved = df_range_choice(
                    Tag::String("minecraft:y".into()),
                    self.cfg.min_y as f64,
                    cave_y_top as f64,
                    resolved,
                    dbl(1.0),
                );
            } else if id == "tectonic:cave/noodle" {
                let cave_y_top = self.cave_y_top();
                let max_above_bottom = ((cave_y_top - self.cfg.min_y).max(4)) as f64;
                clamp_noodle_max_y(&mut resolved, max_above_bottom);
                resolved = df_range_choice(
                    Tag::String("minecraft:y".into()),
                    (self.cfg.min_y + 4) as f64,
                    cave_y_top as f64,
                    resolved,
                    dbl(0.2),
                );
            } else if id == "tectonic:underground_river/total" {
                if let Tag::Compound(ref mut map) = resolved
                    && map.get(&"type".into()).is_some_and(|v| {
                        matches!(v, Tag::String(s) if s.to_string_lossy() == "minecraft:interpolated")
                    })
                    && let Some(inner) = map.remove(&"input".into())
                {
                    map.insert(
                        "input".into(),
                        df_range_choice(
                            Tag::String("minecraft:y".into()),
                            0.0,
                            128.0,
                            inner,
                            dbl(0.0002),
                        ),
                    );
                }
                resolved = df_range_choice(
                    Tag::String("minecraft:y".into()),
                    0.0,
                    128.0,
                    resolved,
                    dbl(0.0002),
                );
            } else if id == "tectonic:lava_tunnel/total" {
                resolved = df_range_choice(
                    Tag::String("minecraft:y".into()),
                    (self.cfg.min_y + 6) as f64,
                    (self.cfg.min_y + 24) as f64,
                    resolved,
                    dbl(0.0),
                );
            } else if id == "tectonic:base_terrain" {
                let depth_df = self.resolve_df("tectonic:depth", depth + 1);
                resolved = df_range_choice(depth_df, -2.0, 1000.0, resolved, dbl(-1.0));
            }
            if matches!(
                id,
                "tectonic:noise/continent/ridges_folded"
                    | "tectonic:overworld/temperature"
                    | "tectonic:overworld/vegetation"
                    | "tectonic:region/spade/lower_tier"
                    | "tectonic:region/club/plateau_spline"
                    | "tectonic:region/club/badlands_ridge"
            ) {
                resolved = df_cache(resolved);
            }
            resolved
        } else {
            Tag::String(id.into())
        };
        self.resolved_memo.insert(id.to_owned(), out.clone());
        out
    }

    fn resolve_tag(&mut self, tag: Tag, depth: usize) -> Tag {
        if depth > 256 {
            return tag;
        }
        match tag {
            Tag::String(ref s) => {
                let id = s.to_string_lossy();
                if id.starts_with("tectonic:") {
                    self.resolve_df(&id, depth)
                } else {
                    tag
                }
            }
            Tag::List(items) => Tag::List(
                items
                    .into_iter()
                    .map(|item| self.resolve_tag(item, depth + 1))
                    .collect(),
            ),
            Tag::Compound(map) => {
                let is_noise_node = map
                    .get(&"noise".into())
                    .is_some_and(|v| matches!(v, Tag::String(s) if s.to_string_lossy().starts_with("tectonic:")));
                let mut resolved_map: Compound = map
                    .into_iter()
                    .map(|(k, v)| {
                        let key_str = k.to_string_lossy();
                        if is_noise_node && key_str == "noise" {
                            (k, v)
                        } else {
                            (k, self.resolve_tag(v, depth + 1))
                        }
                    })
                    .collect();
                if is_noise_node
                    && let Some(Tag::String(s)) = resolved_map.get(&"noise".into())
                {
                    let noise_id = s.to_string_lossy();
                    if let Some((mc_noise, mut scale_mult)) = map_tectonic_noise(&noise_id) {
                        let feat_mult = self.feature_xz_mult();
                        if is_feature_noise(&noise_id) {
                            scale_mult *= feat_mult;
                        }
                        resolved_map.insert("noise".into(), Tag::String(mc_noise.into()));
                        if scale_mult != 1.0 {
                            match resolved_map.get_mut(&"xz_scale".into()) {
                                Some(Tag::Double(bits)) => {
                                    let v = f64::from_bits(*bits) * scale_mult;
                                    *bits = v.to_bits();
                                }
                                Some(Tag::Int(i)) => {
                                    let v = (*i as f64) * scale_mult;
                                    resolved_map.insert("xz_scale".into(), dbl(v));
                                }
                                _ => {}
                            }
                        }
                        if is_mountain_ridge_noise(&noise_id) && feat_mult != 1.0 {
                            match resolved_map.get_mut(&"y_scale".into()) {
                                Some(Tag::Double(bits)) => {
                                    let cur = f64::from_bits(*bits);
                                    if cur != 0.0 {
                                        *bits = (cur * feat_mult).to_bits();
                                    }
                                }
                                Some(Tag::Int(i)) => {
                                    if *i != 0 {
                                        let v = (*i as f64) * feat_mult;
                                        resolved_map.insert("y_scale".into(), dbl(v));
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                if let Some(Tag::String(ty)) = resolved_map.get(&"type".into()) {
                    match ty.to_string_lossy().as_str() {
                        "minecraft:cache" => {
                            if let Some(mut inner) = resolved_map.remove(&"input".into()) {
                                while is_cache_node(&inner) {
                                    if let Tag::Compound(mut inner_map) = inner {
                                        if let Some(next) = inner_map.remove(&"input".into()) {
                                            inner = next;
                                        } else {
                                            inner = Tag::Compound(inner_map);
                                            break;
                                        }
                                    } else {
                                        break;
                                    }
                                }
                                if as_f64(&inner).is_some() {
                                    return inner;
                                }
                                resolved_map.insert("input".into(), inner);
                            }
                        }
                        "minecraft:mul" => {
                            let left = resolved_map.remove(&"left".into());
                            let right = resolved_map.remove(&"right".into());
                            match (left, right) {
                                (Some(l), Some(r)) => match (as_f64(&l), as_f64(&r)) {
                                    (Some(a), Some(b)) => return dbl(a * b),
                                    (Some(0.0), _) | (_, Some(0.0)) => return dbl(0.0),
                                    (Some(1.0), _) => return r,
                                    (_, Some(1.0)) => return l,
                                    _ => {
                                        resolved_map.insert("left".into(), l);
                                        resolved_map.insert("right".into(), r);
                                    }
                                },
                                (l, r) => {
                                    if let Some(l) = l {
                                        resolved_map.insert("left".into(), l);
                                    }
                                    if let Some(r) = r {
                                        resolved_map.insert("right".into(), r);
                                    }
                                }
                            }
                        }
                        "minecraft:add" => {
                            let left = resolved_map.remove(&"left".into());
                            let right = resolved_map.remove(&"right".into());
                            match (left, right) {
                                (Some(l), Some(r)) => match (as_f64(&l), as_f64(&r)) {
                                    (Some(a), Some(b)) => return dbl(a + b),
                                    (Some(0.0), _) => return r,
                                    (_, Some(0.0)) => return l,
                                    _ => {
                                        resolved_map.insert("left".into(), l);
                                        resolved_map.insert("right".into(), r);
                                    }
                                },
                                (l, r) => {
                                    if let Some(l) = l {
                                        resolved_map.insert("left".into(), l);
                                    }
                                    if let Some(r) = r {
                                        resolved_map.insert("right".into(), r);
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Tag::Compound(resolved_map)
            }
            other => other,
        }
    }
}

pub fn build_inline_dimension_type(cfg: TectonicConfig) -> Compound {
    let mut m = base_dimension_type().clone();
    let height = cfg.height();
    m.insert("height".into(), Tag::Int(height));
    m.insert("logical_height".into(), Tag::Int(height));
    m.insert("min_y".into(), Tag::Int(cfg.min_y));
    m
}

pub fn build_inline_noise_settings(cfg: TectonicConfig) -> Compound {
    let mut ns = base_tectonic_noise_settings().clone();
    if let Some(Tag::Compound(noise)) = ns.get_mut(&"noise".into()) {
        noise.insert("min_y".into(), Tag::Int(cfg.min_y));
        noise.insert("height".into(), Tag::Int(cfg.height()));
    }
    let mut resolver = Resolver::new(cfg);
    for section in ["noise_router", "aquifers"] {
        if let Some(tag) = ns.remove(&section.into()) {
            let resolved = resolver.resolve_tag(tag, 0);
            ns.insert(section.into(), resolved);
        }
    }
    ns
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan_tectonic_refs(tag: &Tag, refs: &mut Vec<String>) -> usize {
        match tag {
            Tag::String(s) => {
                let st = s.to_string_lossy();
                if st.starts_with("tectonic:") {
                    refs.push(st);
                }
                1
            }
            Tag::List(items) => 1 + items.iter().map(|i| scan_tectonic_refs(i, refs)).sum::<usize>(),
            Tag::Compound(map) => {
                1 + map.values().map(|v| scan_tectonic_refs(v, refs)).sum::<usize>()
            }
            _ => 1,
        }
    }

    fn inspect_cache_and_depth(
        tag: &Tag,
        parent_is_cache: bool,
        cache_count: &mut usize,
        nested_cache_count: &mut usize,
    ) -> usize {
        match tag {
            Tag::Compound(map) => {
                let this_is_cache = is_cache_node(tag);
                if this_is_cache {
                    *cache_count += 1;
                    if parent_is_cache {
                        *nested_cache_count += 1;
                    }
                }
                let child_max = map
                    .iter()
                    .filter(|(k, _)| k.to_string_lossy() != "noise")
                    .map(|(k, v)| {
                        let pass_cache = this_is_cache && k.to_string_lossy() == "input";
                        inspect_cache_and_depth(v, pass_cache, cache_count, nested_cache_count)
                    })
                    .max()
                    .unwrap_or(0);
                1 + child_max
            }
            Tag::List(items) => items
                .iter()
                .map(|i| inspect_cache_and_depth(i, false, cache_count, nested_cache_count))
                .max()
                .unwrap_or(0),
            _ => 1,
        }
    }

    #[test]
    fn no_tectonic_refs_remain_and_node_count_bounded() {
        let cfg = TectonicConfig::preset_abyss_and_peaks();
        let ns = build_inline_noise_settings(cfg);
        let mut refs = Vec::new();
        let nodes = scan_tectonic_refs(&Tag::Compound(ns), &mut refs);
        assert!(refs.is_empty(), "Leftover tectonic refs: {refs:?}");
        assert!(nodes < 300_000, "Too many nodes: {nodes}");
    }

    #[test]
    fn caches_preserved_collapsed_and_depth_bounded() {
        let cfg = TectonicConfig::preset_default();
        let ns = build_inline_noise_settings(cfg);
        let tag = Tag::Compound(ns);
        let mut cache_count = 0;
        let mut nested_cache_count = 0;
        let max_depth =
            inspect_cache_and_depth(&tag, false, &mut cache_count, &mut nested_cache_count);
        assert!(cache_count > 0, "Expected minecraft:cache nodes to be preserved");
        assert_eq!(
            nested_cache_count, 0,
            "Found {nested_cache_count} nested minecraft:cache nodes"
        );
        assert!(
            max_depth <= 128,
            "Max density nesting depth {max_depth} exceeds safe threshold 128"
        );
    }

    #[test]
    fn constant_folding_shrinks_disabled_features() {
        let full = TectonicConfig::preset_default();
        let mut pruned = full;
        pruned.lava_tunnels = false;
        pruned.cheese_enabled = false;
        pruned.noodle_enabled = false;
        pruned.spaghetti_enabled = false;
        pruned.underground_rivers = false;

        let mut refs = Vec::new();
        let full_nodes = scan_tectonic_refs(&Tag::Compound(build_inline_noise_settings(full)), &mut refs);
        let pruned_nodes = scan_tectonic_refs(&Tag::Compound(build_inline_noise_settings(pruned)), &mut refs);
        assert!(refs.is_empty(), "Leftover tectonic refs: {refs:?}");
        assert!(
            pruned_nodes < full_nodes,
            "Expected pruned nodes ({pruned_nodes}) < full nodes ({full_nodes})"
        );
    }

    #[test]
    fn scaled_up_preset_is_huge_with_y_1007_ceiling() {
        let def = TectonicConfig::preset_default();
        let scaled = TectonicConfig::preset_scaled_up().normalized();
        assert_eq!(scaled.min_y, -64);
        assert_eq!(scaled.max_y, 1007);
        assert_eq!(scaled.height(), 1072);
        assert!(scaled.vertical_scale >= 3.0);
        assert!(scaled.elevation_boost >= 2.0);
        assert!(scaled.continents_scale < def.continents_scale);
        assert!(scaled.erosion_scale < def.erosion_scale);
        assert!(scaled.ridge_scale < def.ridge_scale);
        assert!(scaled.temperature.scale < def.temperature.scale);
        assert!(scaled.vegetation.scale < def.vegetation.scale);

        let dim = build_inline_dimension_type(scaled);
        assert_eq!(dim.get(&"min_y".into()), Some(&Tag::Int(-64)));
        assert_eq!(dim.get(&"height".into()), Some(&Tag::Int(1072)));

        let ns = build_inline_noise_settings(scaled);
        let tag = Tag::Compound(ns);
        let mut refs = Vec::new();
        let nodes = scan_tectonic_refs(&tag, &mut refs);
        assert!(refs.is_empty(), "Leftover tectonic refs: {refs:?}");
        assert!(nodes < 300_000, "Too many nodes: {nodes}");

        let mut cache_count = 0;
        let mut nested_cache_count = 0;
        let max_depth =
            inspect_cache_and_depth(&tag, false, &mut cache_count, &mut nested_cache_count);
        assert_eq!(
            nested_cache_count, 0,
            "Found {nested_cache_count} nested minecraft:cache nodes"
        );
        assert!(
            max_depth <= 128,
            "Max density nesting depth {max_depth} exceeds safe threshold 128"
        );
    }
}
