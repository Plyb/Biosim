use bevy::{
    picking::{cursor::{CursorIconPlugin, EntityCursor}, hover::{HoverMap, Hovered}},
    prelude::*,
    text::FontSourceTemplate,
    window::SystemCursorIcon,
};
use bevy_pancam::{PanCam, PanCamSystems};
use duration_breakdown::DurationBreakdown;
use unit_prefix::NumberPrefix;

use crate::biosim_plugin::{SimClock, WorldComponent};

mod context_menu;
mod pause_button;
mod timeline;

use context_menu::{context_menu_and_button, update_menu_row_hover};
use pause_button::{pause_button, update_pause_icon};
use timeline::{timeline, update_timeline};

const PANEL: Color = Color::srgb_u8(0xfb, 0xfb, 0xfd);
const PANEL_RAISED: Color = Color::srgb_u8(0xee, 0xf0, 0xf5);
const LINE: Color = Color::srgb_u8(0xd6, 0xd9, 0xe3);
const TEXT_COLOR: Color = Color::srgb_u8(0x1f, 0x23, 0x33);
const TEXT_DIM: Color = Color::srgb_u8(0x6b, 0x70, 0x83);
const ACCENT: Color = Color::srgb_u8(0x6a, 0x4b, 0xc4);
const ACCENT_HOVER: Color = Color::srgb_u8(0x72, 0x51, 0xd4);
const ON_ACCENT: Color = Color::srgb_u8(0xff, 0xff, 0xff);

const RADIUS: f32 = 14.0;
const ROW_HEIGHT: f32 = 38.0;
const GAP: f32 = 16.0;
const LABEL_GAP: f32 = 6.0;
const FONT_SIZE: f32 = 14.0;
const LABEL_FONT_SIZE: f32 = 11.0;


const FONT: &str = "fonts/InstrumentSans-Medium.ttf";
const MONO_FONT: &str = "fonts/IBMPlexMono-Medium.ttf";

pub struct BiosimUiPlugin;

impl Plugin for BiosimUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(CursorIconPlugin)
            .add_systems(Startup, spawn_control_bar)
            .add_systems(Update, (
                update_button_hover,
                update_menu_row_hover,
                block_pan_over_ui.before(PanCamSystems),
                update_ui_elements,
                update_timeline,
                update_pause_icon,
            ));
    }
}

fn pointer_over_ui(hover_map: &HoverMap, nodes: &Query<(), With<Node>>) -> bool {
    hover_map.values().flat_map(|hits| hits.keys()).any(|e| nodes.contains(*e))
}

fn block_pan_over_ui(
    mouse: Res<ButtonInput<MouseButton>>,
    hover_map: Res<HoverMap>,
    nodes: Query<(), With<Node>>,
    mut cams: Query<&mut PanCam>,
) {
    for mut cam in &mut cams {
        let held = cam.grab_buttons.iter().any(|b| mouse.pressed(*b) && !mouse.just_pressed(*b));
        if !held {
            cam.enabled = !pointer_over_ui(&hover_map, &nodes);
        }
    }
}

fn update_ui_elements(
    sim_clock: Res<SimClock>,
    mut time_readout_texts: Query<&mut Text, (With<TimeReadout>, Without<GenerationReadout>)>,
    world_query: Query<&WorldComponent>,
    mut generation_readout_texts: Query<&mut Text, (With<GenerationReadout>, Without<TimeReadout>)>,
) {
    for mut time_readout_text in &mut time_readout_texts {
        let breakdown = DurationBreakdown::from(sim_clock.elapsed);
        let time_str = format!("{}d {:02}h {:02}m {:02}s", breakdown.days(), breakdown.hours(), breakdown.minutes(), breakdown.seconds());
        time_readout_text.0 = time_str;
    }

    for world_component in &world_query {
        for mut generation_readout_text in &mut generation_readout_texts {
            generation_readout_text.0 = match NumberPrefix::decimal(world_component.metadata.generation as f64) {
                NumberPrefix::Standalone(generations) => format!("{:04}", generations),
                NumberPrefix::Prefixed(prefix, n) => format!("{:03}{}", n as u16, prefix),
            };
        }
    }
}

fn spawn_control_bar(mut commands: Commands) {
    commands.spawn_scene(control_bar());
}

