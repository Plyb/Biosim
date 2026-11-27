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

use super::{
    circle_button, ButtonVariant, FONT, FONT_SIZE, LINE, MONO_FONT, PANEL, PANEL_RAISED, RADIUS,
    ROW_HEIGHT, TEXT_COLOR, TEXT_DIM,
};

const HAMBURGER_ICON: &str = "icons/menu.png";

const MENU_WIDTH: f32 = 190.0;
const MENU_GAP: f32 = 10.0;
const MENU_PADDING: f32 = 4.0;
const MENU_ROW_RADIUS: f32 = RADIUS * 0.6;
const SHADOW: Color = Color::srgba_u8(20, 22, 40, 46);

pub(super) fn context_menu_and_button() -> impl Scene {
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

pub(super) fn update_menu_row_hover(
    mut rows: Query<(&Hovered, &mut BackgroundColor, &mut BorderColor), (With<MenuRow>, Changed<Hovered>)>,
) {
    for (hovered, mut background_color, mut border_color) in &mut rows {
        let (new_background_color, new_border_color) =
            if hovered.0 { (PANEL_RAISED, LINE) } else { (Color::NONE, Color::NONE) };
        background_color.0 = new_background_color;
        border_color.set_all(new_border_color);
    }
}
