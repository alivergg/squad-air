use crate::net::{current_stream_telemetry, RemoteStreamInfo};
use crate::ui::{
    components::with_tooltip,
    icons::{icon, icon_colored, IconKind},
    theme::{
        canvas_panel_style, m3_slider_style, pill_danger_button, pill_primary_button,
        pill_tonal_button, M3_ERROR, M3_ON_PRIMARY, M3_ON_SURFACE, M3_ON_SURFACE_VARIANT,
        M3_OUTLINE_VARIANT, M3_PRIMARY, M3_SURFACE_HIGHEST,
    },
    Message, SquadApp,
};
use iced::{
    alignment::{Horizontal, Vertical},
    widget::{
        button, column, container, horizontal_space, row, slider, stack, text, tooltip::Position,
    },
    Background, Border, Color, Element, Length, Theme,
};
use std::sync::Arc;

fn live_pill_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(M3_ERROR)),
        text_color: Some(M3_ON_PRIMARY),
        border: Border {
            radius: 6.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn video_canvas_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb(0.05, 0.05, 0.07))),
        border: Border {
            color: M3_OUTLINE_VARIANT,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

fn stream_volume_control<'a>(app: &SquadApp) -> Element<'a, Message> {
    let pct = (app.config.stream_volume * 100.0).round() as i32;
    row![
        with_tooltip(
            icon_colored(IconKind::VolumeUp, 14.0, M3_ON_SURFACE_VARIANT),
            app.t("stream-volume-tip"),
            Position::Bottom,
        ),
        slider(0.0..=200.0, app.config.stream_volume * 100.0, |v| {
            Message::StreamVolumeChanged(v / 100.0)
        })
        .step(1.0_f32)
        .width(Length::Fixed(92.0))
        .style(m3_slider_style),
        text(format!("{pct}%"))
            .size(11)
            .width(Length::Fixed(34.0))
            .color(M3_ON_SURFACE_VARIANT),
    ]
    .spacing(6)
    .align_y(Vertical::Center)
    .into()
}

pub fn view_stream_stage(app: &SquadApp) -> Element<'_, Message> {
    let is_preview = app.local_stream_preview && app.watched_peer_id.is_none();
    if app.watched_peer_id.is_none() && !is_preview {
        return container(text("")).into();
    }

    let telemetry = current_stream_telemetry();
    let (title_text, meta_text, has_audio, badge_label, close_msg, show_mesh_badge) = if is_preview
    {
        let (_, preview_h) = app
            .capture_targets
            .get(app.selected_capture_target_idx)
            .map(|t| {
                let (w, h) = t.native_dimensions();
                app.share_resolution.target_dimensions(w, h)
            })
            .unwrap_or((1920, 1080));
        let mut meta = format!("{}p • {} FPS", preview_h, app.share_fps.as_u8());
        if telemetry.effective_bitrate_bps > 0 {
            let mbps = (telemetry.effective_bitrate_bps + 500_000) / 1_000_000;
            meta.push_str(&format!(" • {mbps} Mbps"));
        }
        if telemetry.relayed_viewers > 0 {
            let mesh_info = app.tf(
                "stream-viewers-mesh",
                &[
                    (
                        "total",
                        fluent_bundle::FluentValue::from(telemetry.total_viewers()),
                    ),
                    (
                        "direct",
                        fluent_bundle::FluentValue::from(telemetry.direct_viewers),
                    ),
                    (
                        "relayed",
                        fluent_bundle::FluentValue::from(telemetry.relayed_viewers),
                    ),
                ],
            );
            meta.push_str(&format!(" • {mesh_info}"));
        }
        (
            app.t("stream-preview-title"),
            meta,
            false,
            app.t("stream-preview-badge"),
            Message::ToggleLocalStreamPreview,
            telemetry.relayed_viewers > 0,
        )
    } else {
        let Some(watched_id) = app.watched_peer_id else {
            return container(text("")).into();
        };
        let watched_peer = app.peers.iter().find(|p| p.peer_id == watched_id);
        let fallback_streamer = app.t("stream-streamer-fallback");
        let streamer_name = watched_peer
            .map(|p| p.nickname.as_str())
            .unwrap_or(&fallback_streamer);
        let meta = watched_peer
            .and_then(|p| p.stream_info.as_ref())
            .map(|info: &RemoteStreamInfo| format!("{}p • {} FPS", info.height, info.fps))
            .unwrap_or_else(|| app.t("common-connecting"));
        let audio_flag = watched_peer
            .and_then(|p| p.stream_info.as_ref())
            .is_some_and(|info| info.has_audio);
        (
            app.tf(
                "stream-peer-screen",
                &[("name", fluent_bundle::FluentValue::from(streamer_name))],
            ),
            meta,
            audio_flag,
            app.t("room-live-badge"),
            Message::StopWatchingStream,
            telemetry.watched_relay_parent.is_some() || telemetry.is_relaying_for_peer,
        )
    };

    let close_tip = if is_preview {
        app.t("stream-close-preview")
    } else {
        app.t("stream-stop-watching")
    };

    let mut top_bar = row![
        container(text(badge_label).size(10).color(M3_ON_PRIMARY))
            .padding([3, 7])
            .style(live_pill_style),
        column![
            text(title_text).size(14).color(M3_ON_SURFACE),
            text(meta_text).size(11).color(M3_ON_SURFACE_VARIANT),
        ]
        .spacing(1),
    ]
    .spacing(10)
    .align_y(Vertical::Center);

    if show_mesh_badge {
        top_bar = top_bar.push(
            container(text(app.t("stream-relay-badge")).size(10).color(M3_PRIMARY))
                .padding([3, 7])
                .style(|_t: &Theme| container::Style {
                    background: Some(Background::Color(M3_SURFACE_HIGHEST)),
                    border: Border {
                        color: M3_OUTLINE_VARIANT,
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                }),
        );
    }

    top_bar = top_bar.push(horizontal_space());

    if has_audio {
        top_bar = top_bar.push(stream_volume_control(app));
    }

    top_bar = top_bar
        .push(with_tooltip(
            button(icon(
                if app.stream_expanded {
                    IconKind::Collapse
                } else {
                    IconKind::Expand
                },
                16.0,
            ))
            .padding([7, 10])
            .style(pill_tonal_button)
            .on_press(Message::ToggleStreamExpanded),
            if app.stream_expanded {
                app.t("stream-collapse")
            } else {
                app.t("stream-expand")
            },
            Position::Bottom,
        ))
        .push(with_tooltip(
            button(icon(IconKind::Fullscreen, 16.0))
                .padding([7, 10])
                .style(pill_primary_button)
                .on_press(Message::ToggleStreamFullscreen),
            app.t("stream-fullscreen"),
            Position::Bottom,
        ))
        .push(with_tooltip(
            button(icon(IconKind::Close, 16.0))
                .padding([7, 10])
                .style(pill_danger_button)
                .on_press(close_msg),
            close_tip,
            Position::Bottom,
        ));

    let video_area: Element<'_, Message> = if let Some(ref frame) = app.active_stream_frame {
        container(crate::ui::video_shader::video_view(
            Arc::clone(frame),
            Color::from_rgb(0.05, 0.05, 0.07),
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(4)
        .style(video_canvas_style)
        .into()
    } else {
        container(
            text(app.t("stream-starting"))
                .size(13)
                .color(M3_ON_SURFACE_VARIANT),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(video_canvas_style)
        .into()
    };

    let height = if app.stream_expanded {
        Length::Fill
    } else {
        Length::Fixed(340.0)
    };

    container(column![top_bar, video_area].spacing(10))
        .width(Length::Fill)
        .height(height)
        .padding(12)
        .style(canvas_panel_style)
        .into()
}

pub fn view_stream_fullscreen(app: &SquadApp) -> Element<'_, Message> {
    let is_preview = app.local_stream_preview && app.watched_peer_id.is_none();
    if app.watched_peer_id.is_none() && !is_preview {
        return container(text("")).into();
    }

    let (pill_label, has_audio, close_msg) = if is_preview {
        (
            app.t("stream-preview-badge"),
            false,
            Message::ToggleLocalStreamPreview,
        )
    } else {
        let Some(watched_id) = app.watched_peer_id else {
            return container(text("")).into();
        };
        let watched_peer = app.peers.iter().find(|p| p.peer_id == watched_id);
        let fallback_streamer = app.t("stream-streamer-fallback");
        let streamer_name = watched_peer
            .map(|p| p.nickname.as_str())
            .unwrap_or(&fallback_streamer);
        let audio_flag = watched_peer
            .and_then(|p| p.stream_info.as_ref())
            .is_some_and(|info| info.has_audio);
        (
            format!("{} • {streamer_name}", app.t("room-live-badge")),
            audio_flag,
            Message::StopWatchingStream,
        )
    };

    let video_bg: Element<'_, Message> = if let Some(ref frame) = app.active_stream_frame {
        container(crate::ui::video_shader::video_view(
            Arc::clone(frame),
            Color::BLACK,
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_t: &Theme| container::Style {
            background: Some(Background::Color(Color::BLACK)),
            ..Default::default()
        })
        .into()
    } else {
        container(
            text(app.t("stream-starting"))
                .size(14)
                .color(M3_ON_SURFACE_VARIANT),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|_t: &Theme| container::Style {
            background: Some(Background::Color(Color::BLACK)),
            ..Default::default()
        })
        .into()
    };

    let mut controls_row = row![container(text(pill_label).size(11).color(M3_ON_PRIMARY))
        .padding([5, 10])
        .style(live_pill_style),]
    .spacing(8)
    .align_y(Vertical::Center);

    if has_audio {
        controls_row = controls_row.push(stream_volume_control(app));
    }

    let close_tip = if is_preview {
        app.t("stream-close-preview")
    } else {
        app.t("stream-stop-watching")
    };
    controls_row = controls_row
        .push(with_tooltip(
            button(icon(IconKind::FullscreenExit, 16.0))
                .padding([7, 10])
                .style(pill_tonal_button)
                .on_press(Message::ExitStreamFullscreen),
            app.t("stream-exit-fullscreen"),
            Position::Bottom,
        ))
        .push(with_tooltip(
            button(icon(IconKind::Close, 16.0))
                .padding([7, 10])
                .style(pill_danger_button)
                .on_press(close_msg),
            close_tip,
            Position::Bottom,
        ));

    let floating_controls =
        container(controls_row)
            .padding(10)
            .style(|_t: &Theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.08, 0.09, 0.12, 0.72))),
                border: Border {
                    color: M3_OUTLINE_VARIANT,
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..Default::default()
            });

    let top_right = container(floating_controls)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(16)
        .align_x(Horizontal::Right)
        .align_y(Vertical::Top);

    stack![video_bg, top_right].into()
}
