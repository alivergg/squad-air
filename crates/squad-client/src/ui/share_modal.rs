use crate::ui::{
    components::with_tooltip,
    icons::{icon, IconKind},
    theme::{
        pill_chip_button, pill_primary_button, pill_tonal_button, M3_ON_PRIMARY_CONTAINER,
        M3_ON_SURFACE, M3_ON_SURFACE_VARIANT, M3_OUTLINE, M3_OUTLINE_VARIANT, M3_PRIMARY,
        M3_PRIMARY_CONTAINER, M3_SURFACE_CONTAINER, M3_SURFACE_HIGH, M3_SURFACE_HIGHEST,
    },
    Message, SquadApp,
};
use iced::{
    alignment::Vertical,
    widget::{
        button, column, container, horizontal_space, row, scrollable, text, tooltip::Position,
    },
    Background, Border, Color, Element, Length, Shadow, Theme, Vector,
};
use squad_video::{
    compute_auto_bitrate_bps, CaptureTarget, StreamBitrateMode, StreamFps, StreamResolution,
    VideoCodec, STREAM_BITRATE_PRESETS_BPS,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareSourceTab {
    Monitors,
    Windows,
}

fn backdrop_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.68))),
        ..Default::default()
    }
}

fn modal_card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(M3_SURFACE_CONTAINER)),
        text_color: Some(M3_ON_SURFACE),
        border: Border {
            color: M3_OUTLINE,
            width: 1.0,
            radius: 24.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.6),
            offset: Vector::new(0.0, 12.0),
            blur_radius: 32.0,
        },
    }
}

