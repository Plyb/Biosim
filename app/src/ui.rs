use bevy::{
    input_focus::{tab_navigation::{NavAction, TabIndex}, FocusCause, InputFocus},
    picking::{cursor::EntityCursor, hover::Hovered},
    prelude::*,
    text::FontSourceTemplate,
    ui::OverrideClip,
    ui_widgets::{
        popover::{Popover, PopoverAlign, PopoverPlacement, PopoverSide},
        MenuAction, MenuButton, MenuEvent, MenuFocusState, MenuItem, MenuPopup,
    },
    window::SystemCursorIcon,
};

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
const HAMBURGER_ICON: &str = "icons/menu.png";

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
            @time_readout()
            --
            @generation_readout()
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
    bsn! {
        Node {
            border_radius: BorderRadius::MAX,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            height: Val::Px(ROW_HEIGHT),
            width: Val::Px(ROW_HEIGHT),
            border: UiRect::all(px(1.0)),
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

const MENU_WIDTH: f32 = 190.0;
const MENU_GAP: f32 = 10.0;
const MENU_PADDING: f32 = 4.0;
const MENU_ROW_RADIUS: f32 = RADIUS * 0.6;
const SHADOW: Color = Color::srgba_u8(20, 22, 40, 46);

fn context_menu_and_button() -> impl Scene {
    bsn! {
        Node {}
        on(on_context_menu_event)
        Children [
            @circle_button(HAMBURGER_ICON, ButtonVariant::Secondary)
            MenuButton
            --
            @context_menu()
        ]
    }
}

#[derive(Component, Clone, Default)]
pub struct ContextMenuPopup;

fn context_menu() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            width: px(MENU_WIDTH),
            padding: UiRect::all(px(MENU_PADDING)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(RADIUS)),
        }
        BackgroundColor(PANEL)
        BorderColor::all(LINE)
        BoxShadow::new(SHADOW, px(0), px(6), px(0), px(24))
        ContextMenuPopup
        MenuPopup
        Visibility::Hidden
        GlobalZIndex(100)
        Popover {
            positions: vec![PopoverPlacement {
                side: PopoverSide::Top,
                align: PopoverAlign::End,
                gap: MENU_GAP,
            }],
            window_margin: MENU_GAP,
        }
        // Without this the popup is clipped to the bounds of its ancestors.
        OverrideClip
        Children [
            @menu_row("Snapshots")
        ]
    }
}

#[derive(Component, Clone, Default)]
pub struct MenuRow;

fn menu_row(text: &'static str) -> impl Scene {
    bsn! {
        Node {
            height: px(ROW_HEIGHT),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
            padding: UiRect::horizontal(px(8)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(MENU_ROW_RADIUS)),
        }
        BackgroundColor(Color::NONE)
        BorderColor::all(Color::NONE)
        // Menu popups only stay open while something inside them has focus.
        MenuItem
        MenuRow
        TabIndex(0)
        Hovered
        EntityCursor::System(SystemCursorIcon::Pointer)
        Children [
            Text::new("‹")
            TextFont {
                font: FontSourceTemplate::Handle(MONO_FONT),
                font_size: FONT_SIZE
            }
            TextColor(TEXT_DIM)
            --
            Text::new(text)
            TextFont {
                font: FontSourceTemplate::Handle(FONT),
                font_size: FONT_SIZE
            }
            TextColor(TEXT_COLOR)
        ]
    }
}

fn on_context_menu_event(
    mut event: On<MenuEvent>,
    children: Query<&Children>,
    popups: Query<&Visibility, With<ContextMenuPopup>>,
    buttons: Query<(), With<MenuButton>>,
    mut commands: Commands,
    mut focus: ResMut<InputFocus>,
) {
    let Ok(children) = children.get(event.source) else {
        return;
    };
    let popup = children.iter().find(|child| popups.contains(*child));
    let button = children.iter().find(|child| buttons.contains(*child));

    match event.action {
        MenuAction::Open(nav) => {
            let Some(popup) = popup else { return };
            event.propagate(false);
            commands.entity(popup).try_insert((Visibility::Visible, MenuFocusState::Opening(nav)));
        }
        MenuAction::Toggle => {
            let Some(popup) = popup else { return };
            event.propagate(false);
            if popups.get(popup) == Ok(&Visibility::Visible) {
                commands.entity(popup).try_insert(Visibility::Hidden);
            } else {
                commands.entity(popup).try_insert((Visibility::Visible, MenuFocusState::Opening(NavAction::First)));
            }
        }
        MenuAction::CloseAll => {
            let Some(popup) = popup else { return };
            event.propagate(false);
            commands.entity(popup).try_insert(Visibility::Hidden);
        }
        MenuAction::FocusRoot => {
            let Some(button) = button else { return };
            event.propagate(false);
            focus.set(button, FocusCause::Navigated);
        }
    }
}

pub fn update_button_hover(
    mut buttons: Query<(&Hovered, &ButtonVariant, &mut BackgroundColor, &mut BorderColor), Changed<Hovered>>,
) {
    for (hovered, variant, mut background_color, mut border_color) in &mut buttons {
        let ButtonStyling { background_color: new_background_color, border_color : new_border_color } =
            if hovered.0 { hovered_button_styling(variant.to_owned()) } else { normal_button_styling(variant.to_owned()) };
        background_color.0 = new_background_color;
        border_color.set_all(new_border_color);

    }
}

pub fn update_menu_row_hover(
    mut rows: Query<(&Hovered, &mut BackgroundColor, &mut BorderColor), (With<MenuRow>, Changed<Hovered>)>,
) {
    for (hovered, mut background_color, mut border_color) in &mut rows {
        let (new_background_color, new_border_color) =
            if hovered.0 { (PANEL_RAISED, LINE) } else { (Color::NONE, Color::NONE) };
        background_color.0 = new_background_color;
        border_color.set_all(new_border_color);
    }
}
