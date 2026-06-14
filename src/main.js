const invoke = window.__TAURI__.core.invoke;

const basketForm = document.querySelector("#basket-form");
const basketName = document.querySelector("#basket-name");
const basketList = document.querySelector("#basket-list");
const noteForm = document.querySelector("#note-form");
const noteTitle = document.querySelector("#note-title");
const noteContent = document.querySelector("#note-content");
const noteList = document.querySelector("#note-list");
const emptyState = document.querySelector("#empty-state");

let activeBasketId = "";

async function loadBaskets() {
  const baskets = await invoke("list_baskets");
  basketList.innerHTML = baskets
    .map(
      (basket) => `
        <button class="basket ${basket.id === activeBasketId ? "active" : ""}" data-id="${basket.id}">
          <span>${basket.name}</span>
          <small>${basket.position}</small>
        </button>
      `
    )
    .join("");

  basketList.querySelectorAll("[data-id]").forEach((button) => {
    button.addEventListener("click", async () => {
      activeBasketId = button.dataset.id;
      await render();
    });
  });

  if (!activeBasketId && baskets.length) {
    activeBasketId = baskets[0].id;
  }
}

async function loadNotes() {
  if (!activeBasketId) {
    noteList.innerHTML = "";
    emptyState.hidden = false;
    return;
  }

  const notes = await invoke("list_notes", { basketId: activeBasketId });
  emptyState.hidden = notes.length > 0;
  noteList.innerHTML = notes
    .map(
      (note) => `
        <article class="note">
          <h3>${note.title}</h3>
          <p>${note.content}</p>
        </article>
      `
    )
    .join("");
}

async function render() {
  await loadBaskets();
  await loadNotes();
}

basketForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  await invoke("create_basket", {
    input: {
      name: basketName.value.trim(),
      description: null,
      color: null,
      icon: null,
      parentId: null,
      position: 0
    }
  });
  basketName.value = "";
  await render();
});

noteForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (!activeBasketId) return;
  await invoke("create_note", {
    input: {
      title: noteTitle.value.trim(),
      content: noteContent.value.trim(),
      basketId: activeBasketId,
      x: 0,
      y: 0,
      width: 280,
      height: 180,
      position: 0,
      isArchived: false
    }
  });
  noteTitle.value = "";
  noteContent.value = "";
  await loadNotes();
});

render().catch(console.error);
