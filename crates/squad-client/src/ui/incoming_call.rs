use crate::crypto_identity::format_friend_code;
use crate::net::{DiscoveredLanRoom, IncomingFriendCallUi};
use crate::ui::components::{avatar_circle, with_tooltip};
use crate::ui::context_menu::context_text_input;
use crate::ui::icons::{icon, icon_check_animated, IconKind};
use crate::ui::theme::{
    canvas_panel_style, copy_flash_button_style, m3_text_input_style, pill_danger_button,
    pill_primary_button, pill_success_button, pill_tonal_button, M3_ERROR, M3_ON_SURFACE,
    M3_ON_SURFACE_VARIANT, M3_OUTLINE, M3_PRIMARY, M3_SUCCESS, M3_SURFACE_CONTAINER, M3_WARNING,
};
use crate::ui::{Message, SquadApp};
use iced::{
    alignment::{Horizontal, Vertical},
    widget::{
        button, column, container, horizontal_space, row, scrollable, text, text_input,
        tooltip::Position,
    },
    Background, Border, Color, Element, Length, Shadow, Theme, Vector,
};
use std::time::Instant;

fn backdrop_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.72))),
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

pub fn view_incoming_call_modal<'a>(
    app: &'a SquadApp,
    call: &'a IncomingFriendCallUi,
) -> Element<'a, Message> {
    let header_title = if call.is_party_invite {
        app.t("invite-friends-title")
    } else {
        app.t("call-incoming-title")
    };
    let subtitle = if call.is_known_friend {
        app.t("friends-my-id-sub")
    } else {
        app.t("call-unknown-caller")
    };
    let subtitle_color = if call.is_known_friend {
        M3_SUCCESS
    } else {
        M3_WARNING
    };

    let actions = row![
        with_tooltip(
            button(
                container(
                    row![
                        icon(IconKind::CallEnd, 16.0),
                        text(app.t("call-decline")).size(13)
                    ]
                    .spacing(6)
                    .align_y(Vertical::Center)
                )
                .width(Length::Fill)
                .center_x(Length::Fill),
            )
            .width(Length::Fill)
            .padding([12, 18])
            .style(pill_danger_button)
            .on_press(Message::DeclineIncomingCall),
            app.t("call-decline-tip"),
            Position::Top,
        ),
        with_tooltip(
            button(
                container(
                    row![
                        icon(IconKind::Call, 16.0),
                        text(app.t("call-accept")).size(13)
                    ]
                    .spacing(6)
                    .align_y(Vertical::Center)
                )
                .width(Length::Fill)
                .center_x(Length::Fill),
            )
            .width(Length::Fill)
            .padding([12, 18])
            .style(pill_success_button)
            .on_press(Message::AcceptIncomingCall),
            app.t("call-accept-tip"),
            Position::Top,
        ),
    ]
    .spacing(12)
    .width(Length::Fill);

    let card = container(
        column![
            text(header_title).size(18).color(M3_PRIMARY),
            avatar_circle(
                app.avatars.handle_for_pub_key(&call.sender_pub_key),
                72.0,
                true
            ),
            text(&call.sender_nickname).size(20).color(M3_ON_SURFACE),
            text(subtitle).size(12).color(subtitle_color),
            actions,
        ]
        .spacing(14)
        .align_x(Horizontal::Center)
        .width(Length::Fill),
    )
    .max_width(400)
    .padding(26)
    .style(modal_card_style);

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(24)
        .style(backdrop_style)
        .into()
}

