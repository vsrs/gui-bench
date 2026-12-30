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
            assert!(doc.title_chrome_mode().is_some());
            let size = Size::new(1280., 800.);
            doc.set_viewport(size);
            pump(doc);
            if std::env::var_os("RWG_SNAPSHOT").is_some() {
                let shot = rwg::linux::snapshot(doc, size, 1.).unwrap();
                std::fs::write(format!("target/{}.rgba", s.title()), shot.rgba).unwrap();
            }
            match s {
                Scenario::App { count } => {
                    assert_eq!(doc.query_all(".row").len(), count);
                    let row = doc.box_of(doc.query(".row").unwrap()).unwrap();
                    assert_eq!((row.x, row.y, row.w, row.h), (264., 596., 992., 52.));
                    assert_eq!(first(doc, ".row strong"), "$10.00");
                    click(doc, 996., 32.);
                    assert!(doc.query("#spinner.on").is_some());
                    std::thread::sleep(std::time::Duration::from_millis(115));
                    pump(doc);
                    assert_ne!(first(doc, ".metric strong"), dashboard::KPIS[0].value);
                    click(doc, 996., 32.);
                    assert_eq!(first(doc, ".metric strong"), dashboard::KPIS[0].value);
                    click(doc, 1216., 426.);
                    assert_eq!(doc.query_all(".plot:not(.hidden) .prev").len(), 24);
                    click(doc, 1216., 426.);
                    assert!(doc.query(".plot:not(.hidden) .prev").is_none());
                    click(doc, 949., 384.);
                    assert!(doc.query_all(".row").len() < count);
                    click(doc, 949., 384.);
                    assert_eq!(doc.query_all(".row").len(), count);
                    click(doc, 1202., 574.);
                    assert!(doc.query("#sort.sorted").is_some());
                    assert_eq!(
                        first(doc, ".row strong"),
                        dashboard::arranged(dashboard::orders(count), true)[0].amount()
                    );
                    click(doc, 816., 32.);
                    doc.text_input("zzz");
                    pump(doc);
                    assert!(doc.query(".row").is_none());
                    click(doc, 1074., 498.);
                    assert_eq!(doc.query_all(".row").len(), count);
                    click(doc, 1148., 32.);
                    assert!(doc.query("#menu.open").is_some());
                    click(doc, 1148., 32.);
                    click(doc, 120., 364.);
                    assert_eq!(doc.query_all(".message").len(), count);
                    click(doc, 120., 100.);
                    assert_eq!(doc.query_all(".row").len(), count);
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
