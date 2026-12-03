use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay::{self, Overlay};
use iced::advanced::renderer;
use iced::advanced::svg::{Renderer as SvgRenderer, Svg as SvgPrimitive};
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::widget::operation::focusable::Focusable;
use iced::advanced::widget::operation::text_input::TextInput as TextInputOperation;
use iced::advanced::widget::{self, tree, Operation, Tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Text, Widget};
use iced::alignment::{Horizontal, Vertical};
use iced::event;
use iced::keyboard;
use iced::mouse;
use iced::window;
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Radians, Rectangle, Shadow,
    Size, Theme, Vector,
};

use crate::ui::icons::IconKind;
use crate::ui::theme::{
    M3_ON_SURFACE, M3_ON_SURFACE_VARIANT, M3_OUTLINE, M3_PRIMARY, M3_SURFACE_CONTAINER,
    M3_SURFACE_HIGHEST,
};

const MENU_PADDING: f32 = 4.0;
const ITEM_HEIGHT: f32 = 34.0;
const ROW_PAD_X: f32 = 12.0;
const ICON_SIZE: f32 = 16.0;
const ICON_TEXT_GAP: f32 = 10.0;
const MIN_MENU_WIDTH: f32 = 176.0;
const MAX_MENU_WIDTH: f32 = 280.0;
const EDGE_MARGIN: f32 = 6.0;

#[derive(Debug, Clone)]
pub struct ContextMenuLabels {
    pub cut: String,
    pub copy: String,
    pub paste: String,
    pub select_all: String,
}

impl Default for ContextMenuLabels {
    fn default() -> Self {
        Self {
            cut: "Cut".to_string(),
            copy: "Copy".to_string(),
            paste: "Paste".to_string(),
            select_all: "Select All".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActionMenuItem<Message> {
    pub label: String,
    pub icon: IconKind,
    pub message: Message,
    pub focus_child: bool,
}

pub fn context_text_input<'a, Message: Clone + 'a>(
    input: iced::widget::TextInput<'a, Message>,
    is_secure: bool,
    is_empty: bool,
    labels: ContextMenuLabels,
) -> Element<'a, Message> {
    let items = build_text_input_items(is_secure, is_empty, labels);
    Element::new(ContextMenuWidget {
        content: input.into(),
        items,
        is_text_input: true,
    })
}

pub fn context_action_menu<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    items: Vec<ActionMenuItem<Message>>,
) -> Element<'a, Message> {
    let menu_items = items
        .into_iter()
        .map(|item| MenuItem {
            label: item.label,
            icon: item.icon,
            enabled: true,
            action: MenuAction::Message {
                message: item.message,
                focus_child: item.focus_child,
            },
        })
        .collect();

