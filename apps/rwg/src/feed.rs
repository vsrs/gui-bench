//! Build the complete feed on navigation. The browser-style inline
//! formatting context handles wrapping, including during window resizes.
use crate::dashboard;
use rwg::{Behavior, BehaviorCtx, Document, dom::NodeId};

pub struct Feed(pub usize);

impl Behavior for Feed {
    fn attached(&mut self, node: NodeId, ctx: &mut BehaviorCtx<'_>) {
        let count = self.0;
        ctx.post(move |doc| {
            if doc.dom().get(node).is_none() {
                return;
            }
            for i in 0..count {
                let m = dashboard::message(i);
                let card = child(doc, node, "div", "card message");
                let avatar = child(doc, card, "span", "avatar");
                doc.set_attribute(avatar, "style", &format!("background:#{:06x}", m.avatar));
                doc.set_text(avatar, &m.initials);
                let author = child(doc, card, "strong", "");
                doc.set_text(author, &m.author);
                let time = child(doc, card, "span", "time");
                doc.set_text(time, &m.time);
                child(doc, card, "br", "");
                let body = child(doc, card, "span", "");
                doc.set_text(body, &m.body);
            }
        });
    }
}

fn child(doc: &mut Document, parent: NodeId, tag: &str, class: &str) -> NodeId {
    let node = doc.insert_element_before(parent, tag, None).unwrap();
    if !class.is_empty() {
        doc.set_attribute(node, "class", class);
    }
    node
}
