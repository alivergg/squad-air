use crate::config::{
    matching_rendezvous_preset, CUSTOM_RENDEZVOUS_OPTION, DEFAULT_RENDEZVOUS_SERVER,
    RENDEZVOUS_SERVER_PRESETS,
};
use crate::crypto_identity::format_friend_code;
use crate::hotkeys::{is_macos_accessibility_trusted, is_macos_input_monitoring_trusted};
use crate::ui::{
    components::{avatar_circle, mic_sensitivity_meter, with_tooltip},
    context_menu::context_text_input,
    icons::{icon, icon_check_animated, IconKind},
    theme::{
        canvas_panel_style, copy_flash_button_style, m3_menu_style, m3_pick_list_style,
        m3_slider_style, m3_text_input_style, pill_chip_button, pill_danger_button,
        pill_primary_button, pill_tonal_button, surface_card_style, M3_ON_SURFACE,
        M3_ON_SURFACE_VARIANT, M3_PRIMARY, M3_SUCCESS, M3_WARNING,
    },
    HotkeySlot, Message, SquadApp, SYSTEM_DEFAULT_DEVICE,
};
use iced::{
    alignment::Vertical,
    widget::{
        button, column, container, horizontal_space, pick_list, row, scrollable, slider, text,
        text_input, tooltip::Position,
    },
    Element, Length,
};
use squad_dsp::{JitterProfile, NoiseSuppressionMode};
use std::time::Instant;