    Element::new(ContextMenuWidget {
        content: content.into(),
        items: menu_items,
        is_text_input: false,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TextInputCommand {
    Cut,
    Copy,
    Paste,
    SelectAll,
}

#[derive(Debug, Clone)]
enum MenuAction<Message> {
    TextInput(TextInputCommand),
    Message { message: Message, focus_child: bool },
}

#[derive(Debug, Clone)]
struct MenuItem<Message> {
    label: String,
    icon: IconKind,
    enabled: bool,
    action: MenuAction<Message>,
}

fn build_text_input_items<Message>(
    is_secure: bool,
    is_empty: bool,
    labels: ContextMenuLabels,
) -> Vec<MenuItem<Message>> {
    let mut items = Vec::with_capacity(4);
    if !is_secure {
        items.push(MenuItem {
            label: labels.cut,
            icon: IconKind::ContentCut,
            enabled: !is_empty,
            action: MenuAction::TextInput(TextInputCommand::Cut),
        });
        items.push(MenuItem {
            label: labels.copy,
            icon: IconKind::ContentCopy,
            enabled: !is_empty,
            action: MenuAction::TextInput(TextInputCommand::Copy),
        });
    }
    items.push(MenuItem {
        label: labels.paste,
        icon: IconKind::ContentPaste,
        enabled: true,
        action: MenuAction::TextInput(TextInputCommand::Paste),
    });
    items.push(MenuItem {
        label: labels.select_all,
        icon: IconKind::SelectAll,
        enabled: !is_empty,
        action: MenuAction::TextInput(TextInputCommand::SelectAll),
    });
    items
}

fn command_modifier() -> keyboard::Modifiers {
    #[cfg(target_os = "macos")]
    {
        keyboard::Modifiers::LOGO
    }
    #[cfg(not(target_os = "macos"))]
    {
        keyboard::Modifiers::CTRL
    }
}

fn compute_menu_size<Message>(items: &[MenuItem<Message>]) -> Size {
    let max_chars = items
        .iter()
        .map(|item| item.label.chars().count())
        .max()
        .unwrap_or(0);
    let estimated_text_w = max_chars as f32 * 8.0;
    let width =
        (MENU_PADDING * 2.0 + ROW_PAD_X * 2.0 + ICON_SIZE + ICON_TEXT_GAP + estimated_text_w)
            .clamp(MIN_MENU_WIDTH, MAX_MENU_WIDTH);
    let height = MENU_PADDING * 2.0 + items.len() as f32 * ITEM_HEIGHT;
    Size::new(width, height)
}

fn clamp_menu_position(anchor: Point, menu_size: Size, viewport: Size) -> Point {
    let max_x = (viewport.width - menu_size.width - EDGE_MARGIN).max(0.0);
    let max_y = (viewport.height - menu_size.height - EDGE_MARGIN).max(0.0);
    Point::new(anchor.x.clamp(0.0, max_x), anchor.y.clamp(0.0, max_y))
}

fn item_bounds(menu_bounds: Rectangle, index: usize) -> Rectangle {
    Rectangle {
        x: menu_bounds.x + MENU_PADDING,
        y: menu_bounds.y + MENU_PADDING + index as f32 * ITEM_HEIGHT,
        width: (menu_bounds.width - MENU_PADDING * 2.0).max(0.0),
        height: ITEM_HEIGHT,
    }
}

fn hovered_item_index<Message>(
    menu_bounds: Rectangle,
    items: &[MenuItem<Message>],
    cursor: mouse::Cursor,
) -> Option<usize> {
    let pos = cursor.position()?;
    if !menu_bounds.contains(pos) {
        return None;
    }
    let rel_y = pos.y - menu_bounds.y - MENU_PADDING;
    if rel_y < 0.0 {
        return None;
    }
    let idx = (rel_y / ITEM_HEIGHT) as usize;
    if idx < items.len() && item_bounds(menu_bounds, idx).contains(pos) {
        Some(idx)
    } else {
        None
    }
}

fn clone_layout_node(layout: Layout<'_>, parent_pos: Point) -> layout::Node {
    let bounds = layout.bounds();
    let rel_pos = Point::new(bounds.x - parent_pos.x, bounds.y - parent_pos.y);
    let children: Vec<layout::Node> = layout
        .children()
        .map(|child| clone_layout_node(child, bounds.position()))
        .collect();
    if children.is_empty() {
        layout::Node::new(bounds.size()).move_to(rel_pos)
    } else {
        layout::Node::with_children(bounds.size(), children).move_to(rel_pos)
    }
}

#[derive(Debug, Default)]
struct MenuState {
    is_open: bool,
    position: Point,
    hovered_index: Option<usize>,
}

struct ContextMenuWidget<'a, Message> {
    content: Element<'a, Message>,
    items: Vec<MenuItem<Message>>,
    is_text_input: bool,
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, iced::Renderer>
    for ContextMenuWidget<'a, Message>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<MenuState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(MenuState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn on_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> event::Status {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) = event {
            if let Some(cursor_pos) = cursor.position_over(layout.bounds()) {
                if !self.items.is_empty() {
                    if self.is_text_input {
                        let mut check_focus = IsFocusedOp { focused: false };
                        self.content.as_widget().operate(
                            &mut tree.children[0],
                            layout,
                            renderer,
                            &mut check_focus,
                        );
                        if !check_focus.focused {
                            let mut focus_end = FocusAndMoveEndOp;
                            self.content.as_widget().operate(
                                &mut tree.children[0],
                                layout,
                                renderer,
                                &mut focus_end,
                            );
                        }
                    }

                    let state = tree.state.downcast_mut::<MenuState>();
                    state.is_open = true;
                    state.position = cursor_pos;
                    state.hovered_index = None;
                    return event::Status::Captured;
                }
            }
        }

        self.content.as_widget_mut().on_event(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        )
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn operate(
        &self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let is_open = tree.state.downcast_ref::<MenuState>().is_open;
        if !is_open || self.items.is_empty() {
            return self.content.as_widget_mut().overlay(
                &mut tree.children[0],
                layout,
                renderer,
                translation,
            );
        }

        let state = tree.state.downcast_mut::<MenuState>();
        let child_tree = &mut tree.children[0];
        let position = state.position + translation;
        let child_node = clone_layout_node(layout, Point::ORIGIN);

        Some(overlay::Element::new(Box::new(ContextMenuOverlay {
            state,
            child: &mut self.content,
            child_tree,
            child_node,
            position,
            items: &self.items,
        })))
    }
}

struct ContextMenuOverlay<'a, 'b, Message> {
    state: &'b mut MenuState,
    child: &'b mut Element<'a, Message>,
    child_tree: &'b mut Tree,
    child_node: layout::Node,
    position: Point,
    items: &'b [MenuItem<Message>],
}

impl<'a, 'b, Message: Clone + 'a> ContextMenuOverlay<'a, 'b, Message> {
    fn execute_text_input_command(
        &mut self,
        cmd: TextInputCommand,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let child_layout = Layout::new(&self.child_node);
        let child_bounds = self.child_node.bounds();

        match cmd {
            TextInputCommand::SelectAll => {
                let mut op = SelectAllOp;
                self.child
                    .as_widget()
                    .operate(self.child_tree, child_layout, renderer, &mut op);
                shell.request_redraw(window::RedrawRequest::NextFrame);
            }
            TextInputCommand::Cut | TextInputCommand::Copy | TextInputCommand::Paste => {
                let mut ensure_focus = EnsureFocusOp;
                self.child.as_widget().operate(
                    self.child_tree,
                    child_layout,
                    renderer,
                    &mut ensure_focus,
                );

                let (key_str, code) = match cmd {
                    TextInputCommand::Cut => ("x", keyboard::key::Code::KeyX),
                    TextInputCommand::Copy => ("c", keyboard::key::Code::KeyC),
                    TextInputCommand::Paste => ("v", keyboard::key::Code::KeyV),
                    TextInputCommand::SelectAll => unreachable!(),
                };

                let cmd_mod = command_modifier();
                let key = keyboard::Key::Character(key_str.into());
                let events = [
                    Event::Keyboard(keyboard::Event::ModifiersChanged(cmd_mod)),
                    Event::Keyboard(keyboard::Event::KeyPressed {
                        key: key.clone(),
                        modified_key: key.clone(),
                        physical_key: keyboard::key::Physical::Code(code),
                        location: keyboard::Location::Standard,
                        modifiers: cmd_mod,
                        text: None,
                    }),
                    Event::Keyboard(keyboard::Event::KeyReleased {
                        key,
                        location: keyboard::Location::Standard,
                        modifiers: cmd_mod,
                    }),
                    Event::Keyboard(keyboard::Event::ModifiersChanged(
                        keyboard::Modifiers::empty(),
                    )),
                ];

                for ev in events {
                    let _ = self.child.as_widget_mut().on_event(
                        self.child_tree,
                        ev,
                        child_layout,
                        mouse::Cursor::Unavailable,
                        renderer,
                        clipboard,
                        shell,
                        &child_bounds,
                    );
                }
                shell.request_redraw(window::RedrawRequest::NextFrame);
            }
        }
    }
}

