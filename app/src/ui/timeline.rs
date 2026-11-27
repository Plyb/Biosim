use bevy::prelude::*;

use crate::biosim_plugin::SnapshotIndex;

use super::{ACCENT, PANEL, PANEL_RAISED, ROW_HEIGHT, TEXT_COLOR};

const TRACK_HEIGHT: f32 = 4.0;
const MARKER_SIZE: f32 = 16.0;
const MARKER_BORDER: f32 = 2.0;
const PLAYHEAD_WIDTH: f32 = 3.0;
const PLAYHEAD_HEIGHT: f32 = 16.0;
const MIN_WIDTH: f32 = 60.0;
// 35% accent mixed into PANEL_RAISED.
const TRACK_FILL: Color = Color::srgb_u8(0xc0, 0xb6, 0xe4);

// The timeline always spans at least this long, and keeps some headroom past the current time
// so the playhead doesn't sit flush against the right edge.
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
    time_secs: f32,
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
        ]
    }
}

fn marker(time_secs: f32) -> impl Bundle {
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
        TimelineMarker { time_secs },
    )
}

pub(super) fn update_timeline(
    time: Res<Time>,
    snapshot_index: Res<SnapshotIndex>,
    containers: Query<Entity, With<TimelineMarkers>>,
    mut markers: Query<(&TimelineMarker, &mut Node), (Without<TimelineFill>, Without<TimelinePlayhead>)>,
    mut fills: Query<&mut Node, (With<TimelineFill>, Without<TimelinePlayhead>)>,
    mut playheads: Query<&mut Node, (With<TimelinePlayhead>, Without<TimelineFill>)>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs();
    let span = (now * HEADROOM).max(MIN_SPAN_SECS);
    let now_percent = percent(now / span * 100.0);

    for mut fill in &mut fills {
        fill.width = now_percent;
    }
    for mut playhead in &mut playheads {
        playhead.left = now_percent;
    }
    for (marker, mut node) in &mut markers {
        node.left = percent(marker.time_secs / span * 100.0);
    }

    // The index only ever grows, so any records past the markers we already have are new.
    let Ok(container) = containers.single() else {
        return;
    };
    let existing = markers.iter().len();
    for record in snapshot_index.0.iter().skip(existing) {
        let time_secs = record.metadata.time_ms as f32 / 1000.0;
        commands.spawn((marker(time_secs), ChildOf(container)));
    }
}
