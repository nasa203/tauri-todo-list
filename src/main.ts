import { invoke } from "@tauri-apps/api/core";

interface Task {
  id: number;
  taskname: string;
  taskdesc: string;
  parent: number;
  priority: number;
  duedate: string;
  completed: boolean;
}

const nameInput = document.querySelector<HTMLInputElement>("#name")!;
const addBtn = document.querySelector<HTMLButtonElement>("#add")!;
const list = document.querySelector<HTMLUListElement>("#list")!;
const showpopup = document.querySelector<HTMLDivElement>("#plus")!;
const hidepopup = document.querySelector<HTMLDivElement>("#closePopupButton")!;


async function refresh(){
  list.innerHTML = "";
  invoke<Task[]>("query_all").then((tasks) => {
    tasks.forEach((task) => {
      const li = document.createElement("li");
      li.textContent = task.taskname;
      list.appendChild(li);
    });
  });
}

addBtn.addEventListener("click", async () => {
  const taskname = nameInput.value;
  if (taskname.trim() === "") {
    alert("Please enter a task name.");
    return;
  }
  await invoke("add_task", { taskname: nameInput.value, taskdesc: "", completed: false });
  nameInput.value = "";
  await refresh();
});


showpopup.addEventListener("click", async () => {
  const overlay = document.querySelector<HTMLDivElement>("#popup-overlay")!;
  overlay.style.display = "block";
  document.querySelector<HTMLInputElement>("#name")!.focus();
});
hidepopup.addEventListener("click", async () => {
  const overlay = document.querySelector<HTMLDivElement>("#popup-overlay")!;
  overlay.style.display = "none";
});


refresh();