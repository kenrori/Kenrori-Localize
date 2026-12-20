"use strict";
const get = (id) => document.getElementById(id);
const storageKey = "kenrori-localize-draft-1";
let pack,
  index = 0,
  link = "";
const keys = (v, fields) =>
  v && typeof v === "object" && Object.keys(v).sort().join() === fields;
function valid(p) {
  if (
    !keys(p, "project_id,rows,schema,source,target") ||
    p.schema !== 1 ||
    typeof p.project_id !== "string" ||
    !/^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(p.project_id) ||
    typeof p.source !== "string" ||
    typeof p.target !== "string" ||
    !p.source ||
    !p.target ||
    p.source === p.target ||
    !Array.isArray(p.rows) ||
    !p.rows.length
  )
    return false;
  const seen = new Set();
  for (const r of p.rows) {
    if (
      !keys(r, "id,revision,text,translation") ||
      typeof r.id !== "string" ||
      !r.id ||
      seen.has(r.id) ||
      !Number.isSafeInteger(r.revision) ||
      r.revision < 0 ||
      typeof r.text !== "string" ||
      typeof r.translation !== "string"
    )
      return false;
    seen.add(r.id);
  }
  return true;
}
function release() {
  if (link) URL.revokeObjectURL(link);
  link = "";
  get("save").hidden = true;
  get("save").removeAttribute("href");
}
function persist() {
  try {
    localStorage.setItem(storageKey, JSON.stringify({ pack, index }));
    get("status").textContent = "Đã lưu trên thiết bị";
  } catch {
    get("status").textContent = "Không lưu được trên thiết bị. Hãy tải gói trước khi đóng.";
  }
}
function show() {
  const row = pack.rows[index];
  get("editor").hidden = false;
  document.body.classList.add("editing");
  get("jump").max = pack.rows.length;
  get("jump").value = index + 1;
  get("original").lang = pack.source;
  get("draft").lang = pack.target;
  get("langs").textContent =
    pack.source + " → " + pack.target + " · " + pack.project_id.slice(0, 8);
  get("position").textContent = index + 1 + " / " + pack.rows.length;
  get("progress").max = pack.rows.length;
  get("progress").value = index + 1;
  get("identifier").textContent = row.id + " · Phiên bản " + row.revision;
  get("original").textContent = row.text;
  get("draft").value = row.translation;
  get("back").disabled = index === 0;
  get("next").disabled = index + 1 === pack.rows.length;
  persist();
}
get("file").onchange = async (e) => {
  const file = e.target.files[0];
  if (!file) return;
  get("error").textContent = "";
  try {
    if (file.size > 32 * 1024 * 1024) throw Error();
    const next = JSON.parse(await file.text());
    if (!valid(next)) throw Error();
    if (pack && !confirm("Gói hiện tại sẽ được thay thế. Bạn đã tải bản cần giữ chưa?"))
      return;
    release();
    pack = next;
    index = 0;
    get("confirm").hidden = true;
    show();
  } catch {
    get("error").textContent = "Gói không hợp lệ, ID bị trùng hoặc tệp vượt 32 MiB.";
  } finally {
    e.target.value = "";
  }
};
get("draft").oninput = (e) => {
  pack.rows[index].translation = e.target.value;
  release();
  persist();
};
get("jump").onkeydown = (e) => {
  if (e.key !== "Enter" || e.isComposing) return;
  e.preventDefault();
  const n = e.target.valueAsNumber;
  if (Number.isInteger(n) && n >= 1 && n <= pack.rows.length) {
    index = n - 1;
    show();
    get("draft").focus();
  } else e.target.value = index + 1;
};
get("jump").onblur = () => {
  get("jump").value = index + 1;
};
get("back").onclick = () => {
  if (index > 0) {
    index--;
    show();
  }
};
get("next").onclick = () => {
  if (index + 1 < pack.rows.length) {
    index++;
    show();
  }
};
get("prepare").onclick = () => {
  release();
  link = URL.createObjectURL(new Blob([JSON.stringify(pack)], { type: "application/json" }));
  get("save").href = link;
  get("save").hidden = false;
};
get("clear").onclick = () => (get("confirm").hidden = false);
get("cancel").onclick = () => (get("confirm").hidden = true);
get("erase").onclick = () => {
  try {
    localStorage.removeItem(storageKey);
  } catch {
    get("error").textContent = "Không thể xóa. Hãy xóa dữ liệu trang trong trình duyệt.";
    return;
  }
  release();
  pack = undefined;
  get("draft").value = "";
  get("original").textContent = "";
  get("editor").hidden = true;
  document.body.classList.remove("editing");
  get("identifier").textContent = "";
  get("langs").textContent = "";
  get("confirm").hidden = true;
};
try {
  const saved = JSON.parse(localStorage.getItem(storageKey));
  if (
    saved &&
    valid(saved.pack) &&
    Number.isInteger(saved.index) &&
    saved.pack.rows[saved.index]
  ) {
    pack = saved.pack;
    index = saved.index;
    show();
  }
} catch {
  get("error").textContent = "Không mở được bản lưu cục bộ.";
}
if ("serviceWorker" in navigator)
  navigator.serviceWorker
    .register("./sw.js")
    .then(() => navigator.serviceWorker.ready)
    .then(() => (get("offline").textContent = "Sẵn sàng ngoại tuyến"))
    .catch(
      () => (get("offline").textContent = "Cần HTTPS hoặc localhost để dùng ngoại tuyến"),
    );
