#[path = "../../shared/cli.rs"]
mod cli;
// Keep the upstream specification and its tests unchanged.
#[allow(
    clippy::unnecessary_sort_by,
    clippy::needless_range_loop,
    clippy::assertions_on_constants
)]
#[path = "../../shared/dashboard.rs"]
mod dashboard;
#[cfg(feature = "native")]
mod feed;
mod list;
#[cfg(feature = "native")]
mod metric;
#[cfg(feature = "native")]
mod orders;
use cli::Scenario;
use rwg::{
    Window,
    resources::{AppAssets, AppSchemeHandler, Response},
};

struct Assets;
impl AppAssets for Assets {
    fn get(&self, path: &str) -> Option<Response> {
        (path == "app.js").then(|| rwg::include_js!("src/app.js", module).into_response())
    }
}

#[rwg::es_module]
mod model {
    use super::dashboard as d;
    use rwg::Value;
    fn fields(items: &[(&str, String)]) -> Value {
        Value::Map(
            items
                .iter()
                .map(|(key, value)| (Value::string(*key), Value::string(value)))
                .collect(),
        )
    }
    pub struct Store {
        rows: Vec<d::Order>,
    }
    impl Store {
        pub fn new(count: u32) -> Self {
            Self {
                rows: d::orders(count as usize),
            }
        }
        pub fn orders(&self, mask: u32, search: String, sorted: bool) -> Value {
            let shown = std::array::from_fn(|i| mask & (1 << i) != 0);
            let rows = self
                .rows
                .iter()
                .filter(|o| d::visible(o, &shown, &search))
                .cloned()
                .collect();
            Value::Array(
                d::arranged(rows, sorted)
                    .into_iter()
                    .map(|o| {
                        let (bg, fg) = o.status.colors();
                        fields(&[
                            ("id", o.number_text()),
                            ("amount", o.amount()),
                            ("name", o.customer),
                            ("initials", o.initials),
                            ("avatar", format!("#{:06x}", o.avatar)),
                            ("status", o.status.label().into()),
                            ("pill", format!("background:#{bg:06x};color:#{fg:06x}")),
                            ("progress", format!("width:{}%", o.progress)),
                        ])
                    })
                    .collect(),
            )
        }
    }
    pub fn labels() -> Vec<String> {
        d::KPIS.iter().map(|k| k.label.to_owned()).collect()
    }
    pub fn deltas() -> Vec<String> {
        d::KPIS.iter().map(|k| k.delta.to_owned()).collect()
    }
    pub fn sparks() -> Vec<Vec<f32>> {
        d::KPIS.iter().map(|k| k.spark.to_vec()).collect()
    }
    pub fn messages(count: u32) -> Value {
        Value::Array(
            d::messages(count as usize)
                .into_iter()
                .map(|m| {
                    fields(&[
                        ("name", m.author),
                        ("time", m.time),
                        ("body", m.body),
                        ("avatar", format!("#{:06x}", m.avatar)),
                        ("initials", m.initials),
                    ])
                })
                .collect(),
        )
    }
    pub fn metrics(tick: u32) -> Vec<String> {
        (0..d::KPI_COUNT)
            .map(|i| d::kpi_value(i, tick.into()))
            .collect()
    }
    pub fn bars(series: u32, previous: bool) -> Vec<f32> {
        (0..d::CHART_BARS)
            .map(|i| {
                if previous {
                    d::previous_height(series as usize, i)
                } else {
                    d::bar_height(series as usize, i)
                }
            })
            .collect()
    }
}

fn app(count: usize) -> String {
    use dashboard::*;
    let mode = if cfg!(feature = "native") {
        " data-native"
    } else {
        ""
    };
    let nav = NAV_ITEMS.iter().enumerate().map(|(i, name)| {
        let class = if i == 0 { "active" } else { "" };
        let badge = if i == BADGE_ITEM { format!("<b>{BADGE_COUNT}</b>") } else { String::new() };
        format!(r#"<button data-index="{i}" data-name="{name}" class="{class}"><i></i>{name}{badge}</button>"#)
    }).collect::<String>();
    format!(
        r#"<aside><div class="brand"><i></i>{APP_NAME}</div><nav>{nav}</nav>
 <footer><span class="avatar">{USER_INITIALS}</span><div>{USER_NAME}<small>{USER_ROLE}</small></div></footer></aside>
 <main><header><strong id="title">{PAGE_TITLE}</strong>
 <input id="search" placeholder="{SEARCH_PLACEHOLDER}">
 <label class="switch"><input type="checkbox" id="live" aria-label="{LIVE_LABEL}"><i></i></label>
 <div class="slot"><div id="spinner"></div></div>
 <button id="export">{EXPORT_LABEL}</button><span class="avatar">{USER_INITIALS}</span></header>
 <section id="content"><work-page data-count="{count}"{mode}></work-page></section>
 <div id="menu"><button>Export CSV</button><button>Export PDF</button><button>Print</button></div></main>
 <script type="module" component src="app.js"></script>"#
    )
}

fn open(s: Scenario, benchmark: bool) -> Window {
    rwg::register_scheme(AppSchemeHandler::new(Assets));
    #[cfg(feature = "native")]
    if let Scenario::App { count } = s {
        rwg::register_behavior("metric", |_| metric::Metric::default());
        orders::install(count);
        rwg::register_behavior("feed", move |_| feed::Feed(count));
    }
    let body = match s {
        Scenario::App { count } => app(count),
        Scenario::List { .. } => list::page(),
    };
    // Only the Linux runner needs the whole Wayland surface in fakeland.
    // A plain title lets Windows include its frame outside the requested client.
    let title = if benchmark && cfg!(target_os = "linux") {
        format!(
            "<title class=benchmark><span role=label>{}</span></title>",
            s.title()
        )
    } else {
        format!("<title>{}</title>", s.title())
    };
    // Root CSS lengths size the client area in logical pixels at startup.
    // The host applies the monitor scale and adds the window frame.
    let (width, height) = dashboard::WINDOW;
    let css = include_str!("style.css");
    let html =
        format!("{title}<style>{css}html {{ width:{width}px; height:{height}px }}</style>{body}");
    Window::builder()
        .base_url(rwg::Url::parse("app:///index.html").unwrap())
        .html(&html)
        .on_ready(move |_, doc| {
            if let Scenario::List { count } = s {
                list::bind(doc, count)
            }
        })
        .open()
}

fn main() {
    let s = cli::parse(std::env::args().skip(1)).unwrap_or_else(|e| {
        eprintln!("{e}\n{}", cli::USAGE);
        std::process::exit(2)
    });
    open(s, std::env::var("RWG_GUI_BENCH").as_deref() == Ok("1"));
    rwg::run().expect("Wayland event loop");
}

#[cfg(test)]
mod tests;
