import { Store, labels, deltas, sparks, messages, metrics, bars } from "@app/model";

const $ = selector => document.querySelector(selector);
const count = Number($("work-page").getAttribute("data-count"));
const nativeDashboard = $("work-page").hasAttribute("data-native");
const store = nativeDashboard ? null : new Store(count);
const titles = labels();
const changes = deltas();
const heights = sparks();
let tick = 0;
let timer;
let mask = 15;
let sorted = false;

export class MetricsRow extends Element {
  render() {
    return <div class="metrics">{metrics(tick).map((value,k) =>
      <div class="card metric" key={k}>
        <span>{titles[k]}</span>
        {nativeDashboard ? <strong class="value" aria-label={value}/> : <strong>{value}</strong>}
        <span class={k===2 ? "delta down" : "delta"}>{changes[k]}</span>
        <div class="spark">{heights[k].map(h => <i style={"height:"+h+"px"}/>)}</div>
      </div>
    )}</div>;
  }
}

export class RevenueChart extends Element {
  series = 0;
  compare = false;
  ["on click at button"](event) {
    this.componentUpdate({series:Number(event.target.getAttribute("data-series"))});
  }
  render() {
    const previous = bars(this.series,true);
    const current = bars(this.series,false);
    // Keep both geometries stable. Toggle visibility without resizing the page.
    const plot = paired => <div class={paired===this.compare ? "plot" : "plot hidden"}>
      {[12,66,120,174].map(y => <div class="grid" style={"top:"+y+"px"}/>)}
      {current.map((h,i) =>
        <div class="bar">
          {paired ? <i class="prev" style={"height:"+previous[i]+"px"}/> : null}
          <i style={"height:"+h+"px"}/>
        </div>
      )}
    </div>;
    return <div class="card chart">
      <strong>Revenue</strong>
      <div class="segments">{["Day","Week","Month"].map((name,i) =>
        <button data-series={i} class={i===this.series ? "selected" : ""}>{name}</button>
      )}</div>
      {plot(false)}
      {plot(true)}
    </div>;
  }
}

export class OrdersCard extends Element {
  ["on click at #sort"]() {
    sorted = !sorted;
    this.componentUpdate();
  }
  render() {
    if (nativeDashboard) return {mask,search:$("#search").value,sorted};
    const data = store.orders(mask,$("#search").value,sorted);
    return data;
  }
  patch(data) {
    // Orders are immutable. Reuse the live row and its children by order ID.
    // The map contains only matching rows, including those outside the viewport.
    if (!this.card) {
      super.patch(<div class="card orders">
        <div class="heading"><span>ORDER</span><span>CUSTOMER</span><span>STATUS</span>
          <span>PROGRESS</span><button id="sort">AMOUNT</button>
        </div>
        {nativeDashboard ? <order-rows data-mask={data.mask} data-search={data.search} data-sorted={data.sorted ? "1" : "0"}/> : null}
      </div>);
      this.card = this.querySelector(".orders");
      if (nativeDashboard) {
        this.querySelector("#sort").classList.toggle("sorted",sorted);
        return this;
      }
      this.rows = new Map();
    }
    const card = this.card;
    this.querySelector("#sort").classList.toggle("sorted",sorted);
    if (nativeDashboard) {
      this.querySelector("order-rows").invoke("updateOrders",data.mask,data.search,data.sorted);
      return this;
    }
    const next = new Map();
    for (const o of data) {
      let row = this.rows.get(o.id);
      if (!row) {
        row = document.createElement("div");
        row.setAttribute("class","row");
        row.setAttribute("key",o.id);
        row.patch([
          <span>{o.id}</span>,
          <div class="customer"><span class="avatar" style={"background:"+o.avatar}>{o.initials}</span><span>{o.name}</span></div>,
          <div><span class="pill" style={o.pill}>{o.status}</span></div>,
          <div><div class="track"><div style={o.progress}/></div></div>,
          <strong>{o.amount}</strong>
        ]);
      }
      next.set(o.id,row);
    }
    for (const [id,row] of this.rows) if (!next.has(id)) row.remove();
    let anchor = null;
    for (let i = data.length - 1; i >= 0; --i) {
      const row = next.get(data[i].id);
      if (!this.rows.has(data[i].id) || row.nextElementSibling?.nid !== anchor?.nid)
        card.insertBefore(row,anchor);
      anchor = row;
    }
    this.rows = next;
    return this;
  }
}