impl<'a, 'b, Message: Clone + 'a> Overlay<Message, Theme, iced::Renderer>
    for ContextMenuOverlay<'a, 'b, Message>
{
    fn layout(&mut self, _renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let menu_size = compute_menu_size(self.items);
        let pos = clamp_menu_position(self.position, menu_size, bounds);
        layout::Node::new(menu_size).move_to(pos)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let menu_bounds = layout.bounds();

        renderer.fill_quad(
            renderer::Quad {
                bounds: menu_bounds,
                border: Border {
                    color: M3_OUTLINE,
                    width: 1.0,
                    radius: 12.0.into(),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
                    offset: Vector::new(0.0, 4.0),
                    blur_radius: 12.0,
                },
            },
            Background::Color(M3_SURFACE_CONTAINER),
        );

        let hovered = hovered_item_index(menu_bounds, self.items, cursor);

        for (index, item) in self.items.iter().enumerate() {
            let row = item_bounds(menu_bounds, index);
            let is_hovered = item.enabled && hovered == Some(index);

            if is_hovered {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: row,
                        border: Border {
                            radius: 8.0.into(),
                            ..Border::default()
                        },
                        shadow: Shadow::default(),
                    },
                    Background::Color(M3_SURFACE_HIGHEST),
                );
            }

            let disabled_color = Color {
                a: 0.45,
                ..M3_ON_SURFACE_VARIANT
            };
            let icon_color = if !item.enabled {
                disabled_color
            } else if is_hovered {
                M3_PRIMARY
            } else {
                M3_ON_SURFACE_VARIANT
            };
            let text_color = if item.enabled {
                M3_ON_SURFACE
            } else {
                disabled_color
            };

            let icon_bounds = Rectangle {
                x: row.x + ROW_PAD_X,
                y: row.center_y() - ICON_SIZE * 0.5,
                width: ICON_SIZE,
                height: ICON_SIZE,
            };

            renderer.draw_svg(
                SvgPrimitive {
                    handle: item.icon.svg_handle(),
                    color: Some(icon_color),
                    rotation: Radians(0.0),
                    opacity: 1.0,
                },
                icon_bounds,
            );

            let text_x = icon_bounds.x + ICON_SIZE + ICON_TEXT_GAP;
            let text_width = (row.x + row.width - ROW_PAD_X - text_x).max(0.0);

            renderer.fill_text(
                Text {
                    content: item.label.clone(),
                    bounds: Size::new(text_width, row.height),
                    size: Pixels(13.0),
                    line_height: iced::widget::text::LineHeight::default(),
                    font: renderer.default_font(),
                    horizontal_alignment: Horizontal::Left,
                    vertical_alignment: Vertical::Center,
                    shaping: iced::widget::text::Shaping::Advanced,
                    wrapping: iced::widget::text::Wrapping::None,
                },
                Point::new(text_x, row.center_y()),
                text_color,
                row,
            );
        }
    }

    fn on_event(
        &mut self,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> event::Status {
        let menu_bounds = layout.bounds();

        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let prev = self.state.hovered_index;
                let next = hovered_item_index(menu_bounds, self.items, cursor);
                self.state.hovered_index = next;
                if cursor.is_over(menu_bounds) || prev != next {
                    return event::Status::Captured;
                }
                event::Status::Ignored
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(idx) = hovered_item_index(menu_bounds, self.items, cursor) {
                    let item = &self.items[idx];
                    if !item.enabled {
                        return event::Status::Captured;
                    }
                    match &item.action {
                        MenuAction::TextInput(cmd) => {
                            let cmd = *cmd;
                            self.execute_text_input_command(cmd, renderer, clipboard, shell);
                        }
                        MenuAction::Message {
                            message,
                            focus_child,
                        } => {
                            let msg = message.clone();
                            let should_focus = *focus_child;
                            if should_focus {
                                let child_layout = Layout::new(&self.child_node);
                                let mut ensure_focus = EnsureFocusOp;
                                self.child.as_widget().operate(
                                    self.child_tree,
                                    child_layout,
                                    renderer,
                                    &mut ensure_focus,
                                );
                                shell.request_redraw(window::RedrawRequest::NextFrame);
                            }
                            shell.publish(msg);
                        }
                    }
                    self.state.is_open = false;
                    self.state.hovered_index = None;
                    return event::Status::Captured;
                }

                // Close menu and swallow left click so underlying controls are not triggered.
                self.state.is_open = false;
                self.state.hovered_index = None;
                event::Status::Captured
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                if cursor.is_over(menu_bounds) {
                    return event::Status::Captured;
                }
                self.state.is_open = false;
                self.state.hovered_index = None;
                event::Status::Ignored
            }
            Event::Mouse(mouse::Event::WheelScrolled { .. }) => {
                self.state.is_open = false;
                self.state.hovered_index = None;
                event::Status::Ignored
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            }) => {
                self.state.is_open = false;
                self.state.hovered_index = None;
                event::Status::Captured
            }
            Event::Window(window::Event::Unfocused | window::Event::Resized(_)) => {
                self.state.is_open = false;
                self.state.hovered_index = None;
                event::Status::Ignored
            }
            _ => event::Status::Ignored,
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let menu_bounds = layout.bounds();
        if let Some(idx) = hovered_item_index(menu_bounds, self.items, cursor) {
            if self.items[idx].enabled {
                return mouse::Interaction::Pointer;
            }
        }
        mouse::Interaction::default()
    }
}

