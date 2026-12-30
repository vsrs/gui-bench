use crate::dashboard as d;
use rwg::{BehaviorCtx, Document, dom::NodeId};
use std::{cell::RefCell, rc::Rc};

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
                    create_row(doc, host, anchor, &rows[i])
                };
                next[i] = Some(row);
                anchor = Some(row);
            }

            *slots = next;
        });
    }
}
fn child(doc: &mut Document, parent: NodeId, tag: &str, class: &str) -> NodeId {
    let n = doc.insert_element_before(parent, tag, None).unwrap();
    if !class.is_empty() {
        doc.set_attribute(n, "class", class);
    }
    n
}
fn create_row(doc: &mut Document, host: NodeId, before: Option<NodeId>, o: &d::Order) -> NodeId {
    let row = doc.insert_element_before(host, "div", before).unwrap();
    doc.set_attribute(row, "class", "row");
    doc.set_attribute(row, "key", &o.number_text());
    let id = child(doc, row, "span", "");
    doc.set_text(id, &o.number_text());
    let customer = child(doc, row, "div", "customer");
    let avatar = child(doc, customer, "span", "avatar");
    doc.set_attribute(avatar, "style", &format!("background:#{:06x}", o.avatar));
    doc.set_text(avatar, &o.initials);
    let name = child(doc, customer, "span", "");
    doc.set_text(name, &o.customer);
    let status = child(doc, row, "div", "");
    let pill = child(doc, status, "span", "pill");
    let (bg, fg) = o.status.colors();
    doc.set_attribute(
        pill,
        "style",
        &format!("background:#{bg:06x};color:#{fg:06x}"),
    );
    doc.set_text(pill, o.status.label());
    let progress = child(doc, row, "div", "");
    let track = child(doc, progress, "div", "track");
    let fill = child(doc, track, "div", "");
    doc.set_attribute(fill, "style", &format!("width:{}%", o.progress));
    let amount = child(doc, row, "strong", "");
    doc.set_text(amount, &o.amount());
    row
}
