//! Tectonic-style native Minecraft configuration UI for `world_preset_editor`.

use crate::tectonic_builder::{build_inline_dimension_type, build_inline_noise_settings};
use crate::tectonic_config::{MAX_Y_LIMIT, MIN_Y_LIMIT, TectonicConfig};
use mod_api::{
    ClientHost, DrawContext, Flow, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenRenderPostEvent, ScreenView, Tag, Text,
};
use std::sync::{Mutex, RwLock};

pub const PRESET_ID: &str = "terrain:tectonic_style";
pub const EDITOR_ID: &str = "terrain:tectonic_style_editor";

static TECTONIC_CONFIG: RwLock<TectonicConfig> = RwLock::new(TectonicConfig {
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
    temperature: crate::tectonic_config::NoiseConfig {
        scale: 0.25,
        multiplier: 1.0,
        offset: 0.0,
    },
    vegetation: crate::tectonic_config::NoiseConfig {
        scale: 0.25,
        multiplier: 1.0,
        offset: 0.0,
    },
    depth_cutoff_start: 0.1,
    depth_cutoff_size: 0.1,
    cheese_enabled: true,
    cheese_additive: 0.27,
    noodle_enabled: true,
    noodle_additive: -0.075,
    spaghetti_enabled: true,
});

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Global,
    Continents,
    OceansIslands,
    Biomes,
    Caves,
}

