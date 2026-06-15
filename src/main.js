const invoke = window.__TAURI__.core.invoke;

const basketForm = document.querySelector("#basket-form");
const basketName = document.querySelector("#basket-name");
const noteForm = document.querySelector("#note-form");
const noteTitle = document.querySelector("#note-title");
const noteContent = document.querySelector("#note-content");
const board = document.querySelector("#board");
const grid = document.querySelector("#grid");

const state = {
  baskets: [],
  notes: [],
  activeDrag: null,
  raf: 0
};

function uidFallback() {
  return Math.random().toString(36).slice(2);
}

function toBoardPoint(event) {
  const rect = board.getBoundingClientRect();
  return {
    x: event.clientX - rect.left + board.scrollLeft,
    y: event.clientY - rect.top + board.scrollTop
  };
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

async function refresh() {
  const [baskets, notes] = await Promise.all([
    invoke("list_baskets"),
    invoke("list_all_notes")
  ]);
  state.baskets = baskets;
  state.notes = notes;
  render();
}

function render() {
  grid.style.width = `${Math.max(1800, board.clientWidth + 500)}px`;
  grid.style.height = `${Math.max(1400, board.clientHeight + 500)}px`;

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
      sub: basket.parentId ? `child of ${basket.parentId}` : "basket"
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
      sub: note.basketId ? `in basket` : "loose"
    }))
  ].sort((a, b) => (a.position ?? 0) - (b.position ?? 0));

  grid.innerHTML = items
    .map((item) => {
      const cls = item.kind === "basket" ? "node basket" : "node note";
      return `
        <article class="${cls}" data-kind="${item.kind}" data-id="${item.id}" style="left:${item.x}px;top:${item.y}px;width:${item.width}px;height:${item.height}px;z-index:${100 + (item.position ?? 0)}">
          <header class="node-head">
            <strong>${item.title}</strong>
            <span>${item.kind}</span>
          </header>
          <div class="node-body">${item.sub}</div>
        </article>
      `;
    })
    .join("");

  grid.querySelectorAll(".node").forEach((node) => {
    node.addEventListener("pointerdown", startDrag);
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
    width: item.width,
    height: item.height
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
  item.x = point.x - drag.offsetX;
  item.y = point.y - drag.offsetY;
  scheduleRender();
}

async function endDrag(event) {
  const drag = state.activeDrag;
  if (!drag || drag.pointerId !== event.pointerId) return;

  window.removeEventListener("pointermove", onDragMove);
  state.activeDrag = null;

  const item = drag.kind === "basket"
    ? state.baskets.find((entry) => entry.id === drag.id)
    : state.notes.find((entry) => entry.id === drag.id);
  if (!item) return;

  const center = {
    x: item.x + item.width / 2,
    y: item.y + item.height / 2
  };
  const target = hitBasket(center, drag.kind === "basket" ? drag.id : null);

  if (drag.kind === "note") {
    const payload = {
      id: drag.id,
      x: item.x,
      y: item.y,
      basketId: target ? target.id : item.basketId ?? null,
      position: item.position ?? 0
    };
    await invoke("move_note_command", { input: payload });
  } else {
    const payload = {
      id: drag.id,
      name: item.name,
      description: item.description ?? null,
      color: item.color ?? null,
      icon: item.icon ?? null,
      parentId: target ? target.id : item.parentId ?? null,
      position: item.position ?? 0,
      x: item.x,
      y: item.y,
      width: item.width,
      height: item.height
    };
    await invoke("update_basket", { input: payload });
  }

  await refresh();
}

basketForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const count = state.baskets.length;
  await invoke("create_basket", {
    input: {
      name: basketName.value.trim(),
      description: null,
      color: null,
      icon: null,
      parentId: null,
      position: count,
      x: 80 + count * 24,
      y: 80 + count * 24,
      width: 280,
      height: 120
    }
  });
  basketName.value = "";
  await refresh();
});

noteForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  const count = state.notes.length;
  await invoke("create_note", {
    input: {
      title: noteTitle.value.trim(),
      content: noteContent.value.trim(),
      basketId: state.baskets[0]?.id ?? null,
      x: 180 + count * 18,
      y: 180 + count * 18,
      width: 280,
      height: 180,
      position: count,
      isArchived: false
    }
  });
  noteTitle.value = "";
  noteContent.value = "";
  await refresh();
});

refresh().catch(console.error);
