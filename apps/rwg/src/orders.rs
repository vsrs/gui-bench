//! Native order views share the same query and row identities.
use crate::dashboard as d;
use rwg::{Behavior, BehaviorCtx, Value, dom::NodeId};
use std::rc::Rc;

#[cfg(not(feature = "virtual-parts"))]
mod elements;
#[cfg(feature = "virtual-parts")]
mod parts;
mod row;

pub fn install(count: usize) {
    // Share immutable data across page switches, as the JS store does.
    let rows: Rc<[d::Order]> = d::orders(count).into();
    #[cfg(not(feature = "virtual-parts"))]
    elements::install(rows.clone());
    rwg::register_behavior("orders", move |_| Orders {
        rows: rows.clone(),
        view: Default::default(),
    });
}

struct Orders {
    rows: Rc<[d::Order]>,
    #[cfg(not(feature = "virtual-parts"))]
    view: elements::View,
    #[cfg(feature = "virtual-parts")]
    view: parts::View,
}

impl Orders {
    fn update(
        &mut self,
        node: NodeId,
        ctx: &mut BehaviorCtx<'_>,
        mask: i32,
        search: &str,
        sorted: bool,
    ) {
        let shown = std::array::from_fn(|i| mask & (1 << i) != 0);
        let mut indices: Vec<_> = (0..self.rows.len())
            .filter(|&i| d::visible(&self.rows[i], &shown, search))
            .collect();
        if sorted {
            indices.sort_by_key(|&i| std::cmp::Reverse(self.rows[i].cents));
        }
        self.view.update(node, ctx, &self.rows, indices);
    }
}

impl Behavior for Orders {
    fn attached(&mut self, node: NodeId, ctx: &mut BehaviorCtx<'_>) {
        let attr = |name| ctx.dom().get_attribute(node, name).unwrap_or_default();
        let mask = attr("data-mask").parse().unwrap_or(15);
        let search = attr("data-search").to_owned();
        let sorted = attr("data-sorted") == "1";
        self.update(node, ctx, mask, &search, sorted);
    }
    fn invoke(
        &mut self,
        node: NodeId,
        method: &str,
        args: &[Value],
        ctx: &mut BehaviorCtx<'_>,
    ) -> Option<Result<Value, String>> {
        if method != "updateOrders" {
            return None;
        }
        if let [mask, query, sort] = args
            && let (Some(mask), Some(query), Some(sort)) =
                (mask.as_i32(), query.as_str(), sort.as_bool())
        {
            self.update(node, ctx, mask, query, sort);
            return Some(Ok(Value::Undefined));
        }
        Some(Err("updateOrders expects mask, query and sort flag".into()))
    }
    #[cfg(feature = "virtual-parts")]
    fn on_event(
        &mut self,
        node: NodeId,
        event: &mut rwg::events::Event,
        ctx: &mut BehaviorCtx<'_>,
    ) {
        self.view.event(node, event, ctx);
    }
    #[cfg(feature = "virtual-parts")]
    fn style_changed(&mut self, _: NodeId, _: &mut BehaviorCtx<'_>) {
        self.view.palette = None;
    }
    #[cfg(feature = "virtual-parts")]
    fn on_frame(&mut self, ctx: &mut rwg::BehaviorFrameCtx<'_>) {
        self.view.frame(ctx, &self.rows);
    }
    #[cfg(feature = "virtual-parts")]
    fn paint(&self, ctx: &mut rwg::BehaviorPaintCtx<'_>) {
        self.view.paint(ctx);
    }
}