const TABS: [(Tab, &str); 5] = [
    (Tab::Global, "Global Terrain"),
    (Tab::Continents, "Continents"),
    (Tab::OceansIslands, "Oceans & Islands"),
    (Tab::Biomes, "Biomes"),
    (Tab::Caves, "Caves"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    MinY,
    MaxY,
    VerticalScale,
    ElevationBoost,
    LavaTunnels,
    OceanOffset,
    ContinentsScale,
    ErosionScale,
    RidgeScale,
    FlatTerrainSkew,
    UndergroundRivers,
    RollingHills,
    JunglePillars,
    IslandsEnabled,
    IslandScale,
    OceanDepth,
    DeepOceanDepth,
    TempScale,
    TempMult,
    TempOffset,
    VegScale,
    VegMult,
    VegOffset,
    DepthCutoffStart,
    DepthCutoffSize,
    CheeseEnabled,
    CheeseAdditive,
    NoodleEnabled,
    NoodleAdditive,
    SpaghettiEnabled,
}

enum ControlKind {
    Int { min: i32, max: i32, step: i32 },
    Float { min: f64, max: f64, step: f64 },
    Toggle,
}

struct ControlSpec {
    label: &'static str,
    tooltip: &'static str,
    kind: ControlKind,
}

fn spec(field: Field) -> ControlSpec {
    let (label, tooltip, kind) = match field {
        Field::MinY => (
            "Minimum Y",
            "Lowest Y coordinate of the Overworld (must be a multiple of 16).",
            ControlKind::Int { min: MIN_Y_LIMIT, max: 0, step: 16 },
        ),
        Field::MaxY => (
            "Maximum Y",
            "Highest Y coordinate of the Overworld (e.g. 959 for 960 build limit).",
            ControlKind::Int { min: -2017, max: MAX_Y_LIMIT, step: 16 },
        ),
        Field::VerticalScale => (
            "Vertical Scale",
            "Multiplies terrain elevation above sea level. 3.375 gives a 3x scale.",
            ControlKind::Float { min: 0.1, max: 12.0, step: 0.05 },
        ),
        Field::ElevationBoost => (
            "Elevation Boost",
            "Extra quadratic height boost for inland mountain ranges while keeping coasts & plains low.",
            ControlKind::Float { min: 0.0, max: 8.0, step: 0.05 },
        ),
        Field::LavaTunnels => (
            "Lava Tunnels",
            "Generates deep underground lava-filled tunnels.",
            ControlKind::Toggle,
        ),
        Field::OceanOffset => (
            "Ocean Offset",
            "Shifts continentalness between ocean and land. Lower values create larger oceans.",
            ControlKind::Float { min: -1.5, max: 0.5, step: 0.05 },
        ),
        Field::ContinentsScale => (
            "Continents Scale",
            "Horizontal noise frequency of continents. Smaller values make larger continents.",
            ControlKind::Float { min: 0.01, max: 1.0, step: 0.01 },
        ),
        Field::ErosionScale => (
            "Erosion Scale",
            "Horizontal noise frequency of erosion (controls plains vs mountain regions).",
            ControlKind::Float { min: 0.01, max: 1.0, step: 0.01 },
        ),
        Field::RidgeScale => (
            "Ridge Scale",
            "Horizontal noise frequency of mountain ridges and river valleys.",
            ControlKind::Float { min: 0.01, max: 1.0, step: 0.01 },
        ),
        Field::FlatTerrainSkew => (
            "Flat Terrain Skew",
            "Flattens low-lying plains and lowlands near sea level.",
            ControlKind::Float { min: -1.0, max: 1.0, step: 0.05 },
        ),
        Field::UndergroundRivers => (
            "Underground Rivers",
            "Carves subterranean river channels beneath continents.",
            ControlKind::Toggle,
        ),
        Field::RollingHills => (
            "Rolling Hills",
            "Adds gentle rolling hills across continental lowlands.",
            ControlKind::Toggle,
        ),
        Field::JunglePillars => (
            "Jungle Pillars",
            "Generates tall eroded pillars in jungle regions.",
            ControlKind::Toggle,
        ),
        Field::IslandsEnabled => (
            "Islands Enabled",
            "Generates volcanic/mountainous island chains in deep oceans.",
            ControlKind::Toggle,
        ),
        Field::IslandScale => (
            "Island Scale",
            "Horizontal noise frequency of ocean islands.",
            ControlKind::Float { min: 0.01, max: 1.0, step: 0.01 },
        ),
        Field::OceanDepth => (
            "Ocean Depth",
            "Base depth offset for standard oceans.",
            ControlKind::Float { min: -2.0, max: 0.0, step: 0.02 },
        ),
        Field::DeepOceanDepth => (
            "Deep Ocean Depth",
            "Base depth offset for deep ocean trenches.",
            ControlKind::Float { min: -2.0, max: 0.0, step: 0.02 },
        ),
        Field::TempScale => (
            "Temperature Scale",
            "Horizontal noise frequency of biome temperature.",
            ControlKind::Float { min: 0.0, max: 1.0, step: 0.01 },
        ),
        Field::TempMult => (
            "Temperature Multiplier",
            "Multiplies temperature noise amplitude.",
            ControlKind::Float { min: 0.0, max: 2.0, step: 0.05 },
        ),
        Field::TempOffset => (
            "Temperature Offset",
            "Shifts global biome temperature warmer (+) or colder (-).",
            ControlKind::Float { min: -1.0, max: 1.0, step: 0.05 },
        ),
        Field::VegScale => (
            "Vegetation Scale",
            "Horizontal noise frequency of biome humidity/vegetation.",
            ControlKind::Float { min: 0.0, max: 1.0, step: 0.01 },
        ),
        Field::VegMult => (
            "Vegetation Multiplier",
            "Multiplies vegetation noise amplitude.",
            ControlKind::Float { min: 0.0, max: 2.0, step: 0.05 },
        ),
        Field::VegOffset => (
            "Vegetation Offset",
            "Shifts global biome humidity wetter (+) or drier (-).",
            ControlKind::Float { min: -1.0, max: 1.0, step: 0.05 },
        ),
        Field::DepthCutoffStart => (
            "Depth Cutoff Start",
            "Normalized depth where surface caves begin tapering off.",
            ControlKind::Float { min: 0.0, max: 1.0, step: 0.02 },
        ),
        Field::DepthCutoffSize => (
            "Depth Cutoff Size",
            "Transition thickness of the cave depth cutoff.",
            ControlKind::Float { min: 0.001, max: 1.0, step: 0.02 },
        ),
        Field::CheeseEnabled => (
            "Cheese Caves",
            "Enables large open 3D cavern chambers.",
            ControlKind::Toggle,
        ),
        Field::CheeseAdditive => (
            "Cheese Additive",
            "Adjusts density threshold for cheese cave size.",
            ControlKind::Float { min: -0.5, max: 1.0, step: 0.02 },
        ),
        Field::NoodleEnabled => (
            "Noodle Caves",
            "Enables narrow winding noodle tunnels.",
            ControlKind::Toggle,
        ),
        Field::NoodleAdditive => (
            "Noodle Additive",
            "Adjusts density threshold for noodle cave thickness.",
            ControlKind::Float { min: -0.5, max: 0.5, step: 0.01 },
        ),
        Field::SpaghettiEnabled => (
            "Spaghetti Caves",
            "Enables classic spaghetti cave tunnels.",
            ControlKind::Toggle,
        ),
    };
    ControlSpec { label, tooltip, kind }
}

fn tab_fields(tab: Tab) -> &'static [Field] {
    match tab {
        Tab::Global => &[
            Field::MinY,
            Field::MaxY,
            Field::VerticalScale,
            Field::ElevationBoost,
            Field::LavaTunnels,
        ],
        Tab::Continents => &[
            Field::OceanOffset,
            Field::ContinentsScale,
            Field::ErosionScale,
            Field::RidgeScale,
            Field::FlatTerrainSkew,
            Field::UndergroundRivers,
            Field::RollingHills,
            Field::JunglePillars,
        ],
        Tab::OceansIslands => &[
            Field::IslandsEnabled,
            Field::IslandScale,
            Field::OceanDepth,
            Field::DeepOceanDepth,
        ],
        Tab::Biomes => &[
            Field::TempScale,
            Field::TempMult,
            Field::TempOffset,
            Field::VegScale,
            Field::VegMult,
            Field::VegOffset,
        ],
        Tab::Caves => &[
            Field::DepthCutoffStart,
            Field::DepthCutoffSize,
            Field::CheeseEnabled,
            Field::CheeseAdditive,
            Field::NoodleEnabled,
            Field::NoodleAdditive,
            Field::SpaghettiEnabled,
        ],
    }
}

struct PresetEntry {
    label: &'static str,
    tooltip: &'static str,
    build: fn() -> TectonicConfig,
}

