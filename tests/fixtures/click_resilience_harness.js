// Advanced click resilience harness: planners + stale re-resolve + fallback
// execution against fake elements. Prints JSON {total, passed, failures}.
"use strict";
const T = require("../../chrome-extension/targeting.js");
let total = 0, passed = 0;
const failures = [];
function check(name, cond) {
  total += 1;
  if (cond) passed += 1; else failures.push(name);
}
function d(over) {
  const base = Object.assign({
    tag: "button", role: "button", ariaLabel: "", placeholder: "", title: "",
    text: "", value: "", name: "", id: "", type: "", href: "",
    visible: true, enabled: true, inViewport: true, inModal: false, frame: "",
  }, over || {});
  base.label = base.ariaLabel || base.placeholder || base.title || base.text || base.value || base.name || "";
  base.fingerprint = T.fingerprint(base);
  return base;
}

// planClickAttempts
check("plan normal", JSON.stringify(T.planClickAttempts({ visible: true, enabled: true })) === '["pointer","native","dispatch"]');
check("plan covered native first", T.planClickAttempts({ visible: true, enabled: true, covered: true })[0] === "native");
check("plan hidden empty", T.planClickAttempts({ visible: false, enabled: true }).length === 0);
check("plan disabled empty", T.planClickAttempts({ visible: true, enabled: false }).length === 0);

// reresolveStale
const save = d({ text: "Save" }), cancel = d({ text: "Cancel" });
const storedSave = { fingerprint: save.fingerprint, label: "Save", href: "" };
let r = T.reresolveStale(storedSave, [cancel, save]);
check("stale fingerprint exact", r.status === "ok" && r.via === "fingerprint" && r.best.desc === save);
const link = d({ tag: "a", role: "link", text: "Deep learning", href: "/wiki/Deep_learning" });
const other = d({ tag: "a", role: "link", text: "Deep learning", href: "/wiki/Other" });
r = T.reresolveStale({ fingerprint: "fpGONE", label: "Deep learning", href: "/wiki/Deep_learning" }, [other, link]);
check("stale href+label beats twin", r.status === "ok" && r.via === "href-label" && r.best.desc === link);
r = T.reresolveStale({ fingerprint: "fpGONE", label: "Save", href: "" }, [save, d({ text: "Save all" })]);
check("stale label fallback", r.status === "ok" && r.via === "label");
r = T.reresolveStale(storedSave, [d({ text: "Save" }), d({ text: "Save" })]);
check("stale twins ambiguous, no guess", r.status === "ambiguous");
r = T.reresolveStale(storedSave, [cancel]);
check("stale gone not_found", r.status === "not_found");
r = T.reresolveStale(null, [save]);
check("stale null safe", r.status === "not_found");

// clickWithFallbacks with fake element
function fakeEl(behavior) {
  const el = {
    clicks: 0, events: [],
    isConnected: true,
    scrollIntoView() {}, focus() {},
    getBoundingClientRect() { return { left: 10, top: 10, width: 80, height: 30, right: 90, bottom: 40 }; },
    dispatchEvent(ev) { el.events.push(ev.type); if (behavior.onEvent) behavior.onEvent(ev.type, el); return true; },
    click() { el.clicks += 1; if (behavior.onNative) behavior.onNative(el); },
    contains() { return false; },
  };
  return el;
}
const fakeWin = {
  innerWidth: 1200, innerHeight: 800,
  PointerEvent: function (t, i) { this.type = t; Object.assign(this, i); },
  MouseEvent: function (t, i) { this.type = t; Object.assign(this, i); },
  getComputedStyle() { return { display: "block", visibility: "visible", opacity: "1" }; },
  document: { elementFromPoint() { return null; } },
};

(async () => {
  // Pointer works first try.
  let changed = false;
  let el = fakeEl({ onNative() { changed = true; } });
  let out = await T.clickWithFallbacks(el, fakeWin, { visible: true, enabled: true },
    () => ({ changed, signals: changed ? ["dom-text"] : [] }));
  check("fallback pointer verified", out.verified && out.strategy === "pointer" && out.attempts.length === 1);

  // Pointer sequence does nothing (overlay eats it), native works: covered plan.
  changed = false;
  el = fakeEl({ onNative() { changed = true; } });
  el.click = function () { el.clicks += 1; changed = true; };
  out = await T.clickWithFallbacks(el, fakeWin, { visible: true, enabled: true, covered: true },
    () => ({ changed, signals: changed ? ["url"] : [] }));
  check("fallback covered native first", out.verified && out.strategy === "native");

  // Nothing works: all three tried, log complete, verified false (no lie).
  el = fakeEl({});
  out = await T.clickWithFallbacks(el, fakeWin, { visible: true, enabled: true },
    () => ({ changed: false, signals: [] }));
  check("fallback all tried honest fail", !out.verified && out.attempts.length === 3 &&
    out.attempts.map((a) => a.strategy).join(",") === "pointer,native,dispatch");

  // waitForReady: stable visible element becomes ready.
  el = fakeEl({});
  el.tagName = "BUTTON";
  el.getAttribute = () => "";
  el.ownerDocument = fakeWin.document;
  const ready = await T.waitForReady(el, fakeWin, 2000);
  check("waitForReady ready", ready.ready === true && ready.covered === false);

  // waitForReady: detached element fails fast with reason.
  el = fakeEl({}); el.isConnected = false;
  const notReady = await T.waitForReady(el, fakeWin, 500);
  check("waitForReady detached", notReady.ready === false && notReady.reason === "detached");

  console.log(JSON.stringify({ total, passed, failures }));
  process.exit(failures.length ? 1 : 0);
})();