pub fn view_add_friend_modal(app: &SquadApp) -> Element<'_, Message> {
    let my_code = format_friend_code(&app.config.identity_pub_key(), &app.config.nickname);
    let my_code_preview = if my_code.chars().count() > 42 {
        let prefix: String = my_code.chars().take(39).collect();
        format!("{prefix}...")
    } else {
        my_code
    };
    let friend_id_progress = app.copy_flash.friend_id_progress_at(Instant::now());
    let (copy_icon, copy_tip): (Element<'_, Message>, String) = match friend_id_progress {
        Some(p) => (
            icon_check_animated(16.0, p.check_draw, p.pop_pulse),
            app.t("common-copied"),
        ),
        None => (
            icon(IconKind::ContentCopy, 16.0),
            app.t("friends-copy-my-id"),
        ),
    };

    let mut content = column![
        column![
            text(app.t("add-friend-title"))
                .size(18)
                .color(M3_ON_SURFACE),
            text(app.t("add-friend-sub"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
        ]
        .spacing(4),
        container(
            row![
                column![
                    text(app.t("add-friend-your-id"))
                        .size(11)
                        .color(M3_ON_SURFACE_VARIANT),
                    text(my_code_preview).size(12).color(M3_ON_SURFACE),
                ]
                .spacing(2)
                .width(Length::Fill),
                with_tooltip(
                    button(copy_icon)
                        .padding([8, 10])
                        .style(copy_flash_button_style(
                            pill_tonal_button,
                            friend_id_progress,
                        ))
                        .on_press(Message::CopyMyFriendId),
                    copy_tip,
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
            .spacing(10)
            .align_y(Vertical::Center),
        )
        .padding(12)
        .width(Length::Fill)
        .style(canvas_panel_style),
        column![
            text(app.t("add-friend-id-label"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
            context_text_input(
                text_input(&app.t("add-friend-id-ph"), &app.add_friend_code_input)
                    .on_input(Message::AddFriendCodeChanged)
                    .on_submit(Message::ConfirmAddFriend)
                    .padding(11)
                    .size(13)
                    .style(m3_text_input_style),
                false,
                app.add_friend_code_input.is_empty(),
                app.context_menu_labels(),
            ),
        ]
        .spacing(6),
        column![
            text(app.t("add-friend-nick-label"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
            context_text_input(
                text_input(&app.t("add-friend-nick-ph"), &app.add_friend_nick_input)
                    .on_input(Message::AddFriendNickChanged)
                    .on_submit(Message::ConfirmAddFriend)
                    .padding(11)
                    .size(13)
                    .style(m3_text_input_style),
                false,
                app.add_friend_nick_input.is_empty(),
                app.context_menu_labels(),
            ),
        ]
        .spacing(6),
    ]
    .spacing(14)
    .width(Length::Fill);

    if let Some(ref err) = app.add_friend_error {
        content = content.push(text(err).size(12).color(M3_ERROR));
    }

    let footer = row![
        horizontal_space(),
        button(text(app.t("common-cancel")).size(13))
            .padding([10, 18])
            .style(pill_tonal_button)
            .on_press(Message::CloseAddFriendModal),
        button(text(app.t("add-friend-confirm")).size(13))
            .padding([10, 20])
            .style(pill_primary_button)
            .on_press(Message::ConfirmAddFriend),
    ]
    .spacing(10)
    .align_y(Vertical::Center);

    content = content.push(footer);

    let card = container(content)
        .max_width(460)
        .padding(24)
        .style(modal_card_style);

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(24)
        .style(backdrop_style)
        .into()
}

pub fn view_invite_friends_modal(app: &SquadApp) -> Element<'_, Message> {
    let mut sorted_indices: Vec<usize> = (0..app.friends.len()).collect();
    sorted_indices.sort_by(|&a, &b| {
        let fa = &app.friends[a];
        let fb = &app.friends[b];
        let oa = app.friend_presences.contains_key(&fa.pub_key);
        let ob = app.friend_presences.contains_key(&fb.pub_key);
        ob.cmp(&oa)
            .then_with(|| fa.nickname.to_lowercase().cmp(&fb.nickname.to_lowercase()))
    });

    let mut list_col = column![].spacing(8).width(Length::Fill);
    if sorted_indices.is_empty() {
        list_col = list_col.push(
            text(app.t("invite-friends-empty"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
        );
    } else {
        for idx in sorted_indices {
            let friend = &app.friends[idx];
            let presence = app.friend_presences.get(&friend.pub_key);
            let online = presence.is_some();
            let display_name = presence
                .filter(|p| !p.nickname.trim().is_empty())
                .map(|p| p.nickname.as_str())
                .unwrap_or(friend.nickname.as_str());
            let in_this_room = app.is_friend_in_current_room(&friend.pub_key);
            let (status_label, status_color) = if in_this_room {
                (app.t("friends-in-this-room"), M3_SUCCESS)
            } else {
                match presence {
                    Some(p) if p.in_room => (app.t("friends-in-voice-room"), M3_WARNING),
                    Some(_) => (app.t("common-online"), M3_SUCCESS),
                    None => (app.t("common-offline"), M3_ON_SURFACE_VARIANT),
                }
            };
            let invited = app.invited_friends_session.contains(&friend.pub_key);

            let action_btn = if in_this_room {
                button(text(app.t("friends-in-room-check")).size(12))
                    .padding([7, 14])
                    .style(pill_tonal_button)
            } else if invited {
                button(text(app.t("friends-invited-check")).size(12))
                    .padding([7, 14])
                    .style(pill_success_button)
                    .on_press(Message::InviteFriendToParty(friend.pub_key))
            } else if online {
                button(text(app.t("friends-invite")).size(12))
                    .padding([7, 14])
                    .style(pill_primary_button)
                    .on_press(Message::InviteFriendToParty(friend.pub_key))
            } else {
                button(text(app.t("common-offline")).size(12))
                    .padding([7, 14])
                    .style(pill_tonal_button)
            };

            let item_row = container(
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
                        text(status_label).size(11).color(status_color),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    action_btn,
                ]
                .spacing(10)
                .align_y(Vertical::Center),
            )
            .padding(10)
            .width(Length::Fill)
            .style(canvas_panel_style);

            list_col = list_col.push(item_row);
        }
    }

    let card = container(
        column![
            column![
                text(app.t("invite-friends-title"))
                    .size(18)
                    .color(M3_ON_SURFACE),
                text(app.t("invite-friends-sub"))
                    .size(12)
                    .color(M3_ON_SURFACE_VARIANT),
            ]
            .spacing(4),
            container(scrollable(list_col).height(Length::Fixed(300.0))).width(Length::Fill),
            row![
                horizontal_space(),
                button(text(app.t("common-close")).size(13))
                    .padding([10, 20])
                    .style(pill_tonal_button)
                    .on_press(Message::CloseInviteFriendsModal),
            ]
            .align_y(Vertical::Center),
        ]
        .spacing(14)
        .width(Length::Fill),
    )
    .max_width(460)
    .padding(24)
    .style(modal_card_style);

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(24)
        .style(backdrop_style)
        .into()
}

pub fn view_lan_password_modal<'a>(
    app: &'a SquadApp,
    room: &'a DiscoveredLanRoom,
) -> Element<'a, Message> {
    let mut unlock_btn = button(
        text(if app.lan_join_in_progress {
            app.t("common-connecting")
        } else {
            app.t("lobby-unlock-join")
        })
        .size(13),
    )
    .padding([10, 20])
    .style(pill_primary_button);
    if !app.lan_join_in_progress {
        unlock_btn = unlock_btn.on_press(Message::ConfirmJoinLockedLanRoom);
    }

    let mut body = column![
        row![
            avatar_circle(app.avatars.room_handle_for(&room.room_id), 44.0, false),
            column![
                text(&room.room_name).size(18).color(M3_ON_SURFACE),
                text(app.tf(
                    "lan-pw-host-meta",
                    &[(
                        "host",
                        fluent_bundle::FluentValue::from(room.host_nickname.as_str())
                    )],
                ))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
            ]
            .spacing(3)
            .width(Length::Fill),
        ]
        .spacing(12)
        .align_y(Vertical::Center),
        column![
            text(app.t("lan-pw-label"))
                .size(12)
                .color(M3_ON_SURFACE_VARIANT),
            row![
                context_text_input(
                    text_input(&app.t("lan-pw-ph"), &app.lan_join_password_input)
                        .on_input(Message::LanJoinPasswordChanged)
                        .on_submit(Message::ConfirmJoinLockedLanRoom)
                        .secure(!app.lan_join_password_visible)
                        .padding(11)
                        .size(13)
                        .style(m3_text_input_style),
                    !app.lan_join_password_visible,
                    app.lan_join_password_input.is_empty(),
                    app.context_menu_labels(),
                ),
                with_tooltip(
                    button(icon(
                        if app.lan_join_password_visible {
                            IconKind::VisibilityOff
                        } else {
                            IconKind::Visibility
                        },
                        16.0,
                    ))
                    .padding([11, 12])
                    .style(pill_tonal_button)
                    .on_press(Message::ToggleLanJoinPasswordVisible),
                    app.t("lan-pw-title"),
                    Position::Top,
                ),
            ]
            .spacing(8)
            .align_y(Vertical::Center),
        ]
        .spacing(6),
    ]
    .spacing(14)
    .width(Length::Fill);

    if let Some(ref err) = app.lan_join_password_error {
        body = body.push(text(err).size(12).color(M3_ERROR));
    }

    body = body.push(
        row![
            horizontal_space(),
            button(text(app.t("common-cancel")).size(13))
                .padding([10, 18])
                .style(pill_tonal_button)
                .on_press(Message::CloseLanPasswordModal),
            unlock_btn,
        ]
        .spacing(10)
        .align_y(Vertical::Center),
    );

    let card = container(body)
        .max_width(440)
        .padding(24)
        .style(modal_card_style);

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .padding(24)
        .style(backdrop_style)
        .into()
}