const PRESETS: [PresetEntry; 7] = [
    PresetEntry {
        label: "Default",
        tooltip: "Standard Tectonic terrain (-64 to 319, 1.125x vertical scale).",
        build: TectonicConfig::preset_default,
    },
    PresetEntry {
        label: "Scaled Up",
        tooltip: "Wide continents, massive mountain ranges, plateaus & large biomes up to Y 1007 (-64 to 1007, 67 sections).",
        build: TectonicConfig::preset_scaled_up,
    },
    PresetEntry {
        label: "Large Biomes",
        tooltip: "Wider temperature and vegetation zones for expansive biomes.",
        build: TectonicConfig::preset_large_biomes,
    },
    PresetEntry {
        label: "Deserted",
        tooltip: "Hot and arid world dominated by deserts and badlands.",
        build: TectonicConfig::preset_deserted,
    },
    PresetEntry {
        label: "Frozen",
        tooltip: "Cold alpine world with taller peaks (up to Y 383, 28 sections).",
        build: TectonicConfig::preset_frozen,
    },
    PresetEntry {
        label: "Overkill",
        tooltip: "Extreme continents and peaks up to Y 575 (40 sections).",
        build: TectonicConfig::preset_overkill,
    },
    PresetEntry {
        label: "2000m Peaks",
        tooltip: "Maximum 2031 build height with massive 6x vertical scale.",
        build: TectonicConfig::preset_abyss_and_peaks,
    },
];

struct UiState {
    tab: Tab,
    active_preset: Option<usize>,
    dragging: Option<Field>,
    dirty: bool,
    synced_once: bool,
    editing: Option<Field>,
    edit_buf: String,
    last_status: String,
}

static UI_STATE: Mutex<UiState> = Mutex::new(UiState {
    tab: Tab::Global,
    active_preset: Some(0),
    dragging: None,
    dirty: false,
    synced_once: false,
    editing: None,
    edit_buf: String::new(),
    last_status: String::new(),
});

enum WidgetHit {
    Minus(Field),
    Slider(Field, [f32; 4]),
    Plus(Field),
    ValueBox(Field),
    Toggle(Field),
    Reset(Field),
}

struct RowWidgets {
    field: Field,
    row_rect: [f32; 4],
    label_pos: [f32; 2],
    reset_btn: [f32; 4],
    control: RowControl,
}

enum RowControl {
    Slider {
        minus: [f32; 4],
        slider: [f32; 4],
        plus: [f32; 4],
        value_box: [f32; 4],
    },
    Toggle {
        button: [f32; 4],
    },
}