fn control_bar() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(0.0),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(GAP),
            padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
            border: UiRect::top(Val::Px(1.0)),
        }
        BackgroundColor(PANEL)
        BorderColor::all(LINE)
        Children [
            @pause_button()
            --
            @time_readout()
            --
            @generation_readout()
            --
            @timeline()
            --
            @context_menu_and_button()
        ]
    }
}

fn readout(label_text: &str, initial_value: &str, marker_component: impl Component + Clone + Unpin) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::End,
            column_gap: Val::Px(LABEL_GAP),
        }
        Children [
            @label(label_text.to_string())
            --
            @readout_value(initial_value.to_string(), marker_component)
        ]
    }
}

fn label(text: String) -> impl Scene {
    bsn! {
        Text::new(text)
        TextFont {
            font: FontSourceTemplate::Handle(MONO_FONT),
            font_size: LABEL_FONT_SIZE
        }
        TextColor(TEXT_DIM)
    }
}

fn readout_value(initial_value: String, marker_component: impl Component + Clone + Unpin) -> impl Scene {
    bsn! {
        Text::new(initial_value)
        TextFont {
            font: FontSourceTemplate::Handle(MONO_FONT),
            font_size: FONT_SIZE
        }
        TextColor(TEXT_COLOR)
        marker_component
    }
}

#[derive(Component, Clone, Default)]
pub struct TimeReadout;

fn time_readout() -> impl Scene {
    readout("t", "0.0 s", TimeReadout)
}

#[derive(Component, Clone, Default)]
pub struct GenerationReadout;

fn generation_readout() -> impl Scene {
    readout("gen", "0", GenerationReadout)
}

#[derive(Component, Clone, Copy, Default)]
pub enum ButtonVariant { #[default] Secondary, Primary }

struct ButtonStyling {
    background_color: Color,
    border_color: Color
}

fn normal_button_styling(variant: ButtonVariant) -> ButtonStyling {
    let background_color = match variant {
        ButtonVariant::Primary => ACCENT,
        ButtonVariant::Secondary => PANEL_RAISED,
    };
    let border_color = match variant {
        ButtonVariant::Primary => ACCENT,
        ButtonVariant::Secondary => LINE,
    };
    ButtonStyling { background_color, border_color }
}

fn hovered_button_styling(variant: ButtonVariant) -> ButtonStyling {
    let background_color = match variant {
        ButtonVariant::Primary => ACCENT_HOVER,
        ButtonVariant::Secondary => PANEL_RAISED,
    };
    let border_color = match variant {
        ButtonVariant::Primary => ACCENT_HOVER,
        ButtonVariant::Secondary => TEXT_DIM,
    };
    ButtonStyling { background_color, border_color }
}

fn circle_button(icon_path: &'static str, variant: ButtonVariant) -> impl Scene {
    let ButtonStyling { background_color, border_color } = normal_button_styling(variant);
    let icon_tint = match variant {
        ButtonVariant::Primary => PANEL,
        ButtonVariant::Secondary => TEXT_COLOR,
    };
    // Bevy draws the background inside the border, so a fill and border of the same color leave
    // a faint seam where their antialiased edges meet. Primary buttons are drawn by the fill alone.
    let border_width = match variant {
        ButtonVariant::Primary => 0.0,
        ButtonVariant::Secondary => 1.0,
    };
    bsn! {
        Node {
            border_radius: BorderRadius::MAX,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            height: Val::Px(ROW_HEIGHT),
            width: Val::Px(ROW_HEIGHT),
            border: UiRect::all(px(border_width)),
        }
        BackgroundColor(background_color)
        BorderColor::all(border_color)
        Hovered
        EntityCursor::System(SystemCursorIcon::Pointer)
        variant
        Children [
            @icon(icon_path, icon_tint)
        ]
    }
}

fn icon(path: &'static str, tint: Color) -> impl Scene {
    bsn! {
        Node { width: px(14), height: px(14) }
        ImageNode {
            image: path,
            color: tint,
        }
    }
}

fn update_button_hover(
    mut buttons: Query<(&Hovered, &ButtonVariant, &mut BackgroundColor, &mut BorderColor), Changed<Hovered>>,
) {
    for (hovered, variant, mut background_color, mut border_color) in &mut buttons {
        let ButtonStyling { background_color: new_background_color, border_color : new_border_color } =
            if hovered.0 { hovered_button_styling(variant.to_owned()) } else { normal_button_styling(variant.to_owned()) };
        background_color.0 = new_background_color;
        border_color.set_all(new_border_color);

    }
}
