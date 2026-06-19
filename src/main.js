const invoke = window.__TAURI__.core.invoke;

const basketForm = document.querySelector("#basket-form");
const basketName = document.querySelector("#basket-name");
const noteForm = document.querySelector("#note-form");
const noteTitle = document.querySelector("#note-title");
const noteContent = document.querySelector("#note-content");
const board = document.querySelector("#board");
const grid = document.querySelector("#grid");
const breadcrumb = document.querySelector("#breadcrumb");
const backButton = document.querySelector("#back-button");
const viewTitle = document.querySelector("#view-title");

const state = {
  currentBasketId: null,
  currentPath: [],
  baskets: [],
  notes: [],
  activeDrag: null,
  raf: 0,
  clickBlockUntil: 0
};

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function toBoardPoint(event) {
  const rect = board.getBoundingClientRect();
  return {
    x: event.clientX - rect.left + board.scrollLeft,
    y: event.clientY - rect.top + board.scrollTop
  };
}

function currentParentLabel() {
  return state.currentPath.at(-1)?.name ?? "Home";
}

function itemOwnerLabel(item) {
  return item.kind === "basket"
    ? (item.parentId ? `in ${currentParentLabel()}` : "in Home")
    : (state.currentBasketId ? `in ${currentParentLabel()}` : "in Home");
}

function hitBasket(point, ignoreId) {
  return state.baskets.find((basket) => {
    if (basket.id === ignoreId) return false;
    return point.x >= basket.x && point.x <= basket.x + basket.width && point.y >= basket.y && point.y <= basket.y + basket.height;
  });
}

function bringToFront(list, id) {
  const item = list.find((entry) => entry.id === id);
  if (!item) return;
  const max = Math.max(0, ...list.map((entry) => entry.position ?? 0));
  item.position = max + 1;
}

async function loadPath() {
  const path = [];
  let id = state.currentBasketId;
  while (id) {
    const basket = await invoke("get_basket", { id });
    if (!basket) break;
    path.unshift({ id: basket.id, name: basket.name });
    id = basket.parentId ?? null;
  }
  state.currentPath = path;
}

async function refresh() {
  await loadPath();
  const [baskets, notes] = await Promise.all([
    invoke("list_baskets_in_parent", { parentId: state.currentBasketId }),
    invoke("list_notes_in_basket", { basketId: state.currentBasketId })
  ]);
  state.baskets = baskets;
  state.notes = notes;
  render();
}

function renderBreadcrumb() {
  const crumbs = [{ id: null, name: "Home" }, ...state.currentPath];
  breadcrumb.innerHTML = crumbs
    .map((crumb, index) => {
      const active = index === crumbs.length - 1;
      return `<button class="crumb ${active ? "active" : ""}" data-id="${crumb.id ?? ""}" ${crumb.id === null ? 'data-home-drop="1"' : ""}>${escapeHtml(crumb.name)}</button>`;
    })
    .join('<span class="crumb-sep">/</span>');

  breadcrumb.querySelectorAll(".crumb").forEach((button) => {
    button.addEventListener("click", async () => {
      if (Date.now() < state.clickBlockUntil) return;
      const id = button.dataset.id || null;
      state.currentBasketId = id;
      await refresh();
    });
  });

}

function render() {
  viewTitle.textContent = state.currentPath.at(-1)?.name ?? "Home";
  renderBreadcrumb();

  grid.style.width = `${Math.max(1200, board.clientWidth + 300)}px`;
  grid.style.height = `${Math.max(900, board.clientHeight + 300)}px`;

  const items = [
    ...state.baskets.map((basket) => ({
      kind: "basket",
      id: basket.id,
      x: basket.x,
      y: basket.y,
      width: basket.width,
      height: basket.height,
      position: basket.position,
      title: basket.name,
      sub: basket.parentId ? `child basket` : "basket"
    })),
    ...state.notes.map((note) => ({
      kind: "note",
      id: note.id,
      x: note.x,
      y: note.y,
      width: note.width,
      height: note.height,
      position: note.position,
      title: note.title,
      sub: state.currentBasketId ? `in ${currentParentLabel()}` : "in Home"
    }))
  ].sort((a, b) => (a.position ?? 0) - (b.position ?? 0));

  grid.innerHTML = items
    .map((item) => {
      const cls = item.kind === "basket" ? "node basket" : "node note";
      return `
        <article class="${cls}" data-kind="${item.kind}" data-id="${item.id}" style="left:${item.x}px;top:${item.y}px;width:${item.width}px;height:${item.height}px;z-index:${100 + (item.position ?? 0)}">
          <header class="node-head">
            <strong>${escapeHtml(item.title)}</strong>
            <span>${item.kind}</span>
          </header>
          <div class="node-body">${escapeHtml(item.sub)}</div>
          ${item.kind === "basket" ? '<footer class="node-foot">Click to open</footer>' : ""}
        </article>
      `;
    })
    .join("");

  grid.querySelectorAll(".node").forEach((node) => {
    node.addEventListener("pointerdown", startDrag);
    node.addEventListener("click", onNodeClick);
  });
}