pub fn view_settings(app: &SquadApp) -> Element<'_, Message> {
    let top_bar = row![
        column![
            text(app.t("common-settings")).size(22).color(M3_PRIMARY),
            text(app.t("settings-subtitle"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
        ]
        .spacing(2),
        horizontal_space(),
        button(text(app.t("settings-save-close")).size(13))
            .padding([10, 20])
            .style(pill_primary_button)
            .on_press(Message::CloseSettings),
    ]
    .align_y(Vertical::Center);

    let avatar_preview = avatar_circle(
        app.avatars.handle_for(&app.config.client_uuid()),
        72.0,
        false,
    );

    let mut server_options: Vec<String> = RENDEZVOUS_SERVER_PRESETS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    server_options.push(CUSTOM_RENDEZVOUS_OPTION.to_string());
    let selected_server = if app.rendezvous_custom_mode {
        Some(CUSTOM_RENDEZVOUS_OPTION.to_string())
    } else {
        Some(
            matching_rendezvous_preset(&app.config.rendezvous_server)
                .unwrap_or(DEFAULT_RENDEZVOUS_SERVER)
                .to_string(),
        )
    };

    let mut voice_server_col = column![
        text(app.t("settings-voice-server"))
            .size(12)
            .color(M3_ON_SURFACE_VARIANT),
        pick_list(
            server_options,
            selected_server,
            Message::RendezvousPresetSelected
        )
        .width(Length::Fill)
        .padding(10)
        .style(m3_pick_list_style)
        .menu_style(m3_menu_style),
    ]
    .width(Length::FillPortion(1))
    .spacing(6);

    if app.rendezvous_custom_mode {
        voice_server_col = voice_server_col.push(context_text_input(
            text_input(
                "Custom server (host or host:port)",
                &app.config.custom_rendezvous_server,
            )
            .on_input(Message::RendezvousServerChanged)
            .padding(10)
            .size(14)
            .style(m3_text_input_style),
            false,
            app.config.custom_rendezvous_server.is_empty(),
            app.context_menu_labels(),
        ));
    }

    let language_options = app.i18n.language_options();
    let selected_language = Some(app.i18n.selected_language_option());
    let language_section = container(
        row![
            row![
                icon(IconKind::Language, 18.0),
                column![
                    text(app.t("settings-language-title")).size(15),
                    text(app.t("settings-language-label"))
                        .size(11)
                        .color(M3_ON_SURFACE_VARIANT),
                ]
                .spacing(2),
            ]
            .spacing(10)
            .align_y(Vertical::Center)
            .width(Length::FillPortion(1)),
            pick_list(
                language_options,
                selected_language,
                Message::LanguageSelected
            )
            .width(Length::FillPortion(1))
            .padding(10)
            .style(m3_pick_list_style)
            .menu_style(m3_menu_style),
        ]
        .spacing(16)
        .align_y(Vertical::Center),
    )
    .width(Length::Fill)
    .padding(20)
    .style(surface_card_style);

    let my_friend_code = format_friend_code(&app.config.identity_pub_key(), &app.config.nickname);
    let my_friend_preview = if my_friend_code.chars().count() > 42 {
        let prefix: String = my_friend_code.chars().take(39).collect();
        format!("{prefix}...")
    } else {
        my_friend_code
    };
    let friend_id_progress = app.copy_flash.friend_id_progress_at(Instant::now());
    let (copy_id_icon, copy_id_tip): (Element<'_, Message>, String) = match friend_id_progress {
        Some(p) => (
            icon_check_animated(15.0, p.check_draw, p.pop_pulse),
            app.t("common-copied"),
        ),
        None => (
            icon(IconKind::ContentCopy, 15.0),
            app.t("friends-copy-my-id"),
        ),
    };

    let friend_id_card = container(
        row![
            column![
                text(app.t("friends-my-id-title"))
                    .size(12)
                    .color(M3_ON_SURFACE),
                text(my_friend_preview)
                    .size(11)
                    .color(M3_ON_SURFACE_VARIANT),
            ]
            .spacing(2)
            .width(Length::Fill),
            with_tooltip(
                button(
                    row![
                        copy_id_icon,
                        text(if friend_id_progress.is_some() {
                            app.t("common-copied-short")
                        } else {
                            app.t("common-copy-id")
                        })
                        .size(12)
                    ]
                    .spacing(6)
                    .align_y(Vertical::Center),
                )
                .padding([7, 12])
                .style(copy_flash_button_style(
                    pill_tonal_button,
                    friend_id_progress,
                ))
                .on_press(Message::CopyMyFriendId),
                copy_id_tip,
                Position::Top,
            ),
            with_tooltip(
                button(
                    row![
                        icon(IconKind::QrCode2, 15.0),
                        text(app.t("common-qr")).size(12)
                    ]
                    .spacing(5)
                    .align_y(Vertical::Center),
                )
                .padding([7, 12])
                .style(pill_tonal_button)
                .on_press(Message::OpenFriendQrModal),
                app.t("friends-show-qr"),
                Position::Top,
            ),
        ]
        .spacing(8)
        .align_y(Vertical::Center),
    )
    .padding(12)
    .width(Length::Fill)
    .style(canvas_panel_style);

    let profile_section = container(
        column![
            text(app.t("settings-profile-title")).size(16),
            row![
                avatar_preview,
                column![
                    text(if app.config.custom_avatar_hash.is_some() {
                        app.t("common-enabled")
                    } else {
                        app.t("settings-profile-title")
                    })
                    .size(12)
                    .color(M3_ON_SURFACE_VARIANT),
                    row![
                        button(text(app.t("settings-choose-image")).size(12))
                            .padding([7, 14])
                            .style(pill_primary_button)
                            .on_press(Message::PickAvatarImage),
                        button(text(app.t("settings-reset-avatar")).size(12))
                            .padding([7, 14])
                            .style(pill_tonal_button)
                            .on_press(Message::ResetAvatarIdenticon),
                    ]
                    .spacing(8),
                ]
                .spacing(8),
            ]
            .spacing(16)
            .align_y(Vertical::Center),
            row![
                column![
                    text(app.t("settings-display-name"))
                        .size(12)
                        .color(M3_ON_SURFACE_VARIANT),
                    context_text_input(
                        text_input(&app.t("settings-display-name-ph"), &app.config.nickname)
                            .on_input(Message::NicknameChanged)
                            .padding(10)
                            .size(14)
                            .style(m3_text_input_style),
                        false,
                        app.config.nickname.is_empty(),
                        app.context_menu_labels(),
                    ),
                ]
                .width(Length::FillPortion(1))
                .spacing(6),
                voice_server_col,
            ]
            .spacing(16),
            friend_id_card,
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(20)
    .style(surface_card_style);

    let mut input_options = Vec::with_capacity(app.input_devices.len() + 1);
    input_options.push(SYSTEM_DEFAULT_DEVICE.to_string());
    input_options.extend(app.input_devices.iter().cloned());
    let selected_input = Some(
        app.config
            .input_device
            .clone()
            .unwrap_or_else(|| SYSTEM_DEFAULT_DEVICE.to_string()),
    );

    let mut output_options = Vec::with_capacity(app.output_devices.len() + 1);
    output_options.push(SYSTEM_DEFAULT_DEVICE.to_string());
    output_options.extend(app.output_devices.iter().cloned());
    let selected_output = Some(
        app.config
            .output_device
            .clone()
            .unwrap_or_else(|| SYSTEM_DEFAULT_DEVICE.to_string()),
    );

    let devices_section = container(
        column![
            row![
                text(app.t("settings-audio-devices")).size(16),
                horizontal_space(),
                with_tooltip(
                    button(icon(IconKind::Refresh, 16.0))
                        .padding([6, 9])
                        .style(pill_tonal_button)
                        .on_press(Message::RefreshAudioDevices),
                    app.t("settings-refresh-devices-tip"),
                    Position::Left,
                ),
            ]
            .align_y(Vertical::Center),
            row![
                column![
                    text(app.t("settings-input-device"))
                        .size(12)
                        .color(M3_ON_SURFACE_VARIANT),
                    pick_list(input_options, selected_input, Message::InputDeviceSelected)
                        .width(Length::Fill)
                        .padding(10)
                        .style(m3_pick_list_style)
                        .menu_style(m3_menu_style),
                ]
                .width(Length::FillPortion(1))
                .spacing(6),
                column![
                    text(app.t("settings-output-device"))
                        .size(12)
                        .color(M3_ON_SURFACE_VARIANT),
                    pick_list(
                        output_options,
                        selected_output,
                        Message::OutputDeviceSelected
                    )
                    .width(Length::Fill)
                    .padding(10)
                    .style(m3_pick_list_style)
                    .menu_style(m3_menu_style),
                ]
                .width(Length::FillPortion(1))
                .spacing(6),
            ]
            .spacing(16),
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(20)
    .style(surface_card_style);

    let ns_mode = app.config.ns_mode;
    let aec_on = app.config.aec_enabled;
    let df3_badge = if app.audio.is_df3_available() {
        "Enhanced"
    } else {
        "Enhanced (Auto)"
    };

    let cue_vol = app.config.cue_volume.clamp(0.0, 2.0);
    let cue_pct = (cue_vol * 100.0).round() as u32;
    let cue_label = if cue_pct == 0 {
        app.t("common-muted")
    } else {
        format!("{cue_pct}%")
    };

    let dsp_section = container(
        column![
            text(app.t("settings-audio-proc")).size(16),
            row![
                text(app.t("settings-aec"))
                    .size(14)
                    .width(Length::Fixed(330.0)),
                button(text(app.t("common-off")).size(13))
                    .padding([8, 18])
                    .style(pill_chip_button(!aec_on))
                    .on_press(Message::SetAecEnabled(false)),
                button(text(app.t("settings-aec-on")).size(13))
                    .padding([8, 18])
                    .style(pill_chip_button(aec_on))
                    .on_press(Message::SetAecEnabled(true)),
            ]
            .spacing(10)
            .align_y(Vertical::Center),
            row![
                text(app.t("settings-ns"))
                    .size(14)
                    .width(Length::Fixed(330.0)),
                button(text(app.t("common-off")).size(13))
                    .padding([8, 16])
                    .style(pill_chip_button(ns_mode == NoiseSuppressionMode::Off))
                    .on_press(Message::SetNsMode(NoiseSuppressionMode::Off)),
                button(text(app.t("settings-ns-standard")).size(13))
                    .padding([8, 16])
                    .style(pill_chip_button(ns_mode == NoiseSuppressionMode::Rnnoise))
                    .on_press(Message::SetNsMode(NoiseSuppressionMode::Rnnoise)),
                button(text(df3_badge).size(13))
                    .padding([8, 16])
                    .style(pill_chip_button(
                        ns_mode == NoiseSuppressionMode::DeepFilterNet3
                    ))
                    .on_press(Message::SetNsMode(NoiseSuppressionMode::DeepFilterNet3)),
            ]
            .spacing(10)
            .align_y(Vertical::Center),
            row![
                text(app.t("settings-mic-gain"))
                    .size(14)
                    .width(Length::Fixed(330.0)),
                slider(0.2..=2.5, app.config.input_gain, Message::InputGainChanged)
                    .step(0.05_f32)
                    .style(m3_slider_style),
                text(format!("{:.0}%", app.config.input_gain * 100.0))
                    .size(13)
                    .width(Length::Fixed(52.0)),
            ]
            .spacing(12)
            .align_y(Vertical::Center),
            row![
                text(app.t("settings-mic-sens"))
                    .size(14)
                    .width(Length::Fixed(330.0)),
                slider(
                    -60.0..=0.0,
                    app.config.vad_threshold_db,
                    Message::VadThresholdChanged
                )
                .step(1.0_f32)
                .style(m3_slider_style),
                text(format!("{:.0} dB", app.config.vad_threshold_db))
                    .size(13)
                    .width(Length::Fixed(52.0)),
            ]
            .spacing(12)
            .align_y(Vertical::Center),
            row![
                text(app.t("settings-live-input"))
                    .size(12)
                    .color(M3_ON_SURFACE_VARIANT)
                    .width(Length::Fixed(330.0)),
                mic_sensitivity_meter(
                    app.audio.local_mic_level_db(),
                    app.config.vad_threshold_db,
                    &app.i18n,
                ),
                button(
                    text(if app.audio.is_mic_loopback() {
                        app.t("settings-stop-mic-test")
                    } else {
                        app.t("settings-hear-yourself")
                    })
                    .size(12)
                )
                .padding([7, 14])
                .style(if app.audio.is_mic_loopback() {
                    pill_danger_button
                } else {
                    pill_tonal_button
                })
                .on_press(Message::ToggleMicLoopback),
            ]
            .spacing(12)
            .align_y(Vertical::Center),
            row![
                text(app.t("settings-sys-sounds"))
                    .size(14)
                    .width(Length::Fixed(330.0)),
                slider(0.0..=2.0, cue_vol, Message::CueVolumeChanged)
                    .step(0.05_f32)
                    .on_release(Message::CueVolumeReleased)
                    .style(m3_slider_style),
                text(cue_label).size(13).width(Length::Fixed(52.0)),
                button(text(app.t("settings-test")).size(12))
                    .padding([7, 14])
                    .style(pill_tonal_button)
                    .on_press_maybe((cue_pct > 0).then_some(Message::TestCueSound)),
            ]
            .spacing(12)
            .align_y(Vertical::Center),
            row![
                text(app.t("settings-jitter"))
                    .size(14)
                    .width(Length::Fixed(330.0)),
                row(JitterProfile::ALL.into_iter().map(|profile| {
                    let active = app.config.jitter_profile == profile;
                    let short_label = match profile {
                        JitterProfile::LanUltraLow => app.t("settings-jitter-lan"),
                        JitterProfile::LowLatency => app.t("settings-jitter-low"),
                        JitterProfile::Balanced => app.t("settings-jitter-balanced"),
                        JitterProfile::StableWifi => app.t("settings-jitter-wifi"),
                    };
                    button(text(short_label).size(12))
                        .padding([8, 12])
                        .style(pill_chip_button(active))
                        .on_press(Message::SetJitterProfile(profile))
                        .into()
                }))
                .spacing(8),
            ]
            .spacing(10)
            .align_y(Vertical::Center),
            row![
                text(app.t("settings-bitrate"))
                    .size(14)
                    .width(Length::Fixed(330.0)),
                row([
                    (24_000, "24 kbps"),
                    (40_000, "40 kbps"),
                    (64_000, "64 kbps"),
                    (96_000, "96 kbps"),
                ]
                .into_iter()
                .map(|(bps, label)| {
                    button(text(label).size(12))
                        .padding([8, 12])
                        .style(pill_chip_button(app.config.opus_bitrate_bps == bps))
                        .on_press(Message::SetOpusBitrate(bps))
                        .into()
                }))
                .spacing(8),
            ]
            .spacing(10)
            .align_y(Vertical::Center),
        ]
        .spacing(14),
    )
    .width(Length::Fill)
    .padding(20)
    .style(surface_card_style);

    let hotkey_ptm_label = app.t("settings-hotkey-ptm");
    let hotkey_ptt_label = app.t("settings-hotkey-ptt");
    let hotkey_mute_label = app.t("settings-hotkey-mute");
    let hotkey_deafen_label = app.t("settings-hotkey-deafen");
    let cancel_label = app.t("common-cancel");

    let mut hotkey_col = column![
        text(app.t("settings-hotkeys-title")).size(16),
        text(app.t("settings-hotkeys-sub"))
            .size(12)
            .color(M3_ON_SURFACE_VARIANT),
        row![
            hotkey_recorder_slot(
                hotkey_ptm_label,
                &app.config.hotkey_ptm,
                HotkeySlot::Ptm,
                app.recording_hotkey,
                cancel_label.clone(),
            ),
            hotkey_recorder_slot(
                hotkey_ptt_label,
                &app.config.hotkey_ptt,
                HotkeySlot::Ptt,
                app.recording_hotkey,
                cancel_label.clone(),
            ),
        ]
        .spacing(14),
        row![
            hotkey_recorder_slot(
                hotkey_mute_label,
                &app.config.hotkey_toggle_mute,
                HotkeySlot::ToggleMute,
                app.recording_hotkey,
                cancel_label.clone(),
            ),
            hotkey_recorder_slot(
                hotkey_deafen_label,
                &app.config.hotkey_deafen,
                HotkeySlot::Deafen,
                app.recording_hotkey,
                cancel_label,
            ),
        ]
        .spacing(14),
    ]
    .spacing(12);

    if cfg!(target_os = "macos") {
        let ax_ok = is_macos_accessibility_trusted();
        let im_ok = is_macos_input_monitoring_trusted();
        let perm_text = format!(
            "macOS Permissions — Accessibility: {} • Input Monitoring: {}",
            if ax_ok { "Granted" } else { "Required" },
            if im_ok { "Granted" } else { "Required" }
        );
        let perm_color = if ax_ok && im_ok {
            M3_SUCCESS
        } else {
            M3_WARNING
        };

        hotkey_col = hotkey_col.push(
            row![
                text(perm_text).size(12).color(perm_color),
                horizontal_space(),
                button(text(app.t("settings-macos-perms-btn")).size(12))
                    .padding([7, 14])
                    .style(pill_tonal_button)
                    .on_press(Message::RequestMacosPermissions),
            ]
            .align_y(Vertical::Center),
        );
        if !ax_ok || !im_ok {
            hotkey_col = hotkey_col.push(
                text(app.t("settings-macos-perms-hint"))
                    .size(11)
                    .color(M3_ON_SURFACE_VARIANT),
            );
        }
    }

    let hotkeys_section = container(hotkey_col)
        .width(Length::Fill)
        .padding(20)
        .style(surface_card_style);

    let min_to_tray = app.config.minimize_to_tray;
    let current_ver = crate::current_app_version();
    #[cfg(not(feature = "managed_updates"))]
    let update_subtitle = if let Some(ref info) = app.available_update {
        app.tf(
            "settings-update-available-sub",
            &[
                (
                    "version",
                    fluent_bundle::FluentValue::from(info.tag_name.as_str()),
                ),
                (
                    "asset",
                    fluent_bundle::FluentValue::from(info.asset_name.as_str()),
                ),
            ],
        )
    } else if let Some(ref status) = app.update_status_text {
        status.clone()
    } else {
        "Checks GitHub Releases on startup and verifies SHA-256 checksums".to_string()
    };
    #[cfg(feature = "ms_store")]
    let update_subtitle = app.t("settings-ms-store-sub");
    #[cfg(all(feature = "managed_updates", not(feature = "ms_store")))]
    let update_subtitle = app.t("settings-pkg-managed-sub");

    #[cfg(not(feature = "managed_updates"))]
    let mut app_actions = row![button(text(app.t("settings-check-updates")).size(12))
        .padding([6, 12])
        .style(pill_tonal_button)
        .on_press(Message::CheckForUpdatesManual),]
    .spacing(8);
    #[cfg(not(feature = "managed_updates"))]
    if let Some(ref info) = app.available_update {
        app_actions = app_actions.push(
            button(
                text(app.tf(
                    "settings-update-to",
                    &[(
                        "version",
                        fluent_bundle::FluentValue::from(info.tag_name.as_str()),
                    )],
                ))
                .size(12),
            )
            .padding([6, 12])
            .style(pill_primary_button)
            .on_press(Message::OpenUpdateModal),
        );
    }
    #[cfg(feature = "ms_store")]
    let app_actions = row![text(app.t("settings-ms-store"))
        .size(12)
        .color(M3_ON_SURFACE_VARIANT)];
    #[cfg(all(feature = "managed_updates", not(feature = "ms_store")))]
    let app_actions = row![text(app.t("settings-pkg-managed"))
        .size(12)
        .color(M3_ON_SURFACE_VARIANT)];

    let behavior_section = container(
        column![
            text(app.t("settings-behavior-title"))
                .size(16)
                .color(M3_PRIMARY),
            row![
                column![
                    text(app.t("settings-tray-minimize")).size(13),
                    text(app.t("settings-tray-sub"))
                        .size(11)
                        .color(M3_ON_SURFACE_VARIANT),
                ]
                .spacing(2),
                horizontal_space(),
                row![
                    button(text(app.t("common-off")).size(12))
                        .padding([6, 12])
                        .style(pill_chip_button(!min_to_tray))
                        .on_press(Message::SetMinimizeToTray(false)),
                    button(text(app.t("common-on")).size(12))
                        .padding([6, 12])
                        .style(pill_chip_button(min_to_tray))
                        .on_press(Message::SetMinimizeToTray(true)),
                ]
                .spacing(6),
            ]
            .align_y(Vertical::Center),
            row![
                column![
                    text(app.tf(
                        "settings-app-version",
                        &[("version", fluent_bundle::FluentValue::from(current_ver))],
                    ))
                    .size(13),
                    text(update_subtitle).size(11).color(M3_ON_SURFACE_VARIANT),
                ]
                .spacing(2),
                horizontal_space(),
                app_actions,
            ]
            .align_y(Vertical::Center),
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(20)
    .style(surface_card_style);

    let ov_enabled = app.config.overlay_enabled;
    let ov_speaking_only = app.config.overlay_speaking_only;
    let ov_opacity = app.config.overlay_opacity.clamp(0.30, 1.0);
    let ov_pct = (ov_opacity * 100.0).round() as u32;
    let overlay_section = container(
        column![
            text(app.t("settings-overlay-title"))
                .size(16)
                .color(M3_PRIMARY),
            row![
                column![
                    text(app.t("settings-overlay-hud")).size(13),
                    text(app.t("settings-overlay-hud-sub"))
                        .size(11)
                        .color(M3_ON_SURFACE_VARIANT),
                ]
                .spacing(2),
                horizontal_space(),
                row![
                    button(text(app.t("common-disabled")).size(12))
                        .padding([6, 12])
                        .style(pill_chip_button(!ov_enabled))
                        .on_press(Message::SetOverlayEnabled(false)),
                    button(text(app.t("common-enabled")).size(12))
                        .padding([6, 12])
                        .style(pill_chip_button(ov_enabled))
                        .on_press(Message::SetOverlayEnabled(true)),
                ]
                .spacing(6),
            ]
            .align_y(Vertical::Center),
            row![
                column![
                    text(app.t("settings-overlay-mode")).size(13),
                    text(app.t("settings-overlay-mode-sub"))
                        .size(11)
                        .color(M3_ON_SURFACE_VARIANT),
                ]
                .spacing(2),
                horizontal_space(),
                row![
                    button(text(app.t("settings-overlay-all")).size(12))
                        .padding([6, 12])
                        .style(pill_chip_button(!ov_speaking_only))
                        .on_press(Message::SetOverlaySpeakingOnly(false)),
                    button(text(app.t("settings-overlay-speaking")).size(12))
                        .padding([6, 12])
                        .style(pill_chip_button(ov_speaking_only))
                        .on_press(Message::SetOverlaySpeakingOnly(true)),
                ]
                .spacing(6),
            ]
            .align_y(Vertical::Center),
            row![
                text(app.tf(
                    "settings-overlay-opacity",
                    &[("pct", fluent_bundle::FluentValue::from(ov_pct))],
                ))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT)
                .width(Length::Fixed(155.0)),
                slider(0.30..=1.00, ov_opacity, Message::OverlayOpacityChanged)
                    .step(0.02_f32)
                    .width(Length::Fill)
                    .style(m3_slider_style),
            ]
            .spacing(12)
            .align_y(Vertical::Center),
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(20)
    .style(surface_card_style);

    column![
        top_bar,
        scrollable(
            column![
                profile_section,
                language_section,
                devices_section,
                dsp_section,
                hotkeys_section,
                overlay_section,
                behavior_section,
            ]
            .spacing(16)
        )
        .height(Length::Fill),
    ]
    .spacing(16)
    .padding(24)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn hotkey_recorder_slot<'a>(
    label: String,
    binding: &'a str,
    slot: HotkeySlot,
    active_recording: Option<HotkeySlot>,
    cancel_label: String,
) -> Element<'a, Message> {
    let is_recording = active_recording == Some(slot);
    let display_txt = if is_recording {
        "..."
    } else if binding.trim().is_empty() {
        "—"
    } else {
        binding
    };

    let record_btn = button(text(display_txt).size(13))
        .width(Length::Fill)
        .padding([10, 14])
        .style(if is_recording {
            pill_primary_button
        } else {
            pill_tonal_button
        })
        .on_press(Message::StartRecordingHotkey(slot));

    let clear_btn: Element<'a, Message> = if is_recording {
        button(text(cancel_label).size(12))
            .padding([10, 12])
            .style(pill_tonal_button)
            .on_press(Message::CancelRecordingHotkey)
            .into()
    } else {
        with_tooltip(
            button(icon(IconKind::Close, 15.0))
                .padding([10, 11])
                .style(pill_tonal_button)
                .on_press(Message::ClearHotkey(slot)),
            "×",
            Position::Top,
        )
    };

    column![
        text(label).size(12).color(M3_ON_SURFACE_VARIANT),
        row![record_btn, clear_btn]
            .spacing(6)
            .align_y(Vertical::Center),
    ]
    .width(Length::FillPortion(1))
    .spacing(6)
    .into()
}
