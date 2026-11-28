use std::time::Instant;

use iced::alignment::{Horizontal, Vertical};
use iced::mouse;
use iced::widget::canvas::{Canvas, Frame, Geometry, Program};
use iced::widget::{button, column, container, mouse_area, opaque, row, stack, text, Space};
use iced::{
    Alignment, Background, Border, Color, Element, Font, Length, Point, Rectangle, Shadow, Size,
    Theme, Vector,
};
use qrcode::{Color as QrColor, EcLevel, QrCode};

use crate::crypto_identity::{format_friend_code, format_friend_share_url};
use crate::ui::copy_flash::CopyFlashProgress;
use crate::ui::icons::{icon, icon_check_animated, IconKind};
use crate::ui::theme::{
    canvas_panel_style, copy_flash_button_style, pill_primary_button, pill_tonal_button,
    M3_ON_SURFACE, M3_ON_SURFACE_VARIANT, M3_OUTLINE, M3_PRIMARY, M3_SURFACE_CONTAINER,
};
use crate::ui::{Message, SquadApp};

const QR_CANVAS_SIZE: f32 = 220.0;
const QR_QUIET_ZONE: usize = 2;

#[derive(Debug, Clone)]
pub struct QrMatrix {
    pub width: usize,
    pub modules: Vec<bool>,
}

impl QrMatrix {
    pub fn is_dark(&self, col: usize, row: usize) -> bool {
        row < self.width && col < self.width && self.modules[row * self.width + col]
    }
}

pub fn build_qr_matrix(data: &str) -> Result<QrMatrix, qrcode::types::QrError> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M)?;
    let width = code.width();
    let modules = code
        .to_colors()
        .into_iter()
        .map(|color| color == QrColor::Dark)
        .collect();
    Ok(QrMatrix { width, modules })
}

fn shorten_friend_code(code: &str) -> String {
    let base = code.split('#').next().unwrap_or(code);
    let char_count = base.chars().count();
    if char_count <= 22 {
        return base.to_string();
    }
    let prefix: String = base.chars().take(12).collect();
    let suffix: String = base.chars().skip(char_count.saturating_sub(6)).collect();
    format!("{prefix}...{suffix}")
}

struct QrCanvas {
    matrix: QrMatrix,
    quiet_zone: usize,
}