function scheduleRender() {
  if (state.raf) return;
  state.raf = requestAnimationFrame(() => {
    state.raf = 0;
    render();
  });
}

function startDrag(event) {
  const node = event.currentTarget;
  const kind = node.dataset.kind;
  const id = node.dataset.id;
  const point = toBoardPoint(event);
  const item = kind === "basket"
    ? state.baskets.find((entry) => entry.id === id)
    : state.notes.find((entry) => entry.id === id);

  if (!item) return;

  state.activeDrag = {
    kind,
    id,
    pointerId: event.pointerId,
    offsetX: point.x - item.x,
    offsetY: point.y - item.y,
    moved: false
  };

  bringToFront(kind === "basket" ? state.baskets : state.notes, id);
  node.setPointerCapture(event.pointerId);
  window.addEventListener("pointermove", onDragMove);
  window.addEventListener("pointerup", endDrag, { once: true });
}

function onDragMove(event) {
  const drag = state.activeDrag;
  if (!drag || drag.pointerId !== event.pointerId) return;
  const point = toBoardPoint(event);
  const item = drag.kind === "basket"
    ? state.baskets.find((entry) => entry.id === drag.id)
    : state.notes.find((entry) => entry.id === drag.id);

  if (!item) return;
  const nextX = point.x - drag.offsetX;
  const nextY = point.y - drag.offsetY;
  drag.moved = drag.moved || Math.abs(nextX - item.x) + Math.abs(nextY - item.y) > 4;
  item.x = nextX;
  item.y = nextY;
  scheduleRender();
}

async function reparentTo(drag, parentId) {
  if (drag.kind === "note") {
    const item = state.notes.find((entry) => entry.id === drag.id);
    if (!item) return;
    await invoke("move_note_command", {
      input: {
        id: drag.id,
        x: item.x,
        y: item.y,
        basketId: parentId,
        position: item.position ?? 0
      }
    });
    return;
  }

  const item = state.baskets.find((entry) => entry.id === drag.id);
  if (!item) return;
  await invoke("update_basket", {
    input: {
      id: drag.id,
      name: item.name,
      description: item.description ?? null,
      color: item.color ?? null,
      icon: item.icon ?? null,
      parentId,
      position: item.position ?? 0,
      x: item.x,
      y: item.y,
      width: item.width,
      height: item.height
    }
  });
}

async function endDrag(event) {
  const drag = state.activeDrag;
  if (!drag || drag.pointerId !== event.pointerId) return;

  window.removeEventListener("pointermove", onDragMove);
  state.activeDrag = null;
  document.body.style.cursor = "";  
  
  if (drag.moved) {
    state.clickBlockUntil = Date.now() + 150;
  } 

  const item = drag.kind === "basket"
    ? state.baskets.find((entry) => entry.id === drag.id)
    : state.notes.find((entry) => entry.id === drag.id);
  if (!item) return;

  if (!drag.moved) {
    await refresh();
    return;
  } 

  const center = { x: item.x + item.width / 2, y: item.y + item.height / 2 };
  const target = hitBasket(center, drag.kind === "basket" ? drag.id : null);
  const dropTarget = document.elementFromPoint(event.clientX, event.clientY);
  const homeDrop = dropTarget?.closest?.('[data-home-drop="1"]');
  await reparentTo(drag, homeDrop ? null : (target ? target.id : state.currentBasketId));
  await refresh();
}

function onNodeClick(event) {
  if (Date.now() < state.clickBlockUntil) return;
  const node = event.currentTarget;
  if (node.dataset.kind !== "basket") return;
  state.currentBasketId = node.dataset.id;
  refresh().catch(console.error);
}

backButton.addEventListener("click", async () => {
  if (!state.currentPath.length) return;
  state.currentBasketId = state.currentPath.at(-2)?.id ?? null;
  await refresh();
});

basketForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  await invoke("create_basket", {
    input: {
      name: basketName.value.trim(),
      description: null,
      color: null,
      icon: null,
      parentId: state.currentBasketId,
      position: state.baskets.length,
      x: 80 + state.baskets.length * 24,
      y: 80 + state.baskets.length * 24,
      width: 280,
      height: 120
    }
  });
  basketName.value = "";
  await refresh();
});

noteForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  await invoke("create_note", {
    input: {
      title: noteTitle.value.trim(),
      content: noteContent.value.trim(),
      basketId: state.currentBasketId,
      x: 180 + state.notes.length * 18,
      y: 180 + state.notes.length * 18,
      width: 280,
      height: 180,
      position: state.notes.length,
      isArchived: false
    }
  });
  noteTitle.value = "";
  noteContent.value = "";
  await refresh();
});

refresh().catch(console.error);