fn target_row_button_style(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let (bg, border_color) = if selected {
            (M3_PRIMARY_CONTAINER, M3_PRIMARY)
        } else {
            let hover_bg = match status {
                button::Status::Hovered | button::Status::Pressed => M3_SURFACE_HIGHEST,
                _ => M3_SURFACE_HIGH,
            };
            (hover_bg, M3_OUTLINE_VARIANT)
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: M3_ON_SURFACE,
            border: Border {
                color: border_color,
                width: if selected { 1.5 } else { 1.0 },
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn view_share_modal(app: &SquadApp) -> Element<'_, Message> {
    let header = row![
        column![
            text(app.t("share-title")).size(18).color(M3_ON_SURFACE),
            text(app.t("share-sub"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
        ]
        .spacing(2),
        horizontal_space(),
    ]
    .spacing(12)
    .align_y(Vertical::Center);

    let tabs = row![
        button(text(app.t("share-tab-screens")).size(12))
            .padding([8, 12])
            .style(pill_chip_button(app.share_tab == ShareSourceTab::Monitors))
            .on_press(Message::SelectShareTab(ShareSourceTab::Monitors)),
        button(text(app.t("share-tab-windows")).size(12))
            .padding([8, 12])
            .style(pill_chip_button(app.share_tab == ShareSourceTab::Windows))
            .on_press(Message::SelectShareTab(ShareSourceTab::Windows)),
        horizontal_space(),
        with_tooltip(
            button(icon(IconKind::Refresh, 16.0))
                .padding([8, 10])
                .style(pill_tonal_button)
                .on_press(Message::RefreshCaptureTargets),
            app.t("share-refresh-tip"),
            Position::Left,
        ),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    let mut list_col = column![].spacing(6);
    let mut visible_count = 0usize;

    for (idx, target) in app.capture_targets.iter().enumerate() {
        let matches_tab = match app.share_tab {
            ShareSourceTab::Monitors => target.is_monitor(),
            ShareSourceTab::Windows => !target.is_monitor(),
        };
        if !matches_tab {
            continue;
        }
        visible_count += 1;
        let is_selected = app.selected_capture_target_idx == idx;

        let (label, sublabel) = match target {
            CaptureTarget::Monitor {
                name,
                width,
                height,
                is_primary,
                ..
            } => (
                name.clone(),
                if *is_primary {
                    app.tf(
                        "share-primary-display",
                        &[
                            ("w", fluent_bundle::FluentValue::from(*width)),
                            ("h", fluent_bundle::FluentValue::from(*height)),
                        ],
                    )
                } else {
                    app.tf(
                        "share-display",
                        &[
                            ("w", fluent_bundle::FluentValue::from(*width)),
                            ("h", fluent_bundle::FluentValue::from(*height)),
                        ],
                    )
                },
            ),
            CaptureTarget::Window {
                title,
                app_name,
                width,
                height,
                ..
            } => (title.clone(), format!("{app_name} • {width}x{height}")),
        };

        let item_btn = button(
            row![
                column![
                    text(label).size(13).color(M3_ON_SURFACE),
                    text(sublabel).size(11).color(M3_ON_SURFACE_VARIANT),
                ]
                .spacing(2),
                horizontal_space(),
                text(if is_selected {
                    app.t("share-selected")
                } else {
                    app.t("share-select")
                })
                .size(11)
                .color(if is_selected {
                    M3_ON_PRIMARY_CONTAINER
                } else {
                    M3_ON_SURFACE_VARIANT
                }),
            ]
            .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .padding([10, 12])
        .style(target_row_button_style(is_selected))
        .on_press(Message::SelectCaptureTarget(idx));

        list_col = list_col.push(item_btn);
    }

    if visible_count == 0 {
        list_col = list_col.push(
            container(
                text(app.t("share-empty"))
                    .size(12)
                    .color(M3_ON_SURFACE_VARIANT),
            )
            .padding(14),
        );
    }

    let source_list = container(scrollable(list_col).height(Length::Fixed(200.0)))
        .width(Length::Fill)
        .padding(8)
        .style(|_t: &Theme| container::Style {
            background: Some(Background::Color(iced::Color::from_rgb(
                0x17 as f32 / 255.0,
                0x18 as f32 / 255.0,
                0x1C as f32 / 255.0,
            ))),
            border: Border {
                color: M3_OUTLINE_VARIANT,
                width: 1.0,
                radius: 12.0.into(),
            },
            ..Default::default()
        });

    let resolution_row = row![
        text(app.t("share-resolution"))
            .size(12)
            .color(M3_ON_SURFACE_VARIANT)
            .width(Length::Fixed(120.0)),
        button(text("720p").size(12))
            .padding([7, 12])
            .style(pill_chip_button(
                app.share_resolution == StreamResolution::R720p
            ))
            .on_press(Message::SetShareResolution(StreamResolution::R720p)),
        button(text("1080p").size(12))
            .padding([7, 12])
            .style(pill_chip_button(
                app.share_resolution == StreamResolution::R1080p
            ))
            .on_press(Message::SetShareResolution(StreamResolution::R1080p)),
        button(text(app.t("share-native")).size(12))
            .padding([7, 12])
            .style(pill_chip_button(
                app.share_resolution == StreamResolution::Native
            ))
            .on_press(Message::SetShareResolution(StreamResolution::Native)),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    let (est_w, est_h) = app
        .capture_targets
        .get(app.selected_capture_target_idx)
        .map(|t| {
            let (w, h) = t.native_dimensions();
            app.share_resolution.target_dimensions(w, h)
        })
        .unwrap_or_else(|| app.share_resolution.target_dimensions(1920, 1080));
    let auto_bps = compute_auto_bitrate_bps(est_w, est_h, app.share_fps.as_u8(), app.share_codec);
    let auto_mbps = (auto_bps + 500_000) / 1_000_000;
    let auto_label = app.tf(
        "share-bitrate-auto-hint",
        &[("mbps", fluent_bundle::FluentValue::from(auto_mbps))],
    );

    let fps_row = row![
        text(app.t("share-fps"))
            .size(12)
            .color(M3_ON_SURFACE_VARIANT)
            .width(Length::Fixed(120.0)),
        button(text("30 FPS").size(12))
            .padding([7, 12])
            .style(pill_chip_button(app.share_fps == StreamFps::Fps30))
            .on_press(Message::SetShareFps(StreamFps::Fps30)),
        button(text("60 FPS").size(12))
            .padding([7, 12])
            .style(pill_chip_button(app.share_fps == StreamFps::Fps60))
            .on_press(Message::SetShareFps(StreamFps::Fps60)),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    let mut bitrate_row = row![
        text(app.t("share-bitrate"))
            .size(12)
            .color(M3_ON_SURFACE_VARIANT)
            .width(Length::Fixed(120.0)),
        button(text(auto_label).size(12))
            .padding([7, 10])
            .style(pill_chip_button(
                app.share_bitrate_mode == StreamBitrateMode::Auto
            ))
            .on_press(Message::SetShareBitrate(StreamBitrateMode::Auto)),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    for &bps in STREAM_BITRATE_PRESETS_BPS {
        let mode = StreamBitrateMode::Manual(bps);
        bitrate_row = bitrate_row.push(
            button(text(mode.short_label()).size(12))
                .padding([7, 10])
                .style(pill_chip_button(app.share_bitrate_mode == mode))
                .on_press(Message::SetShareBitrate(mode)),
        );
    }

    let codec_row = row![
        text(app.t("share-codec"))
            .size(12)
            .color(M3_ON_SURFACE_VARIANT)
            .width(Length::Fixed(120.0)),
        button(text(app.t("share-h264")).size(12))
            .padding([7, 12])
            .style(pill_chip_button(app.share_codec == VideoCodec::H264))
            .on_press(Message::SetShareCodec(VideoCodec::H264)),
        button(text(app.t("share-h265")).size(12))
            .padding([7, 12])
            .style(pill_chip_button(app.share_codec == VideoCodec::H265))
            .on_press(Message::SetShareCodec(VideoCodec::H265)),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    let audio_label = if app.share_audio {
        app.t("share-audio-on")
    } else {
        app.t("share-audio-off")
    };
    let audio_row = row![
        text(app.t("share-sound"))
            .size(12)
            .color(M3_ON_SURFACE_VARIANT)
            .width(Length::Fixed(120.0)),
        button(text(audio_label).size(12))
            .padding([7, 12])
            .style(pill_chip_button(app.share_audio))
            .on_press(Message::ToggleShareAudio),
    ]
    .spacing(8)
    .align_y(Vertical::Center);

    let mut go_live_btn = button(text(app.t("share-go-live")).size(13))
        .padding([10, 18])
        .style(pill_primary_button);
    if !app.capture_targets.is_empty() {
        go_live_btn = go_live_btn.on_press(Message::StartScreenShare);
    }

    let footer = row![
        horizontal_space(),
        button(text(app.t("common-cancel")).size(13))
            .padding([10, 16])
            .style(pill_tonal_button)
            .on_press(Message::CloseShareModal),
        go_live_btn,
    ]
    .spacing(10)
    .align_y(Vertical::Center);

    let card = container(
        column![
            header,
            tabs,
            source_list,
            resolution_row,
            fps_row,
            bitrate_row,
            codec_row,
            audio_row,
            footer
        ]
        .spacing(12),
    )
    .width(Length::Fixed(660.0))
    .padding(22)
    .style(modal_card_style);

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(backdrop_style)
        .into()
}
