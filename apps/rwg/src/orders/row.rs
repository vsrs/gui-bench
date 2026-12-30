//! Geometry and painting shared by real order elements and the virtual host.
use crate::dashboard::{self as d, ORDER_ROW_HEIGHT as H};
use rwg::{
    BehaviorFrameCtx, Color, Point, Rect, TextRun,
    css::ComputedStyle,
    gfx::{Canvas, Corners, text_run},
    layout::TextMeasure,
};
use std::rc::Rc;

pub(super) struct Row {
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

pub(super) struct Style {
    pub palette: [Color; 4],
    styles: [Rc<ComputedStyle>; 5],
    tops: [f32; 5],
}
impl Style {
    pub fn resolve(ctx: &mut BehaviorFrameCtx<'_>) -> Option<Self> {
        let base = ctx.style()?;
        let mut part = |tag| ctx.virtual_style(tag, &[]).unwrap_or_else(|| base.clone());
        let palette =
            ["highlight", "divider", "rail", "fill"].map(|tag| part(tag).background_color);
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

        Some(Self {
            palette,
            styles,
            tops,
        })
    }
    pub fn prepare(&self, measure: &mut dyn TextMeasure, o: &d::Order) -> Row {
        let Self { styles, tops, .. } = self;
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
        Row {
            labels,
            initials_x: ((d::AVATAR - measure.label_width(&o.initials, &styles[1])) * 0.5).round(),
            avatar: rgb(o.avatar),
            pill: rgb(bg),
            width: measure.label_width(o.status.label(), &styles[3]).round() + 22.,
            progress: (o.progress as f32 * d::PROGRESS_WIDTH / 100.).round(),
        }
    }
}
impl Row {
    pub fn paint(&self, c: &mut dyn Canvas, b: Rect, [_, divider, rail, fill]: [Color; 4]) {
        let y = b.y;
        let mid = y + H * 0.5;
        c.fill_rect(Rect::new(b.x, y + H - 1., b.w, 1.), divider);
        c.fill_round_rect(
            Rect::new(b.x + d::COL_CUSTOMER, mid - 14., d::AVATAR, d::AVATAR),
            Corners::uniform(14.),
            self.avatar,
        );
        c.fill_round_rect(
            Rect::new(b.x + d::COL_STATUS, mid - 11., self.width, 22.),
            Corners::uniform(11.),
            self.pill,
        );
        for (w, color) in [(d::PROGRESS_WIDTH, rail), (self.progress, fill)] {
            c.fill_round_rect(
                Rect::new(b.x + d::COL_PROGRESS, mid - 3., w, d::PROGRESS_HEIGHT),
                Corners::uniform(3.),
                color,
            );
        }
        let xs = [
            d::COL_ORDER,
            d::COL_CUSTOMER + self.initials_x,
            d::COL_CUSTOMER + 40.,
            d::COL_STATUS + 10.,
            b.w - 24. - d::SORT_WIDTH,
        ];
        for (x, (run, top)) in xs.into_iter().zip(&self.labels) {
            c.draw_text(Point::new(b.x + x, y + top), run);
        }
    }
}