struct Layout {
    header_rect: [f32; 4],
    list_rect: [f32; 4],
    footer_rect: [f32; 4],
    preset_rects: Vec<[f32; 4]>,
    tab_rects: Vec<(Tab, &'static str, [f32; 4])>,
    rows: Vec<RowWidgets>,
}

fn compute_layout(rect: [f32; 4], tab: Tab) -> Layout {
    let [sx, sy, sw, sh] = rect;
    // Leave bottom 34px unobstructed for vanilla world_preset_editor Done/Cancel buttons.
    let footer_bottom = (sy + sh - 34.0).max(sy + 170.0);
    let content_w = (sw - 24.0).clamp(320.0, 560.0);
    let cx = sx + (sw - content_w) * 0.5;

    let compact = sh < 270.0;
    let title_h = if compact { 18.0 } else { 24.0 };
    let tab_h = 20.0;
    let preset_h = 18.0;
    let gap = if compact { 3.0 } else { 5.0 };

    let tab_y = sy + title_h;
    let preset_y = tab_y + tab_h + gap;
    let header_h = (preset_y + preset_h + gap) - sy;
    let header_rect = [sx, sy, sw, header_h];

    let footer_h = if compact { 16.0 } else { 20.0 };
    let footer_y = footer_bottom - footer_h;
    let footer_rect = [sx, footer_y, sw, footer_h];

    let list_y = sy + header_h;
    let list_h = (footer_y - list_y).max(60.0);
    let list_rect = [sx, list_y, sw, list_h];

    // Tabs row
    let tab_gap = 4.0;
    let tab_w = (content_w - tab_gap * (TABS.len() as f32 - 1.0)) / TABS.len() as f32;
    let tab_rects = TABS
        .iter()
        .enumerate()
        .map(|(i, &(t, lbl))| (t, lbl, [cx + i as f32 * (tab_w + tab_gap), tab_y, tab_w, tab_h]))
        .collect();

    // Presets row
    let preset_gap = 4.0;
    let preset_w = (content_w - preset_gap * (PRESETS.len() as f32 - 1.0)) / PRESETS.len() as f32;
    let preset_rects = (0..PRESETS.len())
        .map(|i| [cx + i as f32 * (preset_w + preset_gap), preset_y, preset_w, preset_h])
        .collect();

    // Option rows inside list_rect
    let fields = tab_fields(tab);
    let pad_v = if compact { 4.0 } else { 8.0 };
    let avail_list_h = (list_h - pad_v * 2.0).max(40.0);
    let row_step = (avail_list_h / fields.len().max(1) as f32).clamp(17.0, 26.0);
    let ctrl_h = (row_step - 3.0).clamp(14.0, 20.0);
    let total_rows_h = fields.len() as f32 * row_step;
    let rows_start_y = list_y + ((list_h - total_rows_h) * 0.5).max(pad_v);

    let reset_w = 20.0;
    let ctrl_gap = 4.0;
    let mut rows = Vec::with_capacity(fields.len());

    for (i, &field) in fields.iter().enumerate() {
        let ry = rows_start_y + i as f32 * row_step;
        let row_rect = [cx - 4.0, ry - 1.0, content_w + 8.0, ctrl_h + 2.0];
        let label_pos = [cx + 4.0, ry + (ctrl_h - 8.0) * 0.5];
        let reset_x = cx + content_w - reset_w;
        let reset_btn = [reset_x, ry, reset_w, ctrl_h];
        let right_edge = reset_x - ctrl_gap;

        let control = if matches!(spec(field).kind, ControlKind::Toggle) {
            let btn_w = (content_w * 0.42).clamp(110.0, 210.0);
            RowControl::Toggle {
                button: [right_edge - btn_w, ry, btn_w, ctrl_h],
            }
        } else {
            let total_ctrl_w = (content_w * 0.56).clamp(160.0, 290.0);
            let ctrl_left = right_edge - total_ctrl_w;
            let btn_w = 18.0;
            let val_w = 50.0;
            let minus_x = ctrl_left;
            let value_x = right_edge - val_w;
            let plus_x = value_x - ctrl_gap - btn_w;
            let slider_x = minus_x + btn_w + ctrl_gap;
            let slider_w = (plus_x - ctrl_gap - slider_x).max(44.0);
            RowControl::Slider {
                minus: [minus_x, ry, btn_w, ctrl_h],
                slider: [slider_x, ry, slider_w, ctrl_h],
                plus: [plus_x, ry, btn_w, ctrl_h],
                value_box: [value_x, ry, val_w, ctrl_h],
            }
        };

        rows.push(RowWidgets {
            field,
            row_rect,
            label_pos,
            reset_btn,
            control,
        });
    }

    Layout {
        header_rect,
        list_rect,
        footer_rect,
        preset_rects,
        tab_rects,
        rows,
    }
}

#[inline]
fn hit(rect: [f32; 4], mouse: [f32; 2]) -> bool {
    mouse[0] >= rect[0]
        && mouse[0] <= rect[0] + rect[2]
        && mouse[1] >= rect[1]
        && mouse[1] <= rect[1] + rect[3]
}

fn is_our_editor(host: &dyn ClientHost, screen: &ScreenView<'_>) -> bool {
    screen.id == "world_preset_editor"
        && host
            .preset_editor()
            .is_some_and(|e| e.screen == EDITOR_ID || e.preset == PRESET_ID)
}

fn get_bool(cfg: TectonicConfig, field: Field) -> bool {
    match field {
        Field::LavaTunnels => cfg.lava_tunnels,
        Field::UndergroundRivers => cfg.underground_rivers,
        Field::RollingHills => cfg.rolling_hills,
        Field::JunglePillars => cfg.jungle_pillars,
        Field::IslandsEnabled => cfg.islands_enabled,
        Field::CheeseEnabled => cfg.cheese_enabled,
        Field::NoodleEnabled => cfg.noodle_enabled,
        Field::SpaghettiEnabled => cfg.spaghetti_enabled,
        _ => false,
    }
}

fn set_bool(cfg: &mut TectonicConfig, field: Field, val: bool) {
    match field {
        Field::LavaTunnels => cfg.lava_tunnels = val,
        Field::UndergroundRivers => cfg.underground_rivers = val,
        Field::RollingHills => cfg.rolling_hills = val,
        Field::JunglePillars => cfg.jungle_pillars = val,
        Field::IslandsEnabled => cfg.islands_enabled = val,
        Field::CheeseEnabled => cfg.cheese_enabled = val,
        Field::NoodleEnabled => cfg.noodle_enabled = val,
        Field::SpaghettiEnabled => cfg.spaghetti_enabled = val,
        _ => {}
    }
}

fn toggle_bool(cfg: &mut TectonicConfig, field: Field) {
    let v = get_bool(*cfg, field);
    set_bool(cfg, field, !v);
}

fn get_f64(cfg: TectonicConfig, field: Field) -> f64 {
    match field {
        Field::MinY => cfg.min_y as f64,
        Field::MaxY => cfg.max_y as f64,
        Field::VerticalScale => cfg.vertical_scale,
        Field::ElevationBoost => cfg.elevation_boost,
        Field::OceanOffset => cfg.ocean_offset,
        Field::ContinentsScale => cfg.continents_scale,
        Field::ErosionScale => cfg.erosion_scale,
        Field::RidgeScale => cfg.ridge_scale,
        Field::FlatTerrainSkew => cfg.flat_terrain_skew,
        Field::IslandScale => cfg.island_scale,
        Field::OceanDepth => cfg.ocean_depth,
        Field::DeepOceanDepth => cfg.deep_ocean_depth,
        Field::TempScale => cfg.temperature.scale,
        Field::TempMult => cfg.temperature.multiplier,
        Field::TempOffset => cfg.temperature.offset,
        Field::VegScale => cfg.vegetation.scale,
        Field::VegMult => cfg.vegetation.multiplier,
        Field::VegOffset => cfg.vegetation.offset,
        Field::DepthCutoffStart => cfg.depth_cutoff_start,
        Field::DepthCutoffSize => cfg.depth_cutoff_size,
        Field::CheeseAdditive => cfg.cheese_additive,
        Field::NoodleAdditive => cfg.noodle_additive,
        _ => 0.0,
    }
}

fn set_f64(cfg: &mut TectonicConfig, field: Field, v: f64) {
    match field {
        Field::MinY => cfg.min_y = v.round() as i32,
        Field::MaxY => cfg.max_y = v.round() as i32,
        Field::VerticalScale => cfg.vertical_scale = v,
        Field::ElevationBoost => cfg.elevation_boost = v,
        Field::OceanOffset => cfg.ocean_offset = v,
        Field::ContinentsScale => cfg.continents_scale = v,
        Field::ErosionScale => cfg.erosion_scale = v,
        Field::RidgeScale => cfg.ridge_scale = v,
        Field::FlatTerrainSkew => cfg.flat_terrain_skew = v,
        Field::IslandScale => cfg.island_scale = v,
        Field::OceanDepth => cfg.ocean_depth = v,
        Field::DeepOceanDepth => cfg.deep_ocean_depth = v,
        Field::TempScale => cfg.temperature.scale = v,
        Field::TempMult => cfg.temperature.multiplier = v,
        Field::TempOffset => cfg.temperature.offset = v,
        Field::VegScale => cfg.vegetation.scale = v,
        Field::VegMult => cfg.vegetation.multiplier = v,
        Field::VegOffset => cfg.vegetation.offset = v,
        Field::DepthCutoffStart => cfg.depth_cutoff_start = v,
        Field::DepthCutoffSize => cfg.depth_cutoff_size = v,
        Field::CheeseAdditive => cfg.cheese_additive = v,
        Field::NoodleAdditive => cfg.noodle_additive = v,
        _ => {}
    }
    *cfg = cfg.normalized();
}

fn is_field_default(cfg: TectonicConfig, field: Field) -> bool {
    let def = TectonicConfig::preset_default();
    match spec(field).kind {
        ControlKind::Toggle => get_bool(cfg, field) == get_bool(def, field),
        ControlKind::Int { .. } => get_f64(cfg, field).round() as i32 == get_f64(def, field).round() as i32,
        ControlKind::Float { .. } => (get_f64(cfg, field) - get_f64(def, field)).abs() < 1e-6,
    }
}

fn reset_field(cfg: &mut TectonicConfig, field: Field) {
    let def = TectonicConfig::preset_default();
    match spec(field).kind {
        ControlKind::Toggle => set_bool(cfg, field, get_bool(def, field)),
        _ => set_f64(cfg, field, get_f64(def, field)),
    }
}

fn field_fraction(cfg: TectonicConfig, field: Field) -> f32 {
    let sp = spec(field);
    match sp.kind {
        ControlKind::Int { min, max, .. } => {
            let lo = if field == Field::MaxY { cfg.min_y + 15 } else { min };
            let span = (max - lo).max(1) as f32;
            ((get_f64(cfg, field) as f32 - lo as f32) / span).clamp(0.0, 1.0)
        }
        ControlKind::Float { min, max, .. } => {
            ((get_f64(cfg, field) - min) / (max - min)).clamp(0.0, 1.0) as f32
        }
        ControlKind::Toggle => 0.0,
    }
}

fn apply_slider_fraction(cfg: &mut TectonicConfig, field: Field, frac: f32) {
    let t = frac.clamp(0.0, 1.0) as f64;
    let sp = spec(field);
    match sp.kind {
        ControlKind::Int { min, max, step } => {
            let lo = if field == Field::MaxY { cfg.min_y + 15 } else { min };
            let raw = lo as f64 + t * (max - lo) as f64;
            let snapped = ((raw / step as f64).round() as i32) * step;
            set_f64(cfg, field, snapped as f64);
        }
        ControlKind::Float { min, max, step } => {
            let raw = min + t * (max - min);
            let snapped = (raw / step).round() * step;
            set_f64(cfg, field, snapped);
        }
        ControlKind::Toggle => {}
    }
}

fn step_field(cfg: &mut TectonicConfig, field: Field, dir: i32) {
    let sp = spec(field);
    match sp.kind {
        ControlKind::Int { step, .. } => {
            let cur = get_f64(*cfg, field);
            set_f64(cfg, field, cur + (dir * step) as f64);
        }
        ControlKind::Float { step, .. } => {
            let cur = get_f64(*cfg, field);
            set_f64(cfg, field, cur + dir as f64 * step);
        }
        ControlKind::Toggle => toggle_bool(cfg, field),
    }
}

fn format_field(cfg: TectonicConfig, field: Field) -> String {
    match spec(field).kind {
        ControlKind::Int { .. } => format!("{}", get_f64(cfg, field).round() as i32),
        ControlKind::Float { .. } => format!("{:.3}", get_f64(cfg, field)),
        ControlKind::Toggle => {
            if get_bool(cfg, field) { "ON".into() } else { "OFF".into() }
        }
    }
}

fn sync_to_preset_editor(host: &dyn ClientHost, cfg: TectonicConfig) -> &'static str {
    let Some(mut dims) = host.preset_editor_dimensions() else {
        return "No preset dimensions";
    };
    if let Some(Tag::Compound(ow)) = dims.get_mut(&"minecraft:overworld".into()) {
        ow.insert(
            "type".into(),
            Tag::Compound(build_inline_dimension_type(cfg)),
        );
        if let Some(Tag::Compound(generator)) = ow.get_mut(&"generator".into()) {
            generator.insert(
                "settings".into(),
                Tag::Compound(build_inline_noise_settings(cfg)),
            );
        }
    }
    if host.set_preset_editor_dimensions(dims) {
        "Tectonic config applied"
    } else {
        "Dimension update rejected"
    }
}

