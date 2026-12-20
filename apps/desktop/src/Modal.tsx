import { useLayoutEffect, useRef, type ReactNode } from "react";
import { X, type LucideIcon } from "lucide-react";

export function Modal({
  title,
  icon: Icon,
  subtitle,
  children,
  footer,
  close,
  busy = false,
  className = "",
  closeLabel = "Đóng",
}: {
  title: string;
  icon: LucideIcon;
  subtitle?: ReactNode;
  children: ReactNode;
  footer?: ReactNode;
  close: () => void;
  busy?: boolean;
  className?: string;
  closeLabel?: string;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useLayoutEffect(() => {
    const d = ref.current!;
    if (d.showModal) d.showModal();
    else d.setAttribute("open", "");
    return () => d.close?.();
  }, []);
  return (
    <dialog
      className={"modal " + className}
      aria-label={title}
      aria-modal="true"
      ref={ref}
      onCancel={(e) => {
        e.preventDefault();
        if (!busy) close();
      }}
    >
      <div className="modal-heading">
        <span className="symbol">
          <Icon />
        </span>
        <div>
          <h2>{title}</h2>
          {subtitle && <small>{subtitle}</small>}
        </div>
        <button
          className="dismiss"
          title={closeLabel}
          aria-label={closeLabel}
          disabled={busy}
          onClick={close}
        >
          <X />
        </button>
      </div>
      <div className="modal-body">{children}</div>
      {footer && <div className="modal-footer">{footer}</div>}
    </dialog>
  );
}
