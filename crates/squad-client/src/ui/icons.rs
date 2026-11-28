use std::sync::OnceLock;

use iced::{
    advanced::{
        graphics::geometry::Renderer as GeometryRenderer,
        layout, mouse,
        renderer::{self, Renderer as CoreRenderer},
        svg::{Handle as SvgHandle, Renderer as SvgRenderer, Svg as SvgPrimitive},
        widget::Tree,
        Widget,
    },
    widget::canvas::{Frame, LineCap, LineJoin, Path, Stroke},
    Color, Element, Length, Point, Rectangle, Size, Theme, Vector,
};

const ICON_COUNT: usize = 38;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum IconKind {
    Mic,
    MicOff,
    Headset,
    HeadsetOff,
    Call,
    CallEnd,
    ScreenShare,
    StopScreenShare,
    Settings,
    Key,
    ContentCopy,
    ContentPaste,
    ContentCut,
    SelectAll,
    Check,
    Refresh,
    PersonAdd,
    Add,
    Delete,
    Bookmark,
    BookmarkAdded,
    Visibility,
    VisibilityOff,
    PlayArrow,
    Stop,
    VolumeUp,
    AttachFile,
    Send,
    Download,
    FolderOpen,
    Expand,
    Collapse,
    Fullscreen,
    FullscreenExit,
    Close,
    QrCode2,
    Language,
    OpenInNew,
}

impl IconKind {
    #[cfg(test)]
    pub const ALL: [IconKind; ICON_COUNT] = [
        Self::Mic,
        Self::MicOff,
        Self::Headset,
        Self::HeadsetOff,
        Self::Call,
        Self::CallEnd,
        Self::ScreenShare,
        Self::StopScreenShare,
        Self::Settings,
        Self::Key,
        Self::ContentCopy,
        Self::ContentPaste,
        Self::ContentCut,
        Self::SelectAll,
        Self::Check,
        Self::Refresh,
        Self::PersonAdd,
        Self::Add,
        Self::Delete,
        Self::Bookmark,
        Self::BookmarkAdded,
        Self::Visibility,
        Self::VisibilityOff,
        Self::PlayArrow,
        Self::Stop,
        Self::VolumeUp,
        Self::AttachFile,
        Self::Send,
        Self::Download,
        Self::FolderOpen,
        Self::Expand,
        Self::Collapse,
        Self::Fullscreen,
        Self::FullscreenExit,
        Self::Close,
        Self::QrCode2,
        Self::Language,
        Self::OpenInNew,
    ];

