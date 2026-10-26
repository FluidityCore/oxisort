// Oxisort's toolbar for the Workshop browser window: back, address and Subscribe.
// It runs inside remote pages, so it can't call Oxisort: Subscribe navigates to
// a marker URL that the app catches before it loads (see `workshop_browser.rs`).
(() => {
  if (window.top !== window || window.__oxisortToolbar) return;
  const HEIGHT = 40;
  let page = { url: location.href, itemId: null };
  let subscribe;
  let address;

  const render = () => {
    if (address) address.value = page.url;
    if (subscribe) subscribe.hidden = !page.itemId;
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
        input { flex: 1; min-width: 0; height: 26px; padding: 0 8px; border: 1px solid #3d4f63; border-radius: 4px;
          background: #101822; color: #c6d4df; }
      </style>
      <div>
        <button id="back" aria-label="Back">&#9664; Back</button>
        <input id="address" readonly aria-label="Address" />
        <button id="subscribe" class="primary" hidden>Subscribe</button>
      </div>`;
    address = root.getElementById("address");
    subscribe = root.getElementById("subscribe");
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
      render();
    },
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", build);
  else build();
})();
