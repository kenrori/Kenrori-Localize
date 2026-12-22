import { useEffect, useRef, type PointerEvent } from "react";

// Scroll only the pane itself. scrollIntoView can move the whole window on a small display.
export function useReveal(key: string | undefined) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const pane = ref.current;
    if (!pane) return;
    function reveal() {
      const current = pane?.querySelector<HTMLElement>('[aria-current="true"]');
      if (!pane || !current) return;
      const box = current.getBoundingClientRect(),
        bounds = pane.getBoundingClientRect();
      if (box.top < bounds.top || box.bottom > bounds.bottom)
        pane.scrollTop +=
          box.top - bounds.top - Math.max(0, (pane.clientHeight - box.height) / 2);
    }
    reveal();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(reveal);
    observer.observe(pane);
    return () => observer.disconnect();
  }, [key]);
  return ref;
}

export function Divider({ side }: { side: "files" | "editor" }) {
  const name = side === "files" ? "cây tệp" : "ô biên tập";
  const variable = "--" + side + "-size";
  const key = () =>
    (ref.current?.closest("main")?.dataset.engine || "default") + "-" + side + "Width";
  const direction = () =>
    side === "files" || ref.current?.closest("main")?.dataset.flip === "true" ? 1 : -1;
  const ref = useRef<HTMLDivElement>(null);
  function resize(px: number) {
    const pane = ref.current?.parentElement;
    if (!pane) return;
    const width = Math.round(Math.max(0, px));
    if (width) {
      pane.parentElement!.style.setProperty(variable, width + "px");
      // Store the visible size even when the requested width reaches a CSS limit.
      pane.parentElement!.style.setProperty(variable, pane.offsetWidth + "px");
    } else pane.parentElement!.style.removeProperty(variable);
  }
  useEffect(() => {
    const saved = Number(localStorage.getItem(key()));
    if (saved > 0 && ref.current?.parentElement)
      ref.current.parentElement.parentElement!.style.setProperty(variable, saved + "px");
  }, [variable]);
  function save() {
    const pane = ref.current?.parentElement;
    if (pane) localStorage.setItem(key(), String(pane.offsetWidth));
  }
  function reset() {
    resize(0);
    localStorage.removeItem(key());
  }
  function drag(e: PointerEvent<HTMLDivElement>) {
    const el = e.currentTarget;
    if (!el.hasPointerCapture(e.pointerId)) return;
    const bounds = el.parentElement!.getBoundingClientRect();
    resize(
      Math.max(1, direction() === 1 ? e.clientX - bounds.left : bounds.right - e.clientX),
    );
  }
  return (
    <div
      ref={ref}
      role="separator"
      aria-label={"Độ rộng " + name}
      tabIndex={0}
      aria-orientation="vertical"
      className="divider"
      title={"Kéo để đổi độ rộng " + name + ". Nhấp đúp để đặt lại."}
      onPointerDown={(e) => {
        if (e.button === 0) e.currentTarget.setPointerCapture(e.pointerId);
      }}
      onPointerMove={drag}
      onPointerUp={save}
      onDoubleClick={reset}
      onKeyDown={(e) => {
        if (e.key === "Home") reset();
        if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
        e.preventDefault();
        resize(
          e.currentTarget.parentElement!.offsetWidth +
            direction() * (e.key === "ArrowRight" ? 16 : -16),
        );
        save();
      }}
    />
  );
}
