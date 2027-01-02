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
const todoList = document.querySelector<HTMLDivElement>("#list")!;
const viewRoot = document.querySelector<HTMLElement>("#viewRoot")!;
const viewAll = document.querySelector<HTMLElement>("#viewAll");

function setActiveTab(active: HTMLElement) {
  viewRoot.classList.remove("active");
  viewAll?.classList.remove("active");

  active.classList.add("active");
}

viewRoot.addEventListener("click", () => setActiveTab(viewRoot));
viewAll?.addEventListener("click", () => setActiveTab(viewAll));



async function refresh(){
  todoList.innerHTML = "";
  invoke<Task[]>("query_all").then((tasks) => {
    tasks.forEach((task) => {
      const li = document.createElement("li");
      li.textContent = task.taskname;
      todoList.appendChild(li);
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


refresh();