use bevy::{prelude::*, text::FontSourceTemplate};

const PANEL: Color = Color::srgb_u8(0xfb, 0xfb, 0xfd);
const PANEL_RAISED: Color = Color::srgb_u8(0xee, 0xf0, 0xf5);
const LINE: Color = Color::srgb_u8(0xd6, 0xd9, 0xe3);
const TEXT_COLOR: Color = Color::srgb_u8(0x1f, 0x23, 0x33);
const TEXT_DIM: Color = Color::srgb_u8(0x6b, 0x70, 0x83);
const ACCENT: Color = Color::srgb_u8(0x6a, 0x4b, 0xc4);
const ON_ACCENT: Color = Color::srgb_u8(0xff, 0xff, 0xff);

const RADIUS: f32 = 14.0;
const ROW_HEIGHT: f32 = 38.0;
const GAP: f32 = 16.0;
const LABEL_GAP: f32 = 6.0;
const FONT_SIZE: f32 = 14.0;
const LABEL_FONT_SIZE: f32 = 11.0;
const FONT: &str = "fonts/InstrumentSans-Regular.ttf";
const MONO_FONT: &str = "fonts/IBMPlexMono-Medium.ttf";

pub fn control_bar() -> impl Scene {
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
            @readout("t", time_readout())
            --
            @readout("gen", generation_readout())
        ]
    }
}

fn readout(label_text: &str, value_scene: impl Scene) -> impl Scene {
    bsn! {
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::End,
            column_gap: Val::Px(LABEL_GAP),
        }
        Children [
            @label(label_text.to_string())
            --
            @value_scene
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

#[derive(Component, Clone, Default)]
pub struct TimeReadout;

fn time_readout() -> impl Scene {
    bsn! {
        Text::new("0.0s")
        TextFont {
            font: FontSourceTemplate::Handle(MONO_FONT),
            font_size: FONT_SIZE
        }
        TextColor(TEXT_COLOR)
        TimeReadout
    }
}

#[derive(Component, Clone, Default)]
pub struct GenerationReadout;

fn generation_readout() -> impl Scene {
    bsn! {
        Text::new("0")
        TextFont {
            font: FontSourceTemplate::Handle(MONO_FONT),
            font_size: FONT_SIZE
        }
        TextColor(TEXT_COLOR)
        GenerationReadout
    }
}