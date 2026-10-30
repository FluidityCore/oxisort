// Oxisort's toolbar for the Workshop browser window: back, address, Subscribe
// and the download list. It runs inside remote pages, so it can't call Oxisort:
// Subscribe and the Add buttons navigate to marker URLs that the app catches
// before they load (see `workshop_browser.rs`).
(() => {
  if (window.top !== window || window.__oxisortToolbar) return;
  const HEIGHT = 40;
  // The toolbar's words, put in front of this script by the app.
  const labels = window.__oxisortLabels;
  delete window.__oxisortLabels;
  const withCount = (text, count) => text.replace("{count}", String(count));
  const escape = (text) =>
    text.replace(/[&<>"']/g, (char) => `&#${char.charCodeAt(0)};`);
  let page = { url: location.href, itemId: null };
  // What the download list says about the page, once the app has worked it out.
  let list = null;
  let subscribe;
  let address;
  let badges;
  let addOne;
  let addAll;
  let addMissing;
  let count;

  const render = () => {
    if (!address) return;
    address.value = page.url;
    subscribe.hidden = !page.itemId;
    const status = list?.status;
    badges.installed.hidden = !status?.installed;
    badges.added.hidden = !status?.added;
    addOne.hidden = !status || status.collection || status.addable === 0;
    addAll.hidden = !status || !status.collection || status.addable === 0;
    addAll.textContent = withCount(labels.add_all, status?.addable ?? 0);
    addMissing.hidden =
      !status || !status.collection || status.addableMissing === 0 || status.addableMissing === status.addable;
    addMissing.textContent = withCount(labels.add_missing, status?.addableMissing ?? 0);
    count.hidden = !status;
    count.textContent = withCount(labels.list, list?.listed ?? 0);
  };

  const add = (mode) => {
    if (page.itemId) location.assign(`/__oxisort__/add?id=${page.itemId}&mode=${mode}`);
  };

  const build = () => {
    const host = document.createElement("div");
    host.style.cssText = `all:initial;position:fixed;left:0;right:0;bottom:0;height:${HEIGHT}px;z-index:2147483647`;
    const root = host.attachShadow({ mode: "closed" });
    root.innerHTML = `
      <style>
        :host { color-scheme: dark; }
        div { box-sizing: border-box; height: ${HEIGHT}px; display: flex; gap: 8px; align-items: center;
          padding: 0 10px; background: #1b2838; border-top: 1px solid #3d4f63; font: 13px system-ui, sans-serif; }
        button { height: 26px; padding: 0 12px; border: 0; border-radius: 4px; background: #3d4f63; color: #e5e5e5; cursor: pointer; }
        button:hover { background: #4b6078; }
        button[hidden] { display: none; }
        button.primary { background: #4c9a2a; color: #fff; }
        button.primary:hover { background: #5cb338; }
        span { color: #8f98a0; white-space: nowrap; }
        span[hidden] { display: none; }
        span.badge { padding: 2px 8px; border-radius: 10px; color: #fff; font-size: 12px; }
        span.installed { background: #4c9a2a; }
        span.added { background: #2a6e9a; }
        input { flex: 1; min-width: 0; height: 26px; padding: 0 8px; border: 1px solid #3d4f63; border-radius: 4px;
          background: #101822; color: #c6d4df; }
      </style>
      <div>
        <button id="back" aria-label="${escape(labels.back)}">&#9664; ${escape(labels.back)}</button>
        <input id="address" readonly aria-label="${escape(labels.address)}" />
        <span id="installed" class="badge installed" hidden>${escape(labels.installed)}</span>
        <span id="added" class="badge added" hidden>${escape(labels.added)}</span>
        <span id="count" hidden></span>
        <button id="add-one" hidden>${escape(labels.add_to_list)}</button>
        <button id="add-all" hidden></button>
        <button id="add-missing" hidden></button>
        <button id="subscribe" class="primary" hidden>${escape(labels.subscribe)}</button>
      </div>`;
    address = root.getElementById("address");
    subscribe = root.getElementById("subscribe");
    badges = { installed: root.getElementById("installed"), added: root.getElementById("added") };
    count = root.getElementById("count");
    addOne = root.getElementById("add-one");
    addAll = root.getElementById("add-all");
    addMissing = root.getElementById("add-missing");
    addOne.addEventListener("click", () => add("all"));
    addAll.addEventListener("click", () => add("all"));
    addMissing.addEventListener("click", () => add("missing"));
    root.getElementById("back").addEventListener("click", () => history.back());
    subscribe.addEventListener("click", () => {
      if (page.itemId) location.assign(`/__oxisort__/subscribe?id=${page.itemId}`);
    });
    document.documentElement.appendChild(host);
    document.documentElement.style.setProperty("padding-bottom", `${HEIGHT}px`, "important");
    render();
  };

  window.__oxisortToolbar = {
    // Called by the app once a page has loaded.
    show(next) {
      page = next;
      list = null;
      render();
    },
    // Called by the app once it knows how the download list stands for the page.
    showList(next) {
      if (next.url !== page.url) return;
      list = next;
      render();
    },
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", build);
  else build();
})();