fn commit_edit_buffer(host: &dyn ClientHost, ui: &mut UiState) {
    let Some(field) = ui.editing.take() else {
        return;
    };
    if let Ok(val) = ui.edit_buf.trim().parse::<f64>() {
        let old_cfg = *TECTONIC_CONFIG.read().unwrap_or_else(|e| e.into_inner());
        let mut cfg = old_cfg;
        set_f64(&mut cfg, field, val);
        if cfg != old_cfg || ui.dirty {
            *TECTONIC_CONFIG.write().unwrap_or_else(|e| e.into_inner()) = cfg;
            ui.active_preset = None;
            ui.last_status = sync_to_preset_editor(host, cfg).to_string();
            ui.dirty = false;
        }
    }
    ui.edit_buf.clear();
}

fn draw_centered_text(d: &mut dyn DrawContext, text: &str, rect: [f32; 4], argb: u32, shadow: bool) {
    let tw = d.text_width(text);
    let tx = rect[0] + (rect[2] - tw) * 0.5;
    let ty = rect[1] + (rect[3] - 8.0) * 0.5;
    d.text(text, [tx, ty], argb, shadow);
}

fn draw_vanilla_button(
    d: &mut dyn DrawContext,
    rect: [f32; 4],
    label: &str,
    active: bool,
    highlighted: bool,
    text_color: u32,
) {
    let sprite = if !active {
        "widget/button_disabled"
    } else if highlighted {
        "widget/button_highlighted"
    } else {
        "widget/button"
    };
    d.gui_nine_slice(sprite, rect, 0xFFFFFFFF);
    draw_centered_text(d, label, rect, text_color, true);
}

