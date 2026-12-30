//! A fixed-size label. The accessible name and painted value share one source.
use rwg::{
    Behavior, BehaviorCtx, BehaviorFrameCtx, BehaviorPaintCtx, Point, dom::NodeId, gfx::text_run,
};

#[derive(Default)]
pub struct Metric {
    leading: f32,
}

impl Behavior for Metric {
    fn attribute_changed(
        &mut self,
        node: NodeId,
        name: &str,
        _: Option<&str>,
        _: Option<&str>,
        ctx: &mut BehaviorCtx<'_>,
    ) {
        if name == "aria-label" {
            ctx.request_paint_subtree(node);
        }
    }

    fn on_frame(&mut self, ctx: &mut BehaviorFrameCtx<'_>) {
        if let Some(style) = ctx.style() {
            let font = ctx.measure.font_metrics(&style);
            // Match vertical centering in an ordinary inline line box.
            self.leading = (style.line_height_px() - font.ascent - font.descent).max(0.) * 0.5;
        }
    }

    fn paint(&self, ctx: &mut BehaviorPaintCtx<'_>) {
        if let Some(value) = ctx.dom.get_attribute(ctx.node, "aria-label") {
            let b = ctx.content_box;
            let run = text_run(ctx.style, value, None, 0);
            ctx.canvas
                .draw_text(Point::new(b.x, b.y + self.leading), &run);
        }
    }
}