    pub fn svg_bytes(self) -> &'static [u8] {
        match self {
            Self::Mic => include_bytes!("../../../../assets/icons/material/mic.svg"),
            Self::MicOff => include_bytes!("../../../../assets/icons/material/mic_off.svg"),
            Self::Headset => include_bytes!("../../../../assets/icons/material/headset.svg"),
            Self::HeadsetOff => include_bytes!("../../../../assets/icons/material/headset_off.svg"),
            Self::Call => include_bytes!("../../../../assets/icons/material/call.svg"),
            Self::CallEnd => include_bytes!("../../../../assets/icons/material/call_end.svg"),
            Self::ScreenShare => {
                include_bytes!("../../../../assets/icons/material/screen_share.svg")
            }
            Self::StopScreenShare => {
                include_bytes!("../../../../assets/icons/material/stop_screen_share.svg")
            }
            Self::Settings => include_bytes!("../../../../assets/icons/material/settings.svg"),
            Self::Key => include_bytes!("../../../../assets/icons/material/key.svg"),
            Self::ContentCopy => {
                include_bytes!("../../../../assets/icons/material/content_copy.svg")
            }
            Self::ContentPaste => {
                include_bytes!("../../../../assets/icons/material/content_paste.svg")
            }
            Self::ContentCut => {
                include_bytes!("../../../../assets/icons/material/content_cut.svg")
            }
            Self::SelectAll => include_bytes!("../../../../assets/icons/material/select_all.svg"),
            Self::Check => include_bytes!("../../../../assets/icons/material/check.svg"),
            Self::Refresh => include_bytes!("../../../../assets/icons/material/refresh.svg"),
            Self::PersonAdd => include_bytes!("../../../../assets/icons/material/person_add.svg"),
            Self::Add => include_bytes!("../../../../assets/icons/material/add.svg"),
            Self::Delete => include_bytes!("../../../../assets/icons/material/delete.svg"),
            Self::Bookmark => include_bytes!("../../../../assets/icons/material/bookmark.svg"),
            Self::BookmarkAdded => {
                include_bytes!("../../../../assets/icons/material/bookmark_added.svg")
            }
            Self::Visibility => include_bytes!("../../../../assets/icons/material/visibility.svg"),
            Self::VisibilityOff => {
                include_bytes!("../../../../assets/icons/material/visibility_off.svg")
            }
            Self::PlayArrow => include_bytes!("../../../../assets/icons/material/play_arrow.svg"),
            Self::Stop => include_bytes!("../../../../assets/icons/material/stop.svg"),
            Self::VolumeUp => include_bytes!("../../../../assets/icons/material/volume_up.svg"),
            Self::AttachFile => {
                include_bytes!("../../../../assets/icons/material/attach_file.svg")
            }
            Self::Send => include_bytes!("../../../../assets/icons/material/send.svg"),
            Self::Download => include_bytes!("../../../../assets/icons/material/download.svg"),
            Self::FolderOpen => {
                include_bytes!("../../../../assets/icons/material/folder_open.svg")
            }
            Self::Expand => include_bytes!("../../../../assets/icons/material/expand.svg"),
            Self::Collapse => include_bytes!("../../../../assets/icons/material/collapse.svg"),
            Self::Fullscreen => include_bytes!("../../../../assets/icons/material/fullscreen.svg"),
            Self::FullscreenExit => {
                include_bytes!("../../../../assets/icons/material/fullscreen_exit.svg")
            }
            Self::Close => include_bytes!("../../../../assets/icons/material/close.svg"),
            Self::QrCode2 => include_bytes!("../../../../assets/icons/material/qr_code_2.svg"),
            Self::Language => include_bytes!("../../../../assets/icons/material/language.svg"),
            Self::OpenInNew => include_bytes!("../../../../assets/icons/material/open_in_new.svg"),
        }
    }

    pub fn svg_handle(self) -> SvgHandle {
        static HANDLES: [OnceLock<SvgHandle>; ICON_COUNT] = [const { OnceLock::new() }; ICON_COUNT];

        HANDLES[self as usize]
            .get_or_init(|| SvgHandle::from_memory(self.svg_bytes()))
            .clone()
    }
}

pub struct Icon {
    kind: IconKind,
    size: f32,
    color: Option<Color>,
}

impl Icon {
    pub fn new(kind: IconKind, size: f32) -> Self {
        Self {
            kind,
            size,
            color: None,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Icon {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn layout(
        &self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: layout::Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if bounds.width <= 0.0 || bounds.height <= 0.0 {
            return;
        }

        // Inherit parent text color unless an explicit color override is set.
        let color = self.color.unwrap_or(style.text_color);
        let svg = SvgPrimitive {
            handle: self.kind.svg_handle(),
            color: Some(color),
            rotation: iced::Radians(0.0),
            opacity: 1.0,
        };

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_svg(svg, Rectangle::new(Point::ORIGIN, bounds.size()));
        });
    }
}

impl<'a, Message: 'a> From<Icon> for Element<'a, Message> {
    fn from(icon: Icon) -> Self {
        Self::new(icon)
    }
}

pub fn icon<'a, Message: 'a>(kind: IconKind, size: f32) -> Element<'a, Message> {
    Icon::new(kind, size).into()
}

pub fn icon_colored<'a, Message: 'a>(
    kind: IconKind,
    size: f32,
    color: Color,
) -> Element<'a, Message> {
    Icon::new(kind, size).with_color(color).into()
}

pub struct AnimatedCheck {
    size: f32,
    draw_progress: f32,
    pop_pulse: f32,
    color: Option<Color>,
}