export class WorkPage extends Element {
  page = 0;
  ["on change at .check"](event) {
    const bit = 1 << Number(event.target.getAttribute("data-index"));
    mask = event.target.checked ? mask | bit : mask & ~bit;
    $("orders-card").componentUpdate();
  }
  ["on change at #compare"](event) {
    $(".compare .switch").classList.toggle("enabled",event.target.checked);
    $("revenue-chart").componentUpdate({compare:event.target.checked});
  }
  ["on click at #reset"]() {
    mask = 15;
    for (const box of document.querySelectorAll(".check")) box.checked = true;
    $("#compare").checked = false;
    $(".compare .switch").classList.remove("enabled");
    $("#search").value = "";
    $("revenue-chart").componentUpdate({series:0,compare:false});
    $("orders-card").componentUpdate();
  }
  render() {
    if (this.page===6 && nativeDashboard) return <message-feed class="messages"/>;
    if (this.page===6) return <div class="messages">{messages(count).map((m,i) =>
      <div class="card message" key={i}>
        <span class="avatar" style={"background:"+m.avatar}>{m.initials}</span>
        <strong>{m.name}</strong><span class="time">{m.time}</span><br/><span>{m.body}</span>
      </div>
    )}</div>;
    if (this.page!==0) return <div class="empty">Nothing here yet</div>;
    return <div class="overview">
      <MetricsRow/>
      <div class="middle">
        <RevenueChart/>
        <div class="card filters">
          <strong>Filters</strong>
          {["Paid","Pending","Shipped","Refunded"].map((name,i) =>
            <label><input class="check" type="checkbox" checked={true} data-index={i}/>{name}</label>
          )}
          <div class="compare">Compare to previous period
            <label class="switch"><input id="compare" type="checkbox" aria-label="Compare to previous period"/><i/></label>
          </div>
          <div class="buttons"><button id="reset">Reset</button><button>Apply</button></div>
        </div>
      </div>
      <OrdersCard/>
    </div>;
  }
}

for (const item of document.querySelectorAll("nav button")) {
  item.on("click", () => {
    const page = Number(item.getAttribute("data-index"));
    $("nav .active").classList.remove("active");
    item.classList.add("active");
    $("#title").textContent = item.getAttribute("data-name");
    $("#content").scrollTop = 0;
    if ($("work-page").page !== page) {
      sorted = false;
      mask = 15;
      $("work-page").componentUpdate({page});
    }
  });
}
$("#search").on("input", () => $("orders-card")?.componentUpdate());
const exportButton = $("#export");
const exportMenu = $("#menu");
function closeExport() {
  document.removeEventListener("mousedown", dismissExport, true);
  exportMenu.classList.remove("open");
  exportButton.focus();
}
function dismissExport(event) {
  if (event.target.closest("#export, #menu")) return;
  // Cancel the press before RWG moves focus or synthesizes a click on release.
  event.preventDefault();
  event.stopPropagation();
  closeExport();
}
exportButton.on("click", () => {
  if (exportMenu.classList.contains("open")) return closeExport();
  exportMenu.classList.add("open");
  document.addEventListener("mousedown", dismissExport, true);
});
exportMenu.on("click", closeExport);
$("#live").on("change", event => {
  const active = event.target.checked;
  $("header .switch").classList.toggle("enabled",active);
  $("#spinner").classList.toggle("on",active);
  if (active) {
    timer = setInterval(() => {
      tick++;
      $("metrics-row")?.componentUpdate();
    },100);
  } else {
    clearInterval(timer);
    tick = 0;
    $("metrics-row")?.componentUpdate();
  }
});
