//! The host supplies the full scroll extent. Only the viewport slice owns text runs.
use crate::dashboard::{self as d, ORDER_ROW_HEIGHT as H};
use rwg::{
    BehaviorCtx, BehaviorFrameCtx, BehaviorPaintCtx, Color, Point, Rect, TextRun,
    dom::NodeId,
    events::{Event, EventKind},
    gfx::{Corners, text_run},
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

struct Row {
    labels: [(TextRun, f32); 5],
    initials_x: f32,
    avatar: Color,
    pill: Color,
    width: f32,
    progress: f32,
}
fn rgb(value: u32) -> Color {
    Color::from_argb(0xff000000 | value)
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
        let Some(base) = ctx.style() else { return };
        let mut part = |tag| ctx.virtual_style(tag, &[]).unwrap_or_else(|| base.clone());
        self.palette =
            Some(["highlight", "divider", "rail", "fill"].map(|tag| part(tag).background_color));
        let styles = [
            part("number"),
            part("initials"),
            base.clone(),
            part("status"),
            part("amount"),
        ];
        // The customer name sits inside a centered flex box. Its top
        // rounds independently of the outer row's bottom border.
        let tops = styles.each_ref().map(|s| {
            let metrics = ctx.measure.font_metrics(s);
            (H - 1. - metrics.ascent - metrics.descent) * 0.5
        });
        for &i in &self.indices[self.range.clone()] {
            let o = &rows[i];
            let (bg, fg) = o.status.colors();
            let texts = [
                o.number_text(),
                o.initials.clone(),
                o.customer.clone(),
                o.status.label().into(),
                o.amount(),
            ];
            let labels = std::array::from_fn(|j| {
                let (width, align) = match j {
                    4 => (Some(d::SORT_WIDTH), 2),
                    _ => (None, 0),
                };
                let mut run = text_run(&styles[j], &texts[j], width, align);
                if j == 3 {
                    run.color = rgb(fg)
                }
                (run, tops[j] + if j == 2 { 1. } else { 0. })
            });
            self.visible.push(Row {
                labels,
                initials_x: ((d::AVATAR - ctx.measure.label_width(&o.initials, &styles[1])) * 0.5)
                    .round(),
                avatar: rgb(o.avatar),
                pill: rgb(bg),
                width: ctx
                    .measure
                    .label_width(o.status.label(), &styles[3])
                    .round()
                    + 22.,
                progress: (o.progress as f32 * d::PROGRESS_WIDTH / 100.).round(),
            });
        }
        ctx.request_paint_subtree();
    }
    pub(super) fn paint(&self, ctx: &mut BehaviorPaintCtx<'_>) {
        let Some([highlight, divider, rail, fill]) = self.palette else {
            return;
        };
        let b = ctx.content_box;
        let c = &mut ctx.canvas;
        for (i, row) in self.range.clone().zip(&self.visible) {
            let y = b.y + i as f32 * H;
            let mid = y + H * 0.5;
            if self.hovered == Some(i) {
                c.fill_rect(Rect::new(b.x, y, b.w, H), highlight)
            }
            c.fill_rect(Rect::new(b.x, y + H - 1., b.w, 1.), divider);
            c.fill_round_rect(
                Rect::new(b.x + d::COL_CUSTOMER, mid - 14., d::AVATAR, d::AVATAR),
                Corners::uniform(14.),
                row.avatar,
            );
            c.fill_round_rect(
                Rect::new(b.x + d::COL_STATUS, mid - 11., row.width, 22.),
                Corners::uniform(11.),
                row.pill,
            );
            for (w, color) in [(d::PROGRESS_WIDTH, rail), (row.progress, fill)] {
                c.fill_round_rect(
                    Rect::new(b.x + d::COL_PROGRESS, mid - 3., w, d::PROGRESS_HEIGHT),
                    Corners::uniform(3.),
                    color,
                );
            }
            let xs = [
                d::COL_ORDER,
                d::COL_CUSTOMER + row.initials_x,
                d::COL_CUSTOMER + 40.,
                d::COL_STATUS + 10.,
                b.w - 24. - d::SORT_WIDTH,
            ];
            for (x, (run, top)) in xs.into_iter().zip(&row.labels) {
                c.draw_text(Point::new(b.x + x, y + top), run);
            }
        }
    }
}