struct IsFocusedOp {
    focused: bool,
}

impl Operation for IsFocusedOp {
    fn container(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        operate_on_children: &mut dyn FnMut(&mut dyn Operation),
    ) {
        operate_on_children(self);
    }

    fn focusable(&mut self, state: &mut dyn Focusable, _id: Option<&widget::Id>) {
        if state.is_focused() {
            self.focused = true;
        }
    }
}

struct FocusAndMoveEndOp;

impl Operation for FocusAndMoveEndOp {
    fn container(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        operate_on_children: &mut dyn FnMut(&mut dyn Operation),
    ) {
        operate_on_children(self);
    }

    fn focusable(&mut self, state: &mut dyn Focusable, _id: Option<&widget::Id>) {
        state.focus();
    }

    fn text_input(&mut self, state: &mut dyn TextInputOperation, _id: Option<&widget::Id>) {
        state.move_cursor_to_end();
    }
}

struct EnsureFocusOp;

impl Operation for EnsureFocusOp {
    fn container(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        operate_on_children: &mut dyn FnMut(&mut dyn Operation),
    ) {
        operate_on_children(self);
    }

    fn focusable(&mut self, state: &mut dyn Focusable, _id: Option<&widget::Id>) {
        if !state.is_focused() {
            state.focus();
        }
    }
}

