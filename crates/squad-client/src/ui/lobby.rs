use crate::ui::{
    components::{avatar_circle, with_tooltip},
    context_menu::context_text_input,
    icons::{icon, icon_check_animated, IconKind},
    theme::{
        canvas_panel_style, channel_nav_button, copy_flash_button_style, m3_text_input_style,
        pill_danger_button, pill_primary_button, pill_success_button, pill_tonal_button,
        sidebar_panel_style, surface_card_style, M3_ERROR, M3_ON_SURFACE, M3_ON_SURFACE_VARIANT,
        M3_PRIMARY, M3_SUCCESS, M3_WARNING,
    },
    Message, SquadApp,
};
use iced::{
    alignment::{Horizontal, Vertical},
    widget::{
        button, column, container, horizontal_space, row, scrollable, text, text_input,
        tooltip::Position, vertical_space,
    },
    Element, Length,
};
use std::time::Instant;

pub fn view_lobby(app: &SquadApp) -> Element<'_, Message> {
    let mut channel_list = column![].spacing(6).width(Length::Fill);
    if app.config.saved_channels.is_empty() {
        channel_list = channel_list.push(
            text(app.t("lobby-no-saved-channels"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
        );
    } else {
        for ch in &app.config.saved_channels {
            let uri_join = ch.invite_uri.clone();
            let uri_del = ch.invite_uri.clone();
            let room_id: squad_proto::RoomId = squad_proto::InviteLink::parse(&ch.invite_uri)
                .map(|inv| inv.room_id)
                .unwrap_or_else(|_| {
                    let h = blake3::hash(ch.invite_uri.as_bytes());
                    let mut id = [0u8; 16];
                    id.copy_from_slice(&h.as_bytes()[..16]);
                    id
                });
            let row_item = row![
                button(
                    row![
                        avatar_circle(app.avatars.room_handle_for(&room_id), 26.0, false),
                        text(&ch.name).size(13).wrapping(text::Wrapping::None),
                    ]
                    .spacing(8)
                    .align_y(Vertical::Center),
                )
                .width(Length::Fill)
                .padding([7, 10])
                .style(channel_nav_button(false))
                .on_press(Message::JoinSavedChannel(uri_join)),
                with_tooltip(
                    button(icon(IconKind::Delete, 15.0))
                        .padding([8, 9])
                        .style(pill_danger_button)
                        .on_press(Message::RemoveSavedChannel(uri_del)),
                    app.t("lobby-remove-saved-room"),
                    Position::Top,
                ),
            ]
            .spacing(6)
            .align_y(Vertical::Center);
            channel_list = channel_list.push(row_item);
        }
    }

    let user_footer = container(
        row![
            avatar_circle(
                app.avatars.handle_for(&app.config.client_uuid()),
                42.0,
                false
            ),
            column![
                text(&app.config.nickname).size(13),
                text(app.t("common-online")).size(11).color(M3_SUCCESS),
            ]
            .spacing(2)
            .width(Length::Fill),
            with_tooltip(
                button(icon(IconKind::Settings, 18.0))
                    .padding([8, 10])
                    .style(pill_tonal_button)
                    .on_press(Message::OpenSettings),
                app.t("common-settings"),
                Position::Top,
            ),
        ]
        .spacing(10)
        .align_y(Vertical::Center),
    )
    .padding(10)
    .width(Length::Fill)
    .style(canvas_panel_style);

    #[cfg_attr(feature = "managed_updates", allow(unused_mut))]
    let mut sidebar_head = column![
        text("SquadAir").size(20).color(M3_PRIMARY),
        text(app.t("lobby-tagline"))
            .size(11)
            .color(M3_ON_SURFACE_VARIANT),
    ]
    .spacing(2);

    #[cfg(not(feature = "managed_updates"))]
    if let Some(ref info) = app.available_update {
        sidebar_head = sidebar_head.push(
            container(with_tooltip(
                button(
                    row![
                        icon(IconKind::Download, 15.0),
                        text(app.tf(
                            "lobby-update-available",
                            &[(
                                "version",
                                fluent_bundle::FluentValue::from(info.tag_name.as_str())
                            )],
                        ))
                        .size(12),
                    ]
                    .spacing(6)
                    .align_y(Vertical::Center),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(pill_primary_button)
                .on_press(Message::OpenUpdateModal),
                app.tf(
                    "room-update-pill",
                    &[(
                        "version",
                        fluent_bundle::FluentValue::from(info.tag_name.as_str()),
                    )],
                ),
                Position::Right,
            ))
            .padding([8, 0]),
        );
    }

    let sidebar = container(
        column![
            sidebar_head,
            text(app.t("lobby-saved-rooms-heading"))
                .size(11)
                .color(M3_ON_SURFACE_VARIANT),
            scrollable(channel_list).height(Length::Fill),
            user_footer,
        ]
        .spacing(14)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fixed(240.0))
    .height(Length::Fill)
    .padding(14)
    .style(sidebar_panel_style);

    let mut join_code_btn = button(
        row![
            icon(IconKind::Key, 15.0),
            text(if app.short_code_joining {
                app.t("common-connecting")
            } else {
                app.t("lobby-join-code")
            })
            .size(13),
        ]
        .spacing(6)
        .align_y(Vertical::Center),
    )
    .padding([11, 18])
    .style(pill_primary_button);
    if !app.short_code_joining {
        join_code_btn = join_code_btn.on_press(Message::JoinByShortCode);
    }

    let quick_code_card = container(
        column![
            text(app.t("lobby-quick-code-title")).size(18),
            text(app.t("lobby-quick-code-sub"))
                .size(13)
                .color(M3_ON_SURFACE_VARIANT),
            row![
                context_text_input(
                    text_input("482-910", &app.short_code_input)
                        .on_input(Message::ShortCodeInputChanged)
                        .on_submit(Message::JoinByShortCode)
                        .padding(11)
                        .size(14)
                        .style(m3_text_input_style),
                    false,
                    app.short_code_input.is_empty(),
                    app.context_menu_labels(),
                ),
                join_code_btn,
            ]
            .spacing(10)
            .align_y(Vertical::Center),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(20)
    .style(surface_card_style);

    let host_btn_label = if app.lan_room_password_input.trim().is_empty() {
        app.t("lobby-host-lan")
    } else {
        app.t("lobby-host-locked-lan")
    };

    let create_card = container(
        column![
            text(app.t("lobby-start-room-title")).size(18),
            text(app.t("lobby-start-room-sub"))
                .size(13)
                .color(M3_ON_SURFACE_VARIANT),
            vertical_space().height(4),
            button(
                row![
                    icon(IconKind::Add, 16.0),
                    text(app.t("lobby-create-copy-invite")).size(14),
                ]
                .spacing(8)
                .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .padding([12, 20])
            .style(pill_primary_button)
            .on_press(Message::CreateRoom),
            row![
                container(context_text_input(
                    text_input(&app.t("lobby-lan-name-ph"), &app.lan_room_name_input)
                        .on_input(Message::LanRoomNameChanged)
                        .on_submit(Message::HostLanRoom)
                        .width(Length::Fill)
                        .padding(10)
                        .size(13)
                        .style(m3_text_input_style),
                    false,
                    app.lan_room_name_input.is_empty(),
                    app.context_menu_labels(),
                ))
                .width(Length::FillPortion(5)),
                container(context_text_input(
                    text_input(&app.t("lobby-password-ph"), &app.lan_room_password_input)
                        .on_input(Message::LanRoomPasswordChanged)
                        .on_submit(Message::HostLanRoom)
                        .secure(!app.lan_host_password_visible)
                        .width(Length::Fill)
                        .padding(10)
                        .size(13)
                        .style(m3_text_input_style),
                    !app.lan_host_password_visible,
                    app.lan_room_password_input.is_empty(),
                    app.context_menu_labels(),
                ))
                .width(Length::FillPortion(5)),
                with_tooltip(
                    button(icon(
                        if app.lan_host_password_visible {
                            IconKind::VisibilityOff
                        } else {
                            IconKind::Visibility
                        },
                        16.0,
                    ))
                    .padding([10, 11])
                    .style(pill_tonal_button)
                    .on_press(Message::ToggleLanHostPasswordVisible),
                    app.t("lan-pw-title"),
                    Position::Top,
                ),
            ]
            .spacing(8)
            .align_y(Vertical::Center),
            button(text(host_btn_label).size(13).align_x(Horizontal::Center))
                .width(Length::Fill)
                .padding([10, 18])
                .style(pill_tonal_button)
                .on_press(Message::HostLanRoom),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding(22)
    .style(surface_card_style);

    let join_card = container(
        column![
            text(app.t("lobby-join-save-title")).size(18),
            text(app.t("lobby-join-save-sub"))
                .size(13)
                .color(M3_ON_SURFACE_VARIANT),
            row![
                context_text_input(
                    text_input(&app.t("lobby-paste-invite-ph"), &app.invite_input)
                        .on_input(Message::InviteInputChanged)
                        .on_submit(Message::JoinRoomWithInput)
                        .width(Length::Fill)
                        .padding(11)
                        .size(13)
                        .style(m3_text_input_style),
                    false,
                    app.invite_input.is_empty(),
                    app.context_menu_labels(),
                ),
                with_tooltip(
                    button(icon(IconKind::ContentPaste, 16.0))
                        .padding([11, 12])
                        .style(pill_tonal_button)
                        .on_press(Message::PasteInviteFromClipboard),
                    app.t("ctx-paste"),
                    Position::Top,
                ),
                button(text(app.t("lobby-join-now")).size(13))
                    .padding([11, 20])
                    .style(pill_primary_button)
                    .on_press(Message::JoinRoomWithInput),
            ]
            .spacing(10)
            .align_y(Vertical::Center),
            row![
                context_text_input(
                    text_input(&app.t("lobby-room-name-ph"), &app.save_channel_name_input)
                        .on_input(Message::SaveChannelNameChanged)
                        .on_submit(Message::SaveChannelFromInput)
                        .padding(10)
                        .size(13)
                        .style(m3_text_input_style),
                    false,
                    app.save_channel_name_input.is_empty(),
                    app.context_menu_labels(),
                ),
                with_tooltip(
                    button(icon(IconKind::Bookmark, 16.0))
                        .padding([10, 12])
                        .style(pill_tonal_button)
                        .on_press(Message::SaveChannelFromInput),
                    app.t("lobby-save-sidebar-tip"),
                    Position::Top,
                ),
            ]
            .spacing(10)
            .align_y(Vertical::Center),
        ]
        .spacing(12),
    )
    .width(Length::Fill)
    .padding(22)
    .style(surface_card_style);

    let mut lan_list = column![].spacing(8).width(Length::Fill);
    if app.lan_rooms.is_empty() {
        lan_list = lan_list.push(
            text(app.t("lobby-no-lan-rooms"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
        );
    } else {
        for room in &app.lan_rooms {
            let is_locked = room.requires_password();
            let room_clone = room.clone();
            let host_addr = room.host_addr.to_string();
            let subtitle = app.tf(
                "lobby-lan-room-meta",
                &[
                    (
                        "host",
                        fluent_bundle::FluentValue::from(room.host_nickname.as_str()),
                    ),
                    ("count", fluent_bundle::FluentValue::from(room.peer_count)),
                    ("max", fluent_bundle::FluentValue::from(room.max_peers)),
                    ("kind", fluent_bundle::FluentValue::from(host_addr.as_str())),
                ],
            );
            let mut title_row = row![text(&room.room_name).size(14)]
                .spacing(8)
                .align_y(Vertical::Center);
            if is_locked {
                title_row = title_row.push(
                    container(
                        text(app.t("lobby-lan-locked-badge"))
                            .size(10)
                            .color(M3_WARNING),
                    )
                    .padding([2, 7])
                    .style(surface_card_style),
                );
            }
            let join_label = if is_locked {
                app.t("lobby-unlock-join")
            } else {
                app.t("lobby-join-lan")
            };
            let lan_row = container(
                row![
                    avatar_circle(app.avatars.room_handle_for(&room.room_id), 32.0, false),
                    column![
                        title_row,
                        text(subtitle).size(11).color(M3_ON_SURFACE_VARIANT),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    button(text(join_label).size(12))
                        .padding([8, 16])
                        .style(pill_primary_button)
                        .on_press(Message::JoinLanRoom(room_clone)),
                ]
                .spacing(10)
                .align_y(Vertical::Center),
            )
            .padding(10)
            .width(Length::Fill)
            .style(canvas_panel_style);
            lan_list = lan_list.push(lan_row);
        }
    }

    let lan_card =
        container(column![text(app.t("lobby-lan-rooms-title")).size(16), lan_list,].spacing(10))
            .width(Length::Fill)
            .padding(20)
            .style(surface_card_style);

    let mut main_col = column![
        row![
            column![
                text(app.t("lobby-welcome-title")).size(22),
                text(app.t("lobby-welcome-sub"))
                    .size(12)
                    .color(M3_ON_SURFACE_VARIANT),
            ]
            .spacing(2),
            horizontal_space(),
        ]
        .align_y(Vertical::Center),
        quick_code_card,
        create_card,
        join_card,
        lan_card,
    ]
    .spacing(16)
    .width(Length::Fill);

    if let Some(ref banner) = app.status_banner {
        main_col = main_col.push(
            container(text(banner).size(13).color(M3_ERROR))
                .padding([10, 14])
                .width(Length::Fill)
                .style(surface_card_style),
        );
    }

    let left_workspace = container(scrollable(main_col).height(Length::Fill))
        .width(Length::FillPortion(6))
        .height(Length::Fill)
        .padding(20)
        .style(canvas_panel_style);

    let mut sorted_friend_indices: Vec<usize> = (0..app.friends.len()).collect();
    sorted_friend_indices.sort_by(|&a, &b| {
        let fa = &app.friends[a];
        let fb = &app.friends[b];
        let oa = app.friend_presences.contains_key(&fa.pub_key);
        let ob = app.friend_presences.contains_key(&fb.pub_key);
        ob.cmp(&oa)
            .then_with(|| fa.nickname.to_lowercase().cmp(&fb.nickname.to_lowercase()))
    });
    let online_friends_count = app
        .friends
        .iter()
        .filter(|f| app.friend_presences.contains_key(&f.pub_key))
        .count();

    let mut friends_list = column![].spacing(8).width(Length::Fill);
    if sorted_friend_indices.is_empty() {
        friends_list = friends_list.push(
            container(
                text(app.t("friends-empty"))
                    .size(12)
                    .color(M3_ON_SURFACE_VARIANT),
            )
            .padding(12)
            .width(Length::Fill)
            .style(canvas_panel_style),
        );
    } else {
        for idx in sorted_friend_indices {
            let friend = &app.friends[idx];
            let presence = app.friend_presences.get(&friend.pub_key);
            let online = presence.is_some();
            let display_name = presence
                .filter(|p| !p.nickname.trim().is_empty())
                .map(|p| p.nickname.as_str())
                .unwrap_or(friend.nickname.as_str());
            let (status_text, status_color) = match presence {
                Some(p) if p.in_room => (app.t("friends-in-voice-room"), M3_WARNING),
                Some(_) => (app.t("common-online"), M3_SUCCESS),
                None => (app.t("common-offline"), M3_ON_SURFACE_VARIANT),
            };

            let mut call_btn =
                button(icon(IconKind::Call, 16.0))
                    .padding([7, 10])
                    .style(if online {
                        pill_success_button
                    } else {
                        pill_tonal_button
                    });
            if online {
                call_btn = call_btn.on_press(Message::CallFriend(friend.pub_key));
            }
            let call_tip = if online {
                app.t("friends-invite")
            } else {
                app.t("common-offline")
            };

            let friend_row = container(
                row![
                    avatar_circle(
                        app.avatars.handle_for_pub_key(&friend.pub_key),
                        34.0,
                        online
                    ),
                    column![
                        text(display_name)
                            .size(13)
                            .color(M3_ON_SURFACE)
                            .wrapping(text::Wrapping::None),
                        text(status_text).size(11).color(status_color),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    with_tooltip(call_btn, call_tip, Position::Top),
                    with_tooltip(
                        button(icon(IconKind::Delete, 16.0))
                            .padding([7, 9])
                            .style(pill_danger_button)
                            .on_press(Message::RemoveFriend(friend.pub_key)),
                        app.t("friends-remove"),
                        Position::Top,
                    ),
                ]
                .spacing(8)
                .align_y(Vertical::Center),
            )
            .padding(10)
            .width(Length::Fill)
            .style(canvas_panel_style);

            friends_list = friends_list.push(friend_row);
        }
    }

    let friend_id_progress = app.copy_flash.friend_id_progress_at(Instant::now());
    let (copy_id_icon, copy_id_tip): (Element<'_, Message>, String) = match friend_id_progress {
        Some(p) => (
            icon_check_animated(16.0, p.check_draw, p.pop_pulse),
            app.t("common-copied"),
        ),
        None => (
            icon(IconKind::ContentCopy, 16.0),
            app.t("friends-copy-my-id"),
        ),
    };
    let friends_header = row![
        column![
            text(app.t("friends-title")).size(18).color(M3_ON_SURFACE),
            text(app.t_count("friends-online-count", online_friends_count))
                .size(11)
                .color(if online_friends_count > 0 {
                    M3_SUCCESS
                } else {
                    M3_ON_SURFACE_VARIANT
                }),
        ]
        .spacing(2),
        horizontal_space(),
        with_tooltip(
            button(icon(IconKind::PersonAdd, 16.0))
                .padding([8, 10])
                .style(pill_primary_button)
                .on_press(Message::OpenAddFriendModal),
            app.t("add-friend-title"),
            Position::Left,
        ),
    ]
    .align_y(Vertical::Center);

    let my_id_strip = container(
        row![
            column![
                text(app.t("friends-my-id-title"))
                    .size(12)
                    .color(M3_ON_SURFACE),
                text(app.t("friends-my-id-sub"))
                    .size(10)
                    .color(M3_ON_SURFACE_VARIANT),
            ]
            .spacing(2)
            .width(Length::Fill),
            with_tooltip(
                button(copy_id_icon)
                    .padding([8, 10])
                    .style(copy_flash_button_style(
                        pill_tonal_button,
                        friend_id_progress,
                    ))
                    .on_press(Message::CopyMyFriendId),
                copy_id_tip,
                Position::Top,
            ),
            with_tooltip(
                button(icon(IconKind::QrCode2, 16.0))
                    .padding([8, 10])
                    .style(pill_tonal_button)
                    .on_press(Message::OpenFriendQrModal),
                app.t("friends-show-qr"),
                Position::Top,
            ),
        ]
        .spacing(8)
        .align_y(Vertical::Center),
    )
    .padding(10)
    .width(Length::Fill)
    .style(canvas_panel_style);

    let friends_sidebar = container(
        column![
            friends_header,
            scrollable(friends_list).height(Length::Fill),
            my_id_strip,
        ]
        .spacing(12)
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::FillPortion(4))
    .height(Length::Fill)
    .padding(16)
    .style(sidebar_panel_style);

    row![sidebar, left_workspace, friends_sidebar]
        .spacing(14)
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
