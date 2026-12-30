//! Each matching order has its own layout box, hover state and paint commands.
//! Its immutable labels survive sorting with the DOM element.
use super::row::{Row, Style};
use crate::dashboard as d;
use rwg::{
    Behavior, BehaviorCtx, BehaviorFrameCtx, BehaviorPaintCtx, Document, dom::NodeId, gfx::Corners,
};
use std::{
    cell::{OnceCell, RefCell},
    rc::Rc,
};

#[derive(Default)]
pub(super) struct View(Rc<RefCell<Vec<Option<NodeId>>>>);

impl View {
    pub(super) fn update(
        &mut self,
        host: NodeId,
        ctx: &mut BehaviorCtx<'_>,
        rows: &Rc<[d::Order]>,
        indices: Vec<usize>,
    ) {
        let slots = self.0.clone();
        let rows = rows.clone();
        ctx.post(move |doc| {
            if doc.dom().get(host).is_none() {
                return;
            }
            let mut slots = slots.borrow_mut();
            let mut next = vec![None; rows.len()];
            for &i in &indices {
                next[i] = slots.get_mut(i).and_then(Option::take);
            }
            for &id in slots.iter().flatten() {
                doc.remove(id);
            }
            let mut anchor = None;
            for &i in indices.iter().rev() {
                let row = if let Some(id) = next[i]
                    && doc.move_child_before(host, id, anchor)
                {
                    id
                } else {
                    create_row(doc, host, anchor, &rows[i], i)
                };
                next[i] = Some(row);
                anchor = Some(row);
            }

            *slots = next;
        });
    }
}

fn create_row(
    doc: &mut Document,
    host: NodeId,
    before: Option<NodeId>,
    o: &d::Order,
    index: usize,
) -> NodeId {
    let node = doc
        .insert_element_before(host, "order-item", before)
        .unwrap();
    doc.set_attribute(node, "class", "row");
    doc.set_attribute(node, "key", &o.number_text());
    doc.set_attribute(node, "data-index", &index.to_string());
    doc.set_attribute(
        node,
        "aria-label",
        &format!(
            "{} {} {} {}% {}",
            o.number_text(),
            o.customer,
            o.status.label(),
            o.progress,
            o.amount()
        ),
    );
    node
}

pub(super) fn install(orders: Rc<[d::Order]>) {
    // Part styles and font sizes are constant throughout this dashboard.
    // Resolve them once, separately from the row's CSS hover background.
    let style = Rc::new(OnceCell::new());
    rwg::register_behavior("order-item", move |_| Item {
        orders: orders.clone(),
        style: style.clone(),
        prepared: None,
    });
}

struct Item {
    orders: Rc<[d::Order]>,
    style: Rc<OnceCell<Style>>,
    prepared: Option<Row>,
}

impl Behavior for Item {
    fn on_frame(&mut self, ctx: &mut BehaviorFrameCtx<'_>) {
        if self.prepared.is_some() {
            return;
        }
        let Some(order) = ctx
            .dom()
            .get_attribute(ctx.node, "data-index")
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|i| self.orders.get(i))
        else {
            return;
        };
        if self.style.get().is_none()
            && let Some(style) = Style::resolve(ctx)
        {
            let _ = self.style.set(style);
        }
        if let Some(style) = self.style.get() {
            self.prepared = Some(style.prepare(ctx.measure, order));
        }
    }
    fn paint(&self, ctx: &mut BehaviorPaintCtx<'_>) {
        if let (Some(row), Some(style)) = (&self.prepared, self.style.get()) {
            // Text runs have no backend-independent ink bounds. A row clip
            // lets damage replay skip off-screen labels before shaping them.
            ctx.canvas.push_clip_rect(ctx.content_box, Corners::ZERO);
            row.paint(ctx.canvas, ctx.content_box, style.palette);
            ctx.canvas.pop_clip();
        }
    }
}