struct SelectAllOp;

impl Operation for SelectAllOp {
    fn container(
        &mut self,
        _id: Option<&widget::Id>,
        _bounds: Rectangle,
        operate_on_children: &mut dyn FnMut(&mut dyn Operation),
    ) {
        operate_on_children(self);
    }

    fn focusable(&mut self, state: &mut dyn Focusable, _id: Option<&widget::Id>) {
        state.focus();
    }

    fn text_input(&mut self, state: &mut dyn TextInputOperation, _id: Option<&widget::Id>) {
        state.select_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command_states(items: &[MenuItem<()>]) -> Vec<(TextInputCommand, bool)> {
        items
            .iter()
            .map(|item| match item.action {
                MenuAction::TextInput(cmd) => (cmd, item.enabled),
                MenuAction::Message { .. } => unreachable!(),
            })
            .collect()
    }

    #[test]
    fn items_for_regular_non_empty_input() {
        let items = build_text_input_items::<()>(false, false, ContextMenuLabels::default());
        assert_eq!(
            command_states(&items),
            vec![
                (TextInputCommand::Cut, true),
                (TextInputCommand::Copy, true),
                (TextInputCommand::Paste, true),
                (TextInputCommand::SelectAll, true),
            ]
        );
    }

    #[test]
    fn items_for_secure_non_empty_input() {
        let items = build_text_input_items::<()>(true, false, ContextMenuLabels::default());
        assert_eq!(
            command_states(&items),
            vec![
                (TextInputCommand::Paste, true),
                (TextInputCommand::SelectAll, true),
            ]
        );
    }

    #[test]
    fn items_for_regular_empty_input() {
        let items = build_text_input_items::<()>(false, true, ContextMenuLabels::default());
        assert_eq!(
            command_states(&items),
            vec![
                (TextInputCommand::Cut, false),
                (TextInputCommand::Copy, false),
                (TextInputCommand::Paste, true),
                (TextInputCommand::SelectAll, false),
            ]
        );
    }

    #[test]
    fn items_for_secure_empty_input() {
        let items = build_text_input_items::<()>(true, true, ContextMenuLabels::default());
        assert_eq!(
            command_states(&items),
            vec![
                (TextInputCommand::Paste, true),
                (TextInputCommand::SelectAll, false),
            ]
        );
    }

    #[test]
    fn overlay_position_clamping_near_viewport_edges() {
        let viewport = Size::new(1280.0, 720.0);
        let menu_size = Size::new(180.0, 144.0);

        let inside = clamp_menu_position(Point::new(200.0, 150.0), menu_size, viewport);
        assert_eq!(inside, Point::new(200.0, 150.0));

        let right_edge = clamp_menu_position(Point::new(1250.0, 100.0), menu_size, viewport);
        assert_eq!(right_edge.x, 1280.0 - 180.0 - EDGE_MARGIN);
        assert_eq!(right_edge.y, 100.0);
        assert!(right_edge.x + menu_size.width <= viewport.width);

        let bottom_right = clamp_menu_position(Point::new(1275.0, 715.0), menu_size, viewport);
        assert_eq!(bottom_right.x, 1280.0 - 180.0 - EDGE_MARGIN);
        assert_eq!(bottom_right.y, 720.0 - 144.0 - EDGE_MARGIN);
        assert!(bottom_right.x + menu_size.width <= viewport.width);
        assert!(bottom_right.y + menu_size.height <= viewport.height);

        let tiny_viewport = Size::new(100.0, 80.0);
        let clamped_tiny = clamp_menu_position(Point::new(50.0, 50.0), menu_size, tiny_viewport);
        assert_eq!(clamped_tiny, Point::new(0.0, 0.0));
    }

    #[test]
    fn clone_layout_node_preserves_children_and_absolute_bounds() {
        let leaf = layout::Node::new(Size::new(260.0, 18.0)).move_to(Point::new(10.0, 9.0));
        let root = layout::Node::with_children(Size::new(280.0, 36.0), vec![leaf])
            .move_to(Point::new(40.0, 50.0));
        let orig_layout = Layout::with_offset(Vector::new(100.0, 200.0), &root);

        let cloned_node = clone_layout_node(orig_layout, Point::ORIGIN);
        let cloned_layout = Layout::new(&cloned_node);

        assert_eq!(cloned_layout.bounds(), orig_layout.bounds());
        let orig_child = orig_layout.children().next().expect("orig child");
        let cloned_child = cloned_layout.children().next().expect("cloned child");
        assert_eq!(cloned_child.bounds(), orig_child.bounds());
    }
}