impl AnimatedCheck {
    pub fn new(size: f32, draw_progress: f32, pop_pulse: f32) -> Self {
        Self {
            size,
            draw_progress: draw_progress.clamp(0.0, 1.0),
            pop_pulse: pop_pulse.clamp(0.0, 1.0),
            color: None,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for AnimatedCheck {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn layout(
        &self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: layout::Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        if bounds.width <= 0.0 || bounds.height <= 0.0 || self.draw_progress <= 0.0 {
            return;
        }

        let side = bounds.width.min(bounds.height);
        let center = Point::new(bounds.width * 0.5, bounds.height * 0.5);
        let scale = 1.0 + 0.16 * self.pop_pulse;

        let to_canvas = |nx: f32, ny: f32| -> Point {
            Point::new(
                center.x + (nx - 0.5) * side * scale,
                center.y + (ny - 0.5) * side * scale,
            )
        };

        let p0 = to_canvas(0.20, 0.52);
        let p1 = to_canvas(0.42, 0.74);
        let p2 = to_canvas(0.82, 0.30);

        let len1 = (p1.x - p0.x).hypot(p1.y - p0.y);
        let len2 = (p2.x - p1.x).hypot(p2.y - p1.y);
        let drawn_len = (len1 + len2) * self.draw_progress;

        let path = Path::new(|builder| {
            builder.move_to(p0);
            if drawn_len <= len1 {
                let t = if len1 > 0.0 { drawn_len / len1 } else { 0.0 };
                builder.line_to(Point::new(
                    p0.x + (p1.x - p0.x) * t,
                    p0.y + (p1.y - p0.y) * t,
                ));
            } else {
                builder.line_to(p1);
                let t = if len2 > 0.0 {
                    ((drawn_len - len1) / len2).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                builder.line_to(Point::new(
                    p1.x + (p2.x - p1.x) * t,
                    p1.y + (p2.y - p1.y) * t,
                ));
            }
        });

        let color = self.color.unwrap_or(style.text_color);
        let stroke = Stroke::default()
            .with_color(color)
            .with_width((side * 0.115 * scale).max(1.5))
            .with_line_cap(LineCap::Round)
            .with_line_join(LineJoin::Round);

        let mut frame = Frame::new(renderer, bounds.size());
        frame.stroke(&path, stroke);

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(frame.into_geometry());
        });
    }
}

impl<'a, Message: 'a> From<AnimatedCheck> for Element<'a, Message> {
    fn from(check: AnimatedCheck) -> Self {
        Self::new(check)
    }
}

pub fn icon_check_animated<'a, Message: 'a>(
    size: f32,
    draw_progress: f32,
    pop_pulse: f32,
) -> Element<'a, Message> {
    AnimatedCheck::new(size, draw_progress, pop_pulse).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_widget_reports_fixed_layout_size() {
        assert_eq!(IconKind::ALL.len(), ICON_COUNT);

        let limits = layout::Limits::new(Size::ZERO, Size::new(256.0, 256.0));
        for kind in IconKind::ALL {
            let widget = Icon::new(kind, 20.0);
            let size = Widget::<(), Theme, iced::Renderer>::size(&widget);
            assert_eq!(size, Size::new(Length::Fixed(20.0), Length::Fixed(20.0)));

            let node = layout::atomic(&limits, size.width, size.height);
            assert_eq!(node.size(), Size::new(20.0, 20.0));
        }
    }

    #[test]
    fn all_svg_assets_are_non_empty_valid_svg() {
        for kind in IconKind::ALL {
            let bytes = kind.svg_bytes();
            assert!(
                !bytes.is_empty(),
                "SVG bytes for {kind:?} must not be empty"
            );

            let content = std::str::from_utf8(bytes)
                .expect("SVG asset must be valid UTF-8")
                .trim();
            assert!(
                content.starts_with("<svg"),
                "SVG asset for {kind:?} must start with <svg"
            );
            assert!(
                content.contains("</svg>"),
                "SVG asset for {kind:?} must contain </svg>"
            );

            let first = kind.svg_handle();
            let second = kind.svg_handle();
            assert_eq!(
                first.id(),
                second.id(),
                "Cached SVG handle id must stay identical for {kind:?}"
            );
        }
    }

    #[test]
    fn animated_check_clamps_progress_and_pulse() {
        let low = AnimatedCheck::new(18.0, -0.5, -2.0);
        assert!((low.draw_progress - 0.0).abs() < f32::EPSILON);
        assert!((low.pop_pulse - 0.0).abs() < f32::EPSILON);

        let high = AnimatedCheck::new(18.0, 1.8, 3.2);
        assert!((high.draw_progress - 1.0).abs() < f32::EPSILON);
        assert!((high.pop_pulse - 1.0).abs() < f32::EPSILON);

        let mid = AnimatedCheck::new(18.0, 0.45, 0.75);
        assert!((mid.draw_progress - 0.45).abs() < f32::EPSILON);
        assert!((mid.pop_pulse - 0.75).abs() < f32::EPSILON);
        assert_eq!(
            Widget::<(), Theme, iced::Renderer>::size(&mid),
            Size::new(Length::Fixed(18.0), Length::Fixed(18.0))
        );
    }
}
