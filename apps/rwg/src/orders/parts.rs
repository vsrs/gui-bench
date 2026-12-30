//! The host supplies the full scroll extent. Only the viewport slice owns text runs.
use super::row::{Row, Style};
use crate::dashboard::{self as d, ORDER_ROW_HEIGHT as H};
use rwg::{
    BehaviorCtx, BehaviorFrameCtx, BehaviorPaintCtx, Color, Point, Rect,
    dom::NodeId,
    events::{Event, EventKind},
};
use std::{ops::Range, rc::Rc};

#[derive(Default)]
pub(super) struct View {
    indices: Vec<usize>,
    pointer: Option<Point>,
    hovered: Option<usize>,
    range: Range<usize>,
    visible: Vec<Row>,
    pub(super) palette: Option<[Color; 4]>,
}

impl View {
    pub(super) fn update(
        &mut self,
        host: NodeId,
        ctx: &mut BehaviorCtx<'_>,
        _: &Rc<[d::Order]>,
        indices: Vec<usize>,
    ) {
        if self.indices.len() != indices.len() {
            // Attachment runs during restyle. Commit the new extent afterwards.
            let extent = format!("height:{}px", indices.len() as f32 * H);
            ctx.post(move |doc| {
                if doc.dom().get(host).is_some() {
                    doc.set_attribute(host, "style", &extent);
                }
            });
        }
        self.indices = indices;
        self.palette = None;
        ctx.request_paint_subtree(host);
    }
    fn row_at(b: Rect, point: Option<Point>) -> Option<usize> {
        point
            .filter(|&p| b.contains(p))
            .map(|p| ((p.y - b.y) / H) as usize)
    }
    pub(super) fn event(&mut self, node: NodeId, event: &Event, ctx: &mut BehaviorCtx<'_>) {
        match event.kind() {
            Some(EventKind::MouseMove | EventKind::MouseEnter) => {
                self.pointer = event.mouse().map(|m| m.pos)
            }
            Some(EventKind::MouseLeave) => self.pointer = None,
            _ => return,
        }
        // Movement within a single host can leave all CSS states unchanged.
        // Schedule the frame here, even when the document was idle.
        let hovered = ctx
            .content_box(node)
            .and_then(|b| Self::row_at(b, self.pointer.map(|p| ctx.document_point(node, p))));
        if self.hovered != hovered {
            self.hovered = hovered;
            ctx.request_paint_subtree(node);
        }
    }
    pub(super) fn frame(&mut self, ctx: &mut BehaviorFrameCtx<'_>, rows: &[d::Order]) {
        let Some(b) = ctx.viewport_content_box() else {
            return;
        };
        // A scroll can move a different order underneath a stationary pointer.
        let hovered = Self::row_at(b, self.pointer);
        if self.hovered != hovered {
            self.hovered = hovered;
            ctx.request_paint_subtree();
        }
        let start = ((-b.y / H).floor() as usize).min(self.indices.len());
        let end = (((ctx.viewport().h - b.y) / H).ceil() as usize).min(self.indices.len());
        let range = start..end;
        if self.range == range && self.palette.is_some() {
            return;
        }
        self.range = range;
        self.visible.clear();
        let Some(style) = Style::resolve(ctx) else {
            return;
        };
        self.palette = Some(style.palette);
        for &i in &self.indices[self.range.clone()] {
            self.visible.push(style.prepare(ctx.measure, &rows[i]));
        }
        ctx.request_paint_subtree();
    }
    pub(super) fn paint(&self, ctx: &mut BehaviorPaintCtx<'_>) {
        let Some(palette) = self.palette else {
            return;
        };
        let b = ctx.content_box;
        let c = &mut *ctx.canvas;
        for (i, row) in self.range.clone().zip(&self.visible) {
            let y = b.y + i as f32 * H;
            if self.hovered == Some(i) {
                c.fill_rect(Rect::new(b.x, y, b.w, H), palette[0])
            }
            row.paint(c, Rect::new(b.x, y, b.w, H), palette);
        }
    }
}