pub fn on_render_post(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if !is_our_editor(host, event.screen) {
        if let Ok(mut ui) = UI_STATE.try_lock() {
            ui.synced_once = false;
        }
        return;
    }

    let cfg = *TECTONIC_CONFIG.read().unwrap_or_else(|e| e.into_inner());
    let mut ui = UI_STATE.lock().unwrap_or_else(|e| e.into_inner());
    if !ui.synced_once {
        ui.last_status = sync_to_preset_editor(host, cfg).to_string();
        ui.synced_once = true;
    }

    let layout = compute_layout(event.screen.rect, ui.tab);
    let mouse = event.screen.mouse;
    let d: &mut dyn DrawContext = event.draw;

    // Vanilla-style full-width header, list backdrop, and footer separators
    d.fill(layout.header_rect, 0x70000000);
    d.fill(layout.list_rect, 0x88000000);
    d.fill(layout.footer_rect, 0x70000000);

    let [lx, ly, lw, lh] = layout.list_rect;
    d.fill([lx, ly, lw, 1.0], 0x55FFFFFF);
    d.fill([lx, ly + lh - 1.0, lw, 1.0], 0x55FFFFFF);

    // Title
    let [hx, hy, hw, _] = layout.header_rect;
    let title = "Tectonic (Rust Fork) — World Configuration";
    let title_w = d.text_width(title);
    d.text(
        title,
        [hx + (hw - title_w) * 0.5, hy + 6.0],
        0xFFFFFFFF,
        true,
    );

    // Category tabs
    for &(tab, lbl, r) in &layout.tab_rects {
        let active = ui.tab == tab;
        let hovered = hit(r, mouse);
        let color = if active {
            0xFFFFFFA0
        } else if hovered {
            0xFFFFFFFF
        } else {
            0xFFE0E0E0
        };
        draw_vanilla_button(d, r, lbl, true, active || hovered, color);
    }

    // Presets bar
    let mut tooltip_lines: Option<Vec<Text>> = None;
    for (i, r) in layout.preset_rects.iter().enumerate() {
        let active = ui.active_preset == Some(i);
        let hovered = hit(*r, mouse);
        let color = if active {
            0xFF55FF55
        } else if hovered {
            0xFFFFFFA0
        } else {
            0xFFE0E0E0
        };
        draw_vanilla_button(d, *r, PRESETS[i].label, true, active || hovered, color);
        if hovered {
            tooltip_lines = Some(vec![
                Text::literal(format!("Preset: {}", PRESETS[i].label)),
                Text::literal(PRESETS[i].tooltip),
            ]);
        }
    }

    // Option rows
    let def_cfg = TectonicConfig::preset_default();
    for row in &layout.rows {
        let sp = spec(row.field);
        let row_hovered = hit(row.row_rect, mouse);
        if row_hovered {
            d.fill(row.row_rect, 0x1EFFFFFF);
            let def_str = format_field(def_cfg, row.field);
            tooltip_lines = Some(vec![
                Text::literal(sp.label),
                Text::literal(sp.tooltip),
                Text::literal(format!("Default: {def_str}")),
            ]);
        }

        let modified = !is_field_default(cfg, row.field);
        let label_color = if modified { 0xFFFFFFA0 } else { 0xFFE2E8F0 };
        d.text(sp.label, row.label_pos, label_color, true);

        // Per-option Reset button
        let reset_hovered = modified && hit(row.reset_btn, mouse);
        draw_vanilla_button(
            d,
            row.reset_btn,
            "R",
            modified,
            reset_hovered,
            if modified { 0xFFFFFFFF } else { 0xFFA0A0A0 },
        );

        match &row.control {
            RowControl::Slider {
                minus,
                slider,
                plus,
                value_box,
            } => {
                draw_vanilla_button(d, *minus, "-", true, hit(*minus, mouse), 0xFFFFFFFF);

                let slider_hovered = hit(*slider, mouse) || ui.dragging == Some(row.field);
                d.gui_nine_slice(
                    if slider_hovered { "widget/slider_highlighted" } else { "widget/slider" },
                    *slider,
                    0xFFFFFFFF,
                );
                let frac = field_fraction(cfg, row.field);
                let handle_w = 8.0;
                let handle_x = slider[0] + (slider[2] - handle_w) * frac;
                d.gui_nine_slice(
                    if slider_hovered {
                        "widget/slider_handle_highlighted"
                    } else {
                        "widget/slider_handle"
                    },
                    [handle_x, slider[1], handle_w, slider[3]],
                    0xFFFFFFFF,
                );

                draw_vanilla_button(d, *plus, "+", true, hit(*plus, mouse), 0xFFFFFFFF);

                let is_editing = ui.editing == Some(row.field);
                let box_hovered = hit(*value_box, mouse);
                d.gui_nine_slice(
                    if is_editing || box_hovered {
                        "widget/text_field_highlighted"
                    } else {
                        "widget/text_field"
                    },
                    *value_box,
                    0xFFFFFFFF,
                );
                let val_str = if is_editing {
                    format!("{}_", ui.edit_buf)
                } else {
                    format_field(cfg, row.field)
                };
                draw_centered_text(
                    d,
                    &val_str,
                    *value_box,
                    if is_editing { 0xFF7DD3FC } else { 0xFFFFFFFF },
                    true,
                );
            }
            RowControl::Toggle { button } => {
                let on = get_bool(cfg, row.field);
                let hovered = hit(*button, mouse);
                let lbl = if on { "ON" } else { "OFF" };
                let color = if on { 0xFF55FF55 } else { 0xFFFF5555 };
                draw_vanilla_button(d, *button, lbl, true, hovered, color);
            }
        }
    }

    // Footer status
    let preset_name = ui
        .active_preset
        .map(|i| PRESETS[i].label)
        .unwrap_or("Custom");
    let sections = cfg.height() / 16;
    let vanilla_mult = sections as f64 / 24.0;
    let summary = format!(
        "Height: {} ({} sections, {:.1}x)  |  {} to {}  |  Preset: {}  |  {}",
        cfg.height(),
        sections,
        vanilla_mult,
        cfg.min_y,
        cfg.max_y,
        preset_name,
        ui.last_status
    );
    draw_centered_text(d, &summary, layout.footer_rect, 0xFFCBD5E1, true);

    if let Some(lines) = tooltip_lines {
        let _ = d.gui_tooltip(&lines, mouse);
    }
}

