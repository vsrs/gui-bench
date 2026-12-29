use crate::dashboard as d;
use rwg::{Document, Value, events::EventKind, table::*};
use std::fmt::Write;

pub fn page() -> String {
    let mut html = String::from(
        r#"<div class="list"><div class="heading"><span>ORDER</span><span>CUSTOMER</span><span>STATUS</span><span>PROGRESS</span><button id="sort">AMOUNT</button></div><div id="port"><table header="none">"#,
    );
    // Both avatar and status repeat every eight source rows. Use named recipes
    // for the static styles and bind the varying values in the virtual body.
    for i in 0..d::AVATAR_COLORS.len() {
        let o = d::order(i);
        let (bg, fg) = o.status.colors();
        write!(html,r#"<template id="row{i}">
 <td field="number"></td>
 <td field="customer"><div class="customer"><span class="avatar" field="initials" style="background:#{:06x}"></span><span field="customer"></span></div></td>
 <td field="status"><span class="pill" field="status" style="background:#{bg:06x};color:#{fg:06x}"></span></td>
 <td field="progress"><input class="gauge" field="progress" max="100" readonly tabindex="-1"></td>
 <td field="amount" sortable></td></template>"#,o.avatar).unwrap();
    }
    html.push_str("<tbody virtual></tbody></table></div></div>");
    html
}
struct Orders {
    indices: Vec<u32>,
    sorted: bool,
    sink: Option<DataSink>,
}
impl DataSource for Orders {
    fn schema(&self) -> Vec<SourceColumn> {
        [
            "number", "customer", "status", "progress", "amount", "initials",
        ]
        .into_iter()
        .map(|id| SourceColumn {
            id: id.into(),
            label: id.into(),
            capabilities: ColumnCapabilities {
                sortable: id == "amount",
                ..Default::default()
            },
        })
        .collect()
    }
    fn attach(&mut self, sink: DataSink) {
        sink.info(SourceInfo {
            view: 0,
            revision: 1,
            row_count: Some(self.indices.len() as u64),
        })
        .unwrap();
        self.sink = Some(sink);
    }
    fn request(&mut self, r: RowsRequest) {
        let sorted = !r.query.sort.is_empty();
        let count = self.indices.len();
        if sorted != self.sorted {
            self.indices = d::list_order(count, sorted);
            self.sorted = sorted;
        }
        let start = (r.range.start as usize).min(count);
        let end = (r.range.end as usize).min(count);
        let blocks = self.indices[start..end]
            .iter()
            .map(|&index| {
                let o = d::order(index as usize);
                let data = Value::Map(
                    [
                        ("number", o.number_text()),
                        ("amount", o.amount()),
                        ("customer", o.customer),
                        ("initials", o.initials),
                        ("status", o.status.label().into()),
                        ("progress", o.progress.to_string()),
                    ]
                    .into_iter()
                    .map(|(key, value)| (Value::string(key), Value::string(value)))
                    .collect(),
                );
                RowsBlock {
                    template: format!("row{}", index as usize % d::AVATAR_COLORS.len())
                        .as_str()
                        .into(),
                    rows: vec![RowData::new(RowId(u64::from(index) + 1), data)],
                }
            })
            .collect();
        let sink = self.sink.as_ref().unwrap();
        sink.info(SourceInfo {
            view: r.view,
            revision: r.revision,
            row_count: Some(count as u64),
        })
        .unwrap();
        sink.rows(RowsReply {
            id: r.id,
            view: r.view,
            revision: r.revision,
            start: start as u64,
            blocks,
            reached_end: end == count,
        })
        .unwrap();
    }
}

pub fn bind(doc: &mut Document, count: usize) {
    let node = doc.query("table").unwrap();
    let table = doc
        .bind_table(
            node,
            Orders {
                indices: d::list_order(count, false),
                sorted: false,
                sink: None,
            },
        )
        .unwrap();
    let button = doc.query("#sort").unwrap();
    doc.on(button, EventKind::Click, move |ctx, _| {
        ctx.post(move |doc| {
            let mut q = table.query(doc).unwrap();
            let sorted = q.sort.is_empty();
            q.sort.clear();
            if sorted {
                q.sort.push(Sort {
                    column: "amount".into(),
                    descending: true,
                });
            }
            table.set_query(doc, q).unwrap();
            doc.set_attribute(button, "class", if sorted { "sorted" } else { "" });
        })
    });
}
