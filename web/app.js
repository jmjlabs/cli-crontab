import init, { inspect_cron } from "./pkg/cli_crontab.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const exprEl = document.getElementById("exprInput");
const countEl = document.getElementById("countInput");
const statusBadge = document.getElementById("statusBadge");
const mRuns = document.getElementById("mRuns");
const mNext = document.getElementById("mNext");
let ready = false;

function run() {
  if (!ready) return;
  const count = Math.max(1, Math.min(25, Number(countEl.value) || 5));
  const res = JSON.parse(inspect_cron(exprEl.value, count, Date.now()));
  if (!res.ok) {
    statusBadge.textContent = "Invalid";
    terminalEl.textContent = `cli-crontab: ${res.error}`;
    mRuns.textContent = "0";
    mNext.textContent = "—";
    return;
  }
  statusBadge.textContent = "Valid";
  mRuns.textContent = String(res.runs.length);
  mNext.textContent = res.runs[0] ?? "never (4y horizon)";
  const lines = [
    `$ cli-crontab next "${exprEl.value}" -n ${count}`,
    "",
    ...res.runs.map((r, i) => `${String(i + 1).padStart(2, " ")}. ${r}`),
    ...(res.runs.length === 0 ? ["(no matching timestamps within 4-year search horizon)"] : []),
    "",
    "--- expanded fields ---",
    res.description,
  ];
  terminalEl.textContent = lines.join("\n");
}

for (const btn of document.querySelectorAll("[data-expr]")) {
  btn.addEventListener("click", () => {
    exprEl.value = btn.dataset.expr;
    run();
  });
}
exprEl.addEventListener("input", run);
countEl.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
