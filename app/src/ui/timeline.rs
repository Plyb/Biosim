use std::time::Duration;

use bevy::{
    picking::{cursor::EntityCursor, events::PointerClick},
    prelude::*,
    window::SystemCursorIcon,
};

use crate::biosim_plugin::{LoadSnapshot, LoadedSnapshot, SimClock, SnapshotIndex};

use super::{ACCENT, PANEL, PANEL_RAISED, ROW_HEIGHT, TEXT_COLOR};

const TRACK_HEIGHT: f32 = 4.0;
const MARKER_SIZE: f32 = 16.0;
const MARKER_BORDER: f32 = 2.0;
const PLAYHEAD_WIDTH: f32 = 3.0;
const PLAYHEAD_HEIGHT: f32 = 16.0;
const MIN_WIDTH: f32 = 60.0;
// 35% accent mixed into PANEL_RAISED.
const TRACK_FILL: Color = Color::srgb_u8(0xc0, 0xb6, 0xe4);
const AHEAD_OF_PLAYHEAD_ALPHA: f32 = 0.35;

// The timeline always spans at least this long, and keeps some headroom past the furthest point
// reached so the playhead doesn't sit flush against the right edge.
const MIN_SPAN_SECS: f32 = 60.0;
const HEADROOM: f32 = 1.08;

#[derive(Component, Clone, Default)]
pub struct TimelineFill;

#[derive(Component, Clone, Default)]
pub struct TimelinePlayhead;

#[derive(Component, Clone, Default)]
pub struct TimelineMarkers;

#[derive(Component, Clone, Default)]
pub struct TimelineMarker {
    /// Position of this marker's snapshot in `SnapshotIndex`.
    index: usize,
}

pub(super) fn timeline() -> impl Scene {
    bsn! {
        Node {
            flex_grow: 1.0,
            min_width: px(MIN_WIDTH),
            height: px(ROW_HEIGHT),
        }
        Children [
            // Track
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(50),
                height: px(TRACK_HEIGHT),
                margin: UiRect::top(px(-TRACK_HEIGHT / 2.0)),
                border_radius: BorderRadius::MAX,
            }
            BackgroundColor(PANEL_RAISED)
            --
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                width: percent(0),
                top: percent(50),
                height: px(TRACK_HEIGHT),
                margin: UiRect::top(px(-TRACK_HEIGHT / 2.0)),
                border_radius: BorderRadius::MAX,
            }
            BackgroundColor(TRACK_FILL)
            TimelineFill
            --
            // Snapshot markers are spawned into this as snapshots are saved.
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
            }
            // Rounding each marker to whole pixels separately makes their spacing jitter as the
            // timeline rescales; unrounded, they all slide together.
            LayoutConfig { use_rounding: false }
            TimelineMarkers
            --
            Node {
                position_type: PositionType::Absolute,
                left: percent(0),
                top: percent(50),
                width: px(PLAYHEAD_WIDTH),
                height: px(PLAYHEAD_HEIGHT),
                margin: UiRect::new(px(-PLAYHEAD_WIDTH / 2.0), px(0), px(-PLAYHEAD_HEIGHT / 2.0), px(0)),
                border_radius: BorderRadius::MAX,
            }
            BackgroundColor(ACCENT)
            TimelinePlayhead
            // Let clicks through to a marker underneath the playhead.
            Pickable::IGNORE
        ]
    }
}

fn marker(index: usize) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            top: percent(50),
            width: px(MARKER_SIZE),
            height: px(MARKER_SIZE),
            margin: UiRect::new(px(-MARKER_SIZE / 2.0), px(0), px(-MARKER_SIZE / 2.0), px(0)),
            border: UiRect::all(px(MARKER_BORDER)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(TEXT_COLOR),
        EntityCursor::System(SystemCursorIcon::Pointer),
        TimelineMarker { index },
    )
}

fn on_marker_click(click: On<PointerClick>, markers: Query<&TimelineMarker>, mut commands: Commands) {
    if let Ok(marker) = markers.get(click.entity) {
        commands.trigger(LoadSnapshot { index: marker.index });
    }
}

fn marker_colors(index: usize, ahead_of_playhead: bool, loaded: Option<usize>) -> (Color, Color) {
    if loaded == Some(index) {
        (ACCENT, ACCENT)
    } else if ahead_of_playhead {
        (PANEL, TEXT_COLOR.with_alpha(AHEAD_OF_PLAYHEAD_ALPHA))
    } else {
        (PANEL, TEXT_COLOR)
    }
}

pub(super) fn update_timeline(
    sim_clock: Res<SimClock>,
    snapshot_index: Res<SnapshotIndex>,
    loaded_snapshot: Res<LoadedSnapshot>,
    containers: Query<Entity, With<TimelineMarkers>>,
    mut markers: Query<
        (&TimelineMarker, &mut Node, &mut BackgroundColor, &mut BorderColor),
        (Without<TimelineFill>, Without<TimelinePlayhead>),
    >,
    mut fills: Query<&mut Node, (With<TimelineFill>, Without<TimelinePlayhead>)>,
    mut playheads: Query<&mut Node, (With<TimelinePlayhead>, Without<TimelineFill>)>,
    mut commands: Commands,
    mut furthest_reached: Local<f32>,
) {
    let now = sim_clock.elapsed.as_secs_f32();
    // Scaling to the furthest point reached rather than to now keeps the timeline from snapping
    // when rewinding. Every snapshot was saved at a point the playhead reached, so this covers them too.
    *furthest_reached = furthest_reached.max(now);
    let span = (*furthest_reached * HEADROOM).max(MIN_SPAN_SECS);
    let now_percent = percent(now / span * 100.0);

    for mut fill in &mut fills {
        fill.width = now_percent;
    }
    for mut playhead in &mut playheads {
        playhead.left = now_percent;
    }
    for (marker, mut node, mut background_color, mut border_color) in &mut markers {
        let Some(record) = snapshot_index.0.get(marker.index) else {
            continue;
        };
        node.left = percent(record.metadata.time_ms as f32 / 1000.0 / span * 100.0);

        // Bevy draws the background inside the border, so a same-colored fill and border leave a
        // faint seam where their antialiased edges meet. A solid marker is drawn by the fill alone.
        let border_width = if loaded_snapshot.0 == Some(marker.index) { 0.0 } else { MARKER_BORDER };
        if node.border.left != px(border_width) {
            node.border = UiRect::all(px(border_width));
        }

        // Snapshots past the playhead are ones a replay hasn't reached yet.
        let ahead_of_playhead = Duration::from_millis(record.metadata.time_ms) > sim_clock.elapsed;
        let (background, border) = marker_colors(marker.index, ahead_of_playhead, loaded_snapshot.0);
        background_color.set_if_neq(BackgroundColor(background));
        border_color.set_if_neq(BorderColor::all(border));
    }

    // The index only ever grows, so any records past the markers we already have are new.
    let Ok(container) = containers.single() else {
        return;
    };
    let existing = markers.iter().len();
    for index in existing..snapshot_index.0.len() {
        commands.spawn((marker(index), ChildOf(container))).observe(on_marker_click);
    }
}
