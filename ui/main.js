const { invoke } = window.__TAURI__.core;

const list = document.getElementById("list");
const search = document.getElementById("search");
const message = document.getElementById("message");

const GROUPS = [
  { title: "Dev servers", kinds: ["dev"], empty: "None running" },
  { title: "Databases and services", kinds: ["service", "container"] },
  { title: "Other apps", kinds: ["app"], folded: true },
  { title: "Windows", kinds: ["system"], folded: true },
];
const LOCKED = { container: "Stop this from Docker or WSL", system: "Part of Windows, so it can't be stopped here" };
const ICONS = {
  open: "M6.5 3.5h-3v9h9v-3M9 3h4v4M13 3L7.5 8.5",
  stop: "M5 3h6a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z",
  lock: "M4 7.5h8v5.5H4zM5.75 7.5V5.25a2.25 2.25 0 0 1 4.5 0V7.5",
};

let ports = null; // null until the first scan finishes
let sure = null; // row waiting for its second click
let sureTimer;
let messageTimer;
const closing = new Set();
const unfolded = new Set();
let drawn = "";

const keyOf = (p) => `${p.port}:${p.pid}:${p.started}`;

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function icon(name) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("aria-hidden", "true");
  path.setAttribute("d", ICONS[name]);
  svg.append(path);
  return svg;
}

// An icon has no visible text, so its label doubles as the tooltip.
function iconNode(tag, className, name, label) {
  const node = el(tag, className);
  node.append(icon(name));
  node.title = label;
  node.setAttribute("aria-label", label);
  return node;
}

function say(text, isError = false) {
  clearTimeout(messageTimer);
  message.textContent = text;
  message.className = isError ? "error" : "";
  message.hidden = false;
  messageTimer = setTimeout(() => (message.hidden = true), isError ? 10000 : 3000);
}

function matches(p, query) {
  return [p.port, p.label, p.process, p.project, p.path, p.pid]
    .some((value) => String(value ?? "").toLowerCase().includes(query));
}

function age(started) {
  const minutes = Math.floor((Date.now() / 1000 - started) / 60);
  if (!started || minutes < 0) return "";
  if (minutes < 1) return "now";
  if (minutes < 60) return `${minutes}m`;
  if (minutes < 1440) return `${Math.floor(minutes / 60)}h`;
  return `${Math.floor(minutes / 1440)}d`;
}

function row(p) {
  const key = keyOf(p);
  const item = el("li", closing.has(key) ? "busy" : "");
  item.title = [
    p.path,
    p.command || p.process,
    `PID ${p.pid}`,
    p.started && `Started ${new Date(p.started * 1000).toLocaleString()}`,
    p.exposed && "Other devices on your network can reach this port",
  ].filter(Boolean).join("\n");

  // Lead with the project: that is what people recognise.
  const name = el("span", "name", p.project ?? p.label);
  if (p.project) name.append(el("small", "", p.label));
  const actions = el("div", "actions");
  item.append(el("span", "port", p.port), name, el("span", "age", age(p.started)), actions);

  if (LOCKED[p.kind]) {
    const lock = iconNode("span", "lock", "lock", LOCKED[p.kind]);
    lock.setAttribute("role", "img");
    actions.append(lock);
    return item;
  }
  if (p.kind === "dev") {
    const open = iconNode("button", "", "open", `Open localhost:${p.port} in the browser`);
    open.dataset.id = `open ${key}`;
    open.onclick = () => invoke("open_port", { port: p.port }).catch((e) => say(String(e), true));
    actions.append(open);
  }
  const busy = closing.has(key);
  const asking = sure === key;
  const close = iconNode("button", asking ? "close sure" : "close", "stop",
    `${asking ? "Click again to stop" : "Stop"} ${p.project ?? p.label} on port ${p.port}`);
  close.dataset.id = `close ${key}`;
  close.disabled = busy;
  close.onclick = () => onClose(p);
  actions.append(close);
  return item;
}

function heading(group, count, open) {
  if (!group.folded) return el("h2", "", group.title);
  const button = el("button", "fold", group.title);
  button.append(el("small", "", count));
  button.dataset.id = `fold ${group.title}`;
  button.setAttribute("aria-expanded", open);
  button.onclick = () => {
    if (!unfolded.delete(group.title)) unfolded.add(group.title);
    draw();
  };
  const title = el("h2");
  title.append(button);
  return title;
}

function draw() {
  if (!ports) return;
  const query = search.value.trim().toLowerCase();
  const shown = query ? ports.filter((p) => matches(p, query)) : ports;

  // Skip redrawing when nothing changed, so a refresh never swallows a click.
  const minute = Math.floor(Date.now() / 60000);
  const state = JSON.stringify([shown, sure, [...closing], query, [...unfolded], minute]);
  if (state === drawn) return;
  drawn = state;

  const focused = document.activeElement?.dataset?.id;
  const scroll = list.scrollTop;
  const sections = GROUPS.flatMap((group) => {
    const items = shown.filter((p) => group.kinds.includes(p.kind));
    if (!items.length) {
      return group.empty && !query ? [heading(group), el("p", "none", group.empty)] : [];
    }
    // A search looks everywhere, so it opens the folded groups too.
    if (query) return [el("h2", "", group.title), rowsOf(items)];
    const open = !group.folded || unfolded.has(group.title);
    return [heading(group, items.length, open), ...(open ? [rowsOf(items)] : [])];
  });
  if (!sections.length) {
    sections.push(el("p", "empty", /^\d+$/.test(query) ? `Nothing is using port ${query}.` : `Nothing matches “${query}”.`));
  }
  list.replaceChildren(...sections);
  list.scrollTop = scroll;
  if (focused) list.querySelector(`[data-id="${focused}"]`)?.focus();
}

function rowsOf(items) {
  const rows = el("ul");
  rows.append(...items.map(row));
  return rows;
}

async function onClose(p) {
  const key = keyOf(p);
  clearTimeout(sureTimer);
  if (p.kind !== "dev" && sure !== key) {
    sure = key;
    sureTimer = setTimeout(() => { sure = null; draw(); }, 4000);
    say(`Click again to stop ${p.project ?? p.label} on port ${p.port}.`);
    return draw();
  }
  sure = null;
  closing.add(key);
  draw();
  try {
    await invoke("close_port", { port: p.port, pid: p.pid, started: p.started });
    say(`Stopped ${p.project ?? p.label}. Port ${p.port} is free.`);
  } catch (error) {
    say(String(error), true);
  }
  await refresh();
  closing.delete(key);
  draw();
}

async function refresh() {
  try {
    ports = await invoke("list_ports");
    draw();
  } catch (error) {
    say(String(error), true);
  }
}

async function watch() {
  if (!document.hidden) await refresh();
  setTimeout(watch, 2000);
}

const appWindow = window.__TAURI__.window.getCurrentWindow();
document.getElementById("minimize").onclick = () => appWindow.minimize();
document.getElementById("quit").onclick = () => appWindow.close();

search.oninput = draw;
document.addEventListener("visibilitychange", () => document.hidden || refresh());
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") { search.value = ""; search.focus(); draw(); }
  if (event.ctrlKey && event.key === "f") { event.preventDefault(); search.select(); }
});
watch();
