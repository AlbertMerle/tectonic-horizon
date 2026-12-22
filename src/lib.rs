//! Tectonic (Rust Fork) — Tectonic-Style world type with full Tectonic config UI for Horizon.

mod json_tag;
mod preset_ui;
mod tectonic_builder;
mod tectonic_config;
mod tectonic_dfs;

use mod_api::{
    self, ClientHost, Flow, Hooks, PresetEditor, RegisterPresetEditorsEvent, RegistrationContext,
    ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseDraggedPreEvent, ScreenRenderPostEvent,
};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register_preset_editors(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterPresetEditorsEvent<'_>,
    ) {
        event.editors.push(PresetEditor {
            preset: preset_ui::PRESET_ID.into(),
            screen: preset_ui::EDITOR_ID.into(),
        });
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        preset_ui::on_render_post(host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        preset_ui::on_mouse_pressed(host, event)
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        preset_ui::on_mouse_dragged(host, event)
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        preset_ui::on_mouse_released(host, event)
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        preset_ui::on_key_pressed(host, event)
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        preset_ui::on_char_typed(host, event)
    }
}