impl Program<Message> for QrCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), Color::WHITE);

        let total_modules = self.matrix.width + self.quiet_zone * 2;
        if total_modules == 0 {
            return vec![frame.into_geometry()];
        }

        let side = bounds.width.min(bounds.height);
        let module_px = (side / total_modules as f32).floor().max(1.0);
        let qr_side = module_px * total_modules as f32;
        let offset_x = ((bounds.width - qr_side) * 0.5).floor();
        let offset_y = ((bounds.height - qr_side) * 0.5).floor();

        for row in 0..self.matrix.width {
            for col in 0..self.matrix.width {
                if self.matrix.is_dark(col, row) {
                    let x = offset_x + (col + self.quiet_zone) as f32 * module_px;
                    let y = offset_y + (row + self.quiet_zone) as f32 * module_px;
                    frame.fill_rectangle(
                        Point::new(x, y),
                        Size::new(module_px, module_px),
                        Color::BLACK,
                    );
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

pub fn view_friend_qr_modal<'a>(app: &'a SquadApp) -> Element<'a, Message> {
    let pub_key = app.config.identity_pub_key();
    let nickname = app.config.nickname.trim();
    let my_code = format_friend_code(&pub_key, nickname);
    let share_url = format_friend_share_url(&pub_key, nickname);
    let short_id = shorten_friend_code(&my_code);

    let qr_body: Element<'a, Message> = match build_qr_matrix(&share_url) {
        Ok(matrix) => container(
            Canvas::new(QrCanvas {
                matrix,
                quiet_zone: QR_QUIET_ZONE,
            })
            .width(Length::Fixed(QR_CANVAS_SIZE))
            .height(Length::Fixed(QR_CANVAS_SIZE)),
        )
        .padding(14)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::WHITE)),
            border: Border {
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.12),
                width: 1.0,
                radius: 18.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.35),
                offset: Vector::new(0.0, 6.0),
                blur_radius: 18.0,
            },
            ..Default::default()
        })
        .into(),
        Err(_) => container(
            text(app.t("qr-failed"))
                .size(13)
                .color(M3_ON_SURFACE_VARIANT),
        )
        .width(Length::Fixed(QR_CANVAS_SIZE + 28.0))
        .height(Length::Fixed(QR_CANVAS_SIZE + 28.0))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .style(|_theme| container::Style {
            background: Some(Background::Color(M3_SURFACE_CONTAINER)),
            border: Border {
                color: M3_OUTLINE,
                width: 1.0,
                radius: 18.0.into(),
            },
            ..Default::default()
        })
        .into(),
    };

    let copy_flash: Option<CopyFlashProgress> =
        app.copy_flash.friend_id_progress_at(Instant::now());

    let copy_id_content: Element<'a, Message> = if let Some(progress) = copy_flash {
        row![
            icon_check_animated(16.0, progress.check_draw, progress.pop_pulse),
            text(app.t("common-copied-short"))
                .size(13)
                .color(M3_ON_SURFACE),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    } else {
        row![
            icon(IconKind::ContentCopy, 16.0),
            text(app.t("common-copy-id")).size(13).color(M3_ON_SURFACE),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
    };

    let copy_id_btn = button(
        container(copy_id_content)
            .width(Length::Fill)
            .align_x(Horizontal::Center),
    )
    .on_press(Message::CopyMyFriendId)
    .width(Length::FillPortion(1))
    .padding([10, 14])
    .style(copy_flash_button_style(pill_tonal_button, copy_flash));

    let copy_link_btn = button(
        container(
            row![
                icon(IconKind::ContentCopy, 16.0),
                text(app.t("common-copy-link"))
                    .size(13)
                    .color(M3_ON_SURFACE),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .align_x(Horizontal::Center),
    )
    .on_press(Message::CopyFriendShareUrl)
    .width(Length::FillPortion(1))
    .padding([10, 14])
    .style(pill_tonal_button);

    let close_btn = button(
        container(text(app.t("common-close")).size(14))
            .width(Length::Fill)
            .align_x(Horizontal::Center),
    )
    .on_press(Message::CloseFriendQrModal)
    .width(Length::Fill)
    .padding([10, 16])
    .style(pill_primary_button);

    let id_badge = container(
        text(short_id)
            .size(12)
            .font(Font::MONOSPACE)
            .color(M3_ON_SURFACE_VARIANT),
    )
    .padding([6, 12])
    .style(|_theme| container::Style {
        background: Some(Background::Color(M3_SURFACE_CONTAINER)),
        border: Border {
            color: M3_OUTLINE,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    });

    let mut content = column![
        text(app.t("qr-title")).size(20).color(M3_ON_SURFACE),
        text(app.t("qr-subtitle"))
            .size(13)
            .color(M3_ON_SURFACE_VARIANT),
        Space::with_height(6),
        qr_body,
        Space::with_height(4),
    ]
    .spacing(8)
    .align_x(Alignment::Center);

    if !nickname.is_empty() {
        content = content.push(text(nickname).size(16).color(M3_PRIMARY));
    }

    content = content
        .push(id_badge)
        .push(Space::with_height(8))
        .push(
            row![copy_id_btn, copy_link_btn]
                .spacing(10)
                .width(Length::Fill),
        )
        .push(close_btn);

    let card = container(content)
        .width(Length::Fixed(348.0))
        .padding(24)
        .style(canvas_panel_style);

    let backdrop = mouse_area(
        container(Space::new(Length::Fill, Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.65))),
                ..Default::default()
            }),
    )
    .on_press(Message::CloseFriendQrModal);

    let centered_modal = container(opaque(card))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    stack![backdrop, centered_modal]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_matrix_generates_for_friend_share_url() {
        let url =
            "https://squadair.app/add-friend#sqf_5HpHagT65TZzG1PH3CSu63k8DbpvD8s5ip4nEB3kEsreAnchuDf%23Alice";
        let matrix = build_qr_matrix(url).expect("QR generation should succeed");

        assert!(matrix.width >= 21);
        assert_eq!(matrix.modules.len(), matrix.width * matrix.width);
        assert!(matrix.is_dark(0, 0));
        assert!(matrix.modules.iter().any(|&dark| dark));
        assert!(matrix.modules.iter().any(|&dark| !dark));
    }

    #[test]
    fn qr_matrix_and_shortening_handle_encoded_friend_links() {
        let code = "sqf_5HpHagT65TZzG1PH3CSu63k8DbpvD8s5ip4nEB3kEsreAnchuDf#Squad%20Leader";
        let url = format!(
            "https://squadair.app/add-friend#{}",
            code.replacen('#', "%23", 1)
        );
        let matrix = build_qr_matrix(&url).expect("QR generation should succeed");

        assert_eq!(matrix.modules.len(), matrix.width * matrix.width);
        assert_eq!(shorten_friend_code(code), "sqf_5HpHagT6...nchuDf");
        assert_eq!(shorten_friend_code("sqf_short123#Bob"), "sqf_short123");
    }
}