fn hit_widget(layout: &Layout, mouse: [f32; 2]) -> Option<WidgetHit> {
    for row in &layout.rows {
        if hit(row.reset_btn, mouse) {
            return Some(WidgetHit::Reset(row.field));
        }
        match &row.control {
            RowControl::Slider {
                minus,
                slider,
                plus,
                value_box,
            } => {
                if hit(*minus, mouse) {
                    return Some(WidgetHit::Minus(row.field));
                }
                if hit(*plus, mouse) {
                    return Some(WidgetHit::Plus(row.field));
                }
                if hit(*slider, mouse) {
                    return Some(WidgetHit::Slider(row.field, *slider));
                }
                if hit(*value_box, mouse) {
                    return Some(WidgetHit::ValueBox(row.field));
                }
            }
            RowControl::Toggle { button } => {
                if hit(*button, mouse) {
                    return Some(WidgetHit::Toggle(row.field));
                }
            }
        }
    }
    None
}

pub fn on_mouse_pressed(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    if !is_our_editor(host, event.screen) || event.button != 0 {
        return Flow::Continue;
    }

    let mut ui = UI_STATE.lock().unwrap_or_else(|e| e.into_inner());
    let layout = compute_layout(event.screen.rect, ui.tab);
    let mouse = event.screen.mouse;

    // Presets
    for (i, r) in layout.preset_rects.iter().enumerate() {
        if hit(*r, mouse) {
            commit_edit_buffer(host, &mut ui);
            let cfg = (PRESETS[i].build)().normalized();
            *TECTONIC_CONFIG.write().unwrap_or_else(|e| e.into_inner()) = cfg;
            ui.active_preset = Some(i);
            ui.last_status = sync_to_preset_editor(host, cfg).to_string();
            ui.dirty = false;
            return Flow::Cancel;
        }
    }

    // Tabs
    for &(tab, _, r) in &layout.tab_rects {
        if hit(r, mouse) {
            commit_edit_buffer(host, &mut ui);
            ui.tab = tab;
            return Flow::Cancel;
        }
    }

    let old_cfg = *TECTONIC_CONFIG.read().unwrap_or_else(|e| e.into_inner());
    let mut cfg = old_cfg;
    if let Some(w) = hit_widget(&layout, mouse) {
        match w {
            WidgetHit::Minus(field) => {
                commit_edit_buffer(host, &mut ui);
                step_field(&mut cfg, field, -1);
                if cfg != old_cfg || ui.dirty {
                    *TECTONIC_CONFIG.write().unwrap_or_else(|e| e.into_inner()) = cfg;
                    ui.active_preset = None;
                    ui.last_status = sync_to_preset_editor(host, cfg).to_string();
                    ui.dirty = false;
                }
            }
            WidgetHit::Plus(field) => {
                commit_edit_buffer(host, &mut ui);
                step_field(&mut cfg, field, 1);
                if cfg != old_cfg || ui.dirty {
                    *TECTONIC_CONFIG.write().unwrap_or_else(|e| e.into_inner()) = cfg;
                    ui.active_preset = None;
                    ui.last_status = sync_to_preset_editor(host, cfg).to_string();
                    ui.dirty = false;
                }
            }
            WidgetHit::Reset(field) => {
                commit_edit_buffer(host, &mut ui);
                reset_field(&mut cfg, field);
                if cfg != old_cfg || ui.dirty {
                    *TECTONIC_CONFIG.write().unwrap_or_else(|e| e.into_inner()) = cfg;
                    ui.active_preset = None;
                    ui.last_status = sync_to_preset_editor(host, cfg).to_string();
                    ui.dirty = false;
                }
            }
            WidgetHit::Slider(field, rect) => {
                commit_edit_buffer(host, &mut ui);
                let frac = (mouse[0] - rect[0]) / rect[2];
                apply_slider_fraction(&mut cfg, field, frac);
                if cfg != old_cfg {
                    *TECTONIC_CONFIG.write().unwrap_or_else(|e| e.into_inner()) = cfg;
                    ui.active_preset = None;
                    ui.dirty = true;
                }
                ui.dragging = Some(field);
            }
            WidgetHit::ValueBox(field) => {
                commit_edit_buffer(host, &mut ui);
                ui.editing = Some(field);
                ui.edit_buf = format_field(cfg, field);
            }
            WidgetHit::Toggle(field) => {
                commit_edit_buffer(host, &mut ui);
                toggle_bool(&mut cfg, field);
                if cfg != old_cfg || ui.dirty {
                    *TECTONIC_CONFIG.write().unwrap_or_else(|e| e.into_inner()) = cfg;
                    ui.active_preset = None;
                    ui.last_status = sync_to_preset_editor(host, cfg).to_string();
                    ui.dirty = false;
                }
            }
        }
        return Flow::Cancel;
    }

    if ui.editing.is_some() {
        commit_edit_buffer(host, &mut ui);
    }

    if hit(layout.header_rect, mouse) || hit(layout.list_rect, mouse) || hit(layout.footer_rect, mouse) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub fn on_mouse_dragged(
    host: &dyn ClientHost,
    event: &mut ScreenMouseDraggedPreEvent<'_>,
) -> Flow {
    if !is_our_editor(host, event.screen) || event.button != 0 {
        return Flow::Continue;
    }

    let mut ui = UI_STATE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(field) = ui.dragging else {
        return Flow::Continue;
    };

    let layout = compute_layout(event.screen.rect, ui.tab);
    let slider_rect = layout.rows.iter().find_map(|row| match &row.control {
        RowControl::Slider { slider, .. } if row.field == field => Some(*slider),
        _ => None,
    });
    let Some(rect) = slider_rect else {
        return Flow::Continue;
    };

    let frac = (event.screen.mouse[0] - rect[0]) / rect[2];
    let old_cfg = *TECTONIC_CONFIG.read().unwrap_or_else(|e| e.into_inner());
    let mut cfg = old_cfg;
    apply_slider_fraction(&mut cfg, field, frac);
    if cfg != old_cfg {
        *TECTONIC_CONFIG.write().unwrap_or_else(|e| e.into_inner()) = cfg;
        ui.active_preset = None;
        ui.dirty = true;
    }
    Flow::Cancel
}

pub fn on_mouse_released(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
) -> Flow {
    if !is_our_editor(host, event.screen) || event.button != 0 {
        return Flow::Continue;
    }
    let mut ui = UI_STATE.lock().unwrap_or_else(|e| e.into_inner());
    if ui.dragging.take().is_some() {
        if ui.dirty {
            let cfg = *TECTONIC_CONFIG.read().unwrap_or_else(|e| e.into_inner());
            ui.last_status = sync_to_preset_editor(host, cfg).to_string();
            ui.dirty = false;
        }
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub fn on_key_pressed(host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if !is_our_editor(host, event.screen) {
        return Flow::Continue;
    }
    let mut ui = UI_STATE.lock().unwrap_or_else(|e| e.into_inner());
    if ui.editing.is_none() {
        return Flow::Continue;
    }
    match event.key {
        "key.keyboard.backspace" => {
            ui.edit_buf.pop();
            Flow::Cancel
        }
        "key.keyboard.enter" | "key.keyboard.kp.enter" => {
            commit_edit_buffer(host, &mut ui);
            Flow::Cancel
        }
        "key.keyboard.escape" => {
            ui.editing = None;
            ui.edit_buf.clear();
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

pub fn on_char_typed(host: &dyn ClientHost, event: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    if !is_our_editor(host, event.screen) {
        return Flow::Continue;
    }
    let mut ui = UI_STATE.lock().unwrap_or_else(|e| e.into_inner());
    if ui.editing.is_none() {
        return Flow::Continue;
    }
    if (event.c.is_ascii_digit() || event.c == '-' || event.c == '.') && ui.edit_buf.len() < 8 {
        ui.edit_buf.push(event.c);
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
