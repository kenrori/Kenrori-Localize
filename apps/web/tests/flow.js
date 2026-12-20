async (data) => {
  const get = (id) => document.getElementById(id);
  const wait = async (f) => {
    for (let n = 0; n < 150; n++) {
      if (f()) return;
      await new Promise((r) => setTimeout(r, 50));
    }
    throw new Error("Không thấy trạng thái mong đợi");
  };
  const transfer = new DataTransfer();
  transfer.items.add(
    new File([JSON.stringify(data)], "pc.json", { type: "application/json" }),
  );
  get("file").files = transfer.files;
  get("file").dispatchEvent(new Event("change"));
  await wait(() => get("original").textContent === "Heal 100 HP");
  get("draft").value = "Hồi 100 HP";
  get("draft").dispatchEvent(new Event("input"));
  get("next").click();
  await wait(() => get("original").textContent === "Exit");
  get("back").click();
  await wait(() => get("draft").value === "Hồi 100 HP");
  get("prepare").click();
  await wait(() => get("save").href.startsWith("blob:"));
  const response = await fetch(get("save").href);
  const result = await response.json();
  if (
    result.project_id !== data.project_id ||
    result.rows[0].revision !== 0 ||
    result.rows[0].translation !== "Hồi 100 HP"
  )
    throw new Error("Sai dữ liệu");
  return result;
};
