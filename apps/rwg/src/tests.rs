use super::*;
use rwg::{
    Document, Size,
    events::{Modifiers, MouseButton},
};
fn pump(doc: &mut Document) {
    let mut text = rwg::linux::Text::default();
    for _ in 0..12 {
        doc.pump(&mut text);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}
fn click(doc: &mut Document, x: f32, y: f32) {
    let point = rwg::Point::new(x, y);
    doc.pointer_moved(point, Modifiers::default(), 0);
    doc.pointer_down(point, MouseButton::Left, Modifiers::default());
    doc.pointer_up(point, MouseButton::Left, Modifiers::default());
    pump(doc);
}
fn first(doc: &Document, selector: &str) -> String {
    doc.dom().text_content(doc.query(selector).unwrap())
}
fn metric_value(doc: &Document) -> String {
    #[cfg(not(feature = "native"))]
    return first(doc, ".metric strong");
    #[cfg(feature = "native")]
    {
        let labels = doc.query_all(".metric strong");
        assert_eq!(labels.len(), dashboard::KPI_COUNT);
        let dom = doc.dom();
        let value = |node| dom.get_attribute(node, "aria-label").unwrap();
        // The dashboard values repeat after 97 live ticks.
        assert!((0..=97).any(|tick| {
            labels
                .iter()
                .enumerate()
                .all(|(k, &node)| dashboard::kpi_value(k, tick) == value(node))
        }));
        for &node in &labels {
            assert!(doc.display_list().cmds().iter().any(|cmd| matches!(
                cmd, rwg::gfx::DrawCmd::Text { run, .. } if &*run.text == value(node)
            )));
        }
        value(labels[0]).to_owned()
    }
}
fn row_count(doc: &Document) -> usize {
    #[cfg(feature = "virtual-parts")]
    {
        assert!(doc.query(".row").is_none());
        let h = doc.box_of(doc.query("order-rows").unwrap()).unwrap().h;
        assert_eq!(h % dashboard::ORDER_ROW_HEIGHT, 0.);
        (h / dashboard::ORDER_ROW_HEIGHT) as usize
    }
    #[cfg(not(feature = "virtual-parts"))]
    {
        if let Some(id) = doc.query(".row") {
            assert_eq!(doc.box_of(id).unwrap().h, dashboard::ORDER_ROW_HEIGHT);
        }
        doc.query_all(".row").len()
    }
}
fn first_amount(doc: &Document) -> String {
    #[cfg(feature = "native")]
    return doc
        .display_list()
        .cmds()
        .iter()
        .find_map(|cmd| match cmd {
            rwg::gfx::DrawCmd::Text { origin, run }
                if origin.y >= 596. && run.text.starts_with('$') =>
            {
                Some(run.text.to_string())
            }
            _ => None,
        })
        .expect("visible amount");
    #[cfg(not(feature = "native"))]
    first(doc, ".row strong")
}
struct Diagnostics;
impl rwg::DiagnosticSink for Diagnostics {
    fn emit(&self, d: &rwg::Diagnostic) {
        assert!(d.level < rwg::DiagnosticLevel::Warn, "{d:?}");
    }
}
fn check(s: Scenario) {
    rwg::set_diagnostics(Diagnostics);
    open(s, true)
        .with_document(|doc| {
            assert_eq!(doc.title_chrome_mode().is_some(), cfg!(target_os = "linux"));
            let size = Size::new(1280., 800.);
            doc.set_viewport(size);
            pump(doc);
            if std::env::var_os("RWG_SNAPSHOT").is_some() {
                let shot = rwg::linux::snapshot(doc, size, 1.).unwrap();
                std::fs::write(format!("target/{}.rgba", s.title()), shot.rgba).unwrap();
            }
            match s {
                Scenario::App { count } => {
                    assert_eq!(row_count(doc), count);
                    #[cfg(not(feature = "virtual-parts"))]
                    let row = doc.box_of(doc.query(".row").unwrap()).unwrap();
                    #[cfg(feature = "virtual-parts")]
                    let row = doc.box_of(doc.query("order-rows").unwrap()).unwrap();
                    assert_eq!((row.x, row.y, row.w), (264., 596., 992.));
                    assert_eq!(first_amount(doc), "$10.00");
                    #[cfg(all(feature = "native", not(feature = "virtual-parts")))]
                    {
                        let last = *doc.query_all(".row").last().unwrap();
                        let order = dashboard::order(count - 1);
                        let dom = doc.dom();
                        assert!(dom.get_attribute(last, "aria-label").unwrap().contains(&order.customer));
                        assert_eq!(doc.box_of(last).unwrap().y, row.y + (count - 1) as f32 * row.h);
                        // The off-screen row is in the display list before any scroll.
                        let number = order.number_text();
                        assert!(doc.display_list().cmds().iter().any(|cmd| matches!(
                            cmd, rwg::gfx::DrawCmd::Text { run, .. } if &*run.text == number.as_str()
                        )));
                    }
                    #[cfg(feature = "virtual-parts")]
                    {
                        doc.pointer_moved(rwg::Point::new(760., 620.), Modifiers::default(), 0);
                        pump(doc);
                        assert!(!doc.needs_pump());
                        doc.pointer_moved(rwg::Point::new(760., 674.), Modifiers::default(), 0);
                        assert!(doc.needs_pump());
                        pump(doc);
                        let port = doc.query("#content").unwrap();
                        let end = dashboard::order(count - 1).number_text();
                        let visible = |doc: &Document| {
                            doc.display_list().cmds().iter().any(|cmd|
                            matches!(cmd,rwg::gfx::DrawCmd::Text{run,..} if run.text.as_ref()==end)
                        )
                        };
                        assert!(!visible(doc));
                        doc.scroll_by(port, 0., 10000.);
                        pump(doc);
                        assert!(visible(doc));
                        doc.scroll_by(port, 0., -10000.);
                        pump(doc);
                        assert!(!visible(doc));
                        assert_eq!(first_amount(doc), "$10.00");
                    }
                    click(doc, 996., 32.);
                    assert!(doc.query("#spinner.on").is_some());
                    std::thread::sleep(std::time::Duration::from_millis(115));
                    pump(doc);
                    assert_ne!(metric_value(doc), dashboard::KPIS[0].value);
                    click(doc, 996., 32.);
                    assert_eq!(metric_value(doc), dashboard::KPIS[0].value);
                    click(doc, 1216., 426.);
                    assert_eq!(doc.query_all(".plot:not(.hidden) .prev").len(), 24);
                    click(doc, 1216., 426.);
                    assert!(doc.query(".plot:not(.hidden) .prev").is_none());
                    click(doc, 949., 384.);
                    assert!(row_count(doc) < count);
                    click(doc, 949., 384.);
                    assert_eq!(row_count(doc), count);
                    #[cfg(all(feature = "native", not(feature = "virtual-parts")))]
                    let original_rows = doc.query_all(".row");
                    click(doc, 1202., 574.);
                    #[cfg(all(feature = "native", not(feature = "virtual-parts")))]
                    {
                        let sorted_rows = doc.query_all(".row");
                        assert_ne!(original_rows, sorted_rows);
                        assert_eq!(original_rows.len(), sorted_rows.len());
                        assert!(original_rows.iter().all(|id| sorted_rows.contains(id)));
                    }
                    assert!(doc.query("#sort.sorted").is_some());
                    assert_eq!(
                        first_amount(doc),
                        dashboard::arranged(dashboard::orders(count), true)[0].amount()
                    );
                    click(doc, 816., 32.);
                    doc.text_input("zzz");
                    pump(doc);
                    assert_eq!(row_count(doc), 0);
                    click(doc, 1074., 498.);
                    assert_eq!(row_count(doc), count);
                    click(doc, 1148., 32.);
                    assert!(doc.query("#menu.open").is_some());
                    click(doc, 1148., 32.);
                    click(doc, 120., 364.);
                    let cards = doc.query_all(".message");
                    assert_eq!(cards.len(), count);
                    assert!(doc.query("orders-card").is_none());
                    let first_card = doc.box_of(cards[0]).unwrap();
                    // The author and time share one line. The first body fits one more.
                    assert_eq!(first_card.h, 2. * (dashboard::MESSAGE_PADDING.0 + dashboard::MESSAGE_LINE));
                    assert_eq!(first(doc, ".message .time"), dashboard::message(0).time);
                    assert!(doc.dom().text_content(cards[count - 1]).trim_end().ends_with(&dashboard::message(count - 1).body));
                    doc.set_viewport(Size::new(720., 600.));
                    pump(doc);
                    assert!(doc.box_of(cards[0]).unwrap().h > first_card.h);
                    doc.set_viewport(size);
                    pump(doc);
                    assert_eq!(doc.box_of(cards[0]).unwrap(), first_card);
                    click(doc, 120., 100.);
                    assert!(doc.query(".message").is_none());
                    assert_eq!(row_count(doc), count);
                    assert_eq!(first_amount(doc), "$10.00");
                }
                Scenario::List { count } => {
                    let row = doc.box_of(doc.query("tbody tr").unwrap()).unwrap();
                    assert_eq!((row.y, row.h), (44., 52.));
                    assert!((1..512).contains(&doc.query_all("tbody tr").len()));
                    click(doc, 1226., 22.);
                    assert!(doc.query("#sort.sorted").is_some());
                    assert_eq!(
                        first(doc, "tbody td"),
                        dashboard::order(dashboard::list_order(count, true)[0] as usize)
                            .number_text()
                    );
                    click(doc, 1226., 22.);
                    assert_eq!(first(doc, "tbody td"), "#10200");
                    let port = doc.query("#port").unwrap();
                    doc.scroll_by(port, 0., 1500.);
                    pump(doc);
                    assert!(doc.scroll_offset(port).y > 0.);
                    assert!(doc.query_all("tbody tr").len() < 512);
                }
            }
        })
        .unwrap()
}
#[test]
fn dashboard_input() {
    check(Scenario::App { count: 30 })
}
#[test]
fn virtual_rows() {
    check(Scenario::List { count: 10000 })
}

#[test]
fn logical_client_size_for_manual_and_benchmark_windows() {
    for scenario in [Scenario::App { count: 30 }, Scenario::List { count: 30 }] {
        for benchmark in [false, true] {
            open(scenario, benchmark)
                .with_document(|doc| {
                    let limits = Size::new(1920., 1080.);
                    let size = doc.content_size(&mut rwg::CrudeText, limits);
                    assert_eq!(size.width, Some(dashboard::WINDOW.0));
                    assert_eq!(size.height, Some(dashboard::WINDOW.1));
                })
                .unwrap();
        }
    }
}

#[test]
fn manual_window_uses_desktop_title() {
    let s = Scenario::App { count: 30 };
    open(s, false)
        .with_document(|doc| {
            assert_eq!(doc.title().as_deref(), Some(s.title()));
            assert!(doc.title_chrome_mode().is_none());
        })
        .unwrap();
}

#[test]
fn switches_show_keyboard_focus_on_the_visible_track() {
    use rwg::events::{Code, NamedKey};
    rwg::set_diagnostics(Diagnostics);
    open(Scenario::App { count: 30 }, true)
        .with_document(|doc| {
            doc.set_viewport(Size::new(1280., 800.));
            pump(doc);
            let mods = Modifiers::default();
            for (id, track) in [
                ("#live", "header .switch i"),
                ("#compare", ".compare .switch i"),
            ] {
                let input = doc.query(id).unwrap();
                let ring = |doc: &Document| {
                    doc.computed_style(doc.query(track).unwrap())
                        .unwrap()
                        .rare()
                        .outline_width
                };
                let normal = ring(doc);
                for _ in 0..24 {
                    doc.key_down(NamedKey::Tab, Code::Tab, mods, false);
                    doc.key_up(NamedKey::Tab, Code::Tab, mods);
                    doc.pump(&mut rwg::CrudeText);
                    if doc.focused() == Some(input) {
                        break;
                    }
                }
                assert_eq!(doc.focused(), Some(input), "{id}");
                pump(doc);
                assert_eq!(ring(doc), 2., "{id}");
                doc.key_down(' ', Code::Space, mods, false);
                doc.key_up(' ', Code::Space, mods);
                pump(doc);
                assert_eq!(doc.query(&format!("{id}:checked")), Some(input));
                assert_eq!(ring(doc), 2.);
                if std::env::var_os("RWG_SNAPSHOT").is_some() {
                    let shot = rwg::linux::snapshot(doc, Size::new(1280., 800.), 1.).unwrap();
                    std::fs::write(format!("target/focus-{}.rgba", &id[1..]), shot.rgba).unwrap();
                }
                doc.key_down(NamedKey::Tab, Code::Tab, mods, false);
                doc.key_up(NamedKey::Tab, Code::Tab, mods);
                pump(doc);
                assert_eq!(ring(doc), normal);
            }
        })
        .unwrap();
}

#[test]
fn export_menu_consumes_the_first_outside_press() {
    rwg::set_diagnostics(Diagnostics);
    open(Scenario::App { count: 30 }, true)
        .with_document(|doc| {
            doc.set_viewport(Size::new(dashboard::WINDOW.0, dashboard::WINDOW.1));
            pump(doc);
            let export = doc.query("#export").unwrap();
            let search = doc.query("#search").unwrap();
            for (x, y) in [
                (816., 32.),   // search
                (949., 384.),  // filter
                (1202., 574.), // sort
                (760., 620.),  // order row
                (120., 364.),  // messages
                (500., 32.),   // empty header
            ] {
                click(doc, 1148., 32.);
                assert!(doc.query("#menu.open").is_some());
                click(doc, x, y);
                assert!(doc.query("#menu.open").is_none(), "outside at {x},{y}");
                assert_eq!(doc.focused(), Some(export));
                assert!(doc.query(".message").is_none());
                assert_eq!(row_count(doc), 30);
                assert!(doc.query("#sort.sorted").is_none());
            }
            click(doc, 816., 32.);
            assert_eq!(doc.focused(), Some(search));
            click(doc, 1202., 574.);
            assert!(doc.query("#sort.sorted").is_some());
        })
        .unwrap();
}

#[test]
fn export_menu_visibility_and_focus() {
    use rwg::events::{Code, NamedKey};
    rwg::set_diagnostics(Diagnostics);
    open(Scenario::App { count: 30 }, true)
        .with_document(|doc| {
            doc.set_viewport(Size::new(1280., 800.));
            pump(doc);
            let item = doc.query("#menu button").unwrap();
            let button = doc.query("#export").unwrap();
            let sort = doc.query("#sort").unwrap();
            let at = rwg::Point::new(1148., 75.);
            let behind = doc.hit_test(at);
            assert_ne!(behind, Some(item));
            let tab_after_sort = |doc: &mut Document| {
                doc.set_focus(Some(sort), true);
                doc.key_down(NamedKey::Tab, Code::Tab, Modifiers::default(), false);
                doc.key_up(NamedKey::Tab, Code::Tab, Modifiers::default());
                pump(doc);
                doc.focused()
            };
            let next = tab_after_sort(doc);
            assert_ne!(next, Some(item));
            click(doc, 1148., 32.);
            let buttons = doc.query_all("#menu button");
            assert_eq!(buttons.len(), dashboard::MENU_ITEMS.len());
            for (i, &id) in buttons.iter().enumerate() {
                let y = dashboard::MENU_Y
                    + dashboard::MENU_PADDING
                    + (i as f32 + 0.5) * dashboard::MENU_ITEM_HEIGHT;
                assert_eq!(doc.hit_test(rwg::Point::new(at.x, y)), Some(id));
                assert_eq!(doc.box_of(id).unwrap().h, dashboard::MENU_ITEM_HEIGHT);
            }
            assert_eq!(tab_after_sort(doc), Some(item));
            // The final item must be independently clickable.
            click(doc, at.x, at.y + 2. * dashboard::MENU_ITEM_HEIGHT);
            assert_eq!(doc.focused(), Some(button));
            assert_eq!(doc.hit_test(at), behind);
            assert_eq!(tab_after_sort(doc), next);
        })
        .unwrap();
}
