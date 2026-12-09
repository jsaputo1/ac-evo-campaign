import { useRef, useState, type PointerEvent } from "react";

const DRAG_THRESHOLD_PX = 6;

function rowAt(x: number, y: number) {
  const el = document.elementFromPoint(x, y);
  const row = el?.closest("[data-sort-index]");
  if (!row) return null;
  const index = Number(row.getAttribute("data-sort-index"));
  return Number.isInteger(index) ? index : null;
}

export function useSortable(
  onMove: (from: number, to: number) => void | Promise<void>,
) {
  const fromRef = useRef<number | null>(null);
  const overRef = useRef<number | null>(null);
  const originRef = useRef<{ x: number; y: number } | null>(null);
  const activeRef = useRef(false);
  const pointerIdRef = useRef<number | null>(null);
  const onMoveRef = useRef(onMove);
  onMoveRef.current = onMove;
  const [dragging, setDragging] = useState<number | null>(null);
  const [over, setOver] = useState<number | null>(null);

  function itemClass(index: number) {
    const classes = ["is-sortable"];
    if (dragging === index) classes.push("is-dragging");
    if (over === index && dragging !== null && dragging !== index) {
      classes.push("is-drop-target");
    }
    return classes.join(" ");
  }

  function itemProps(index: number) {
    return {
      "data-sort-index": String(index),
    };
  }

  function handleProps(index: number) {
    return {
      draggable: false as const,
      onPointerDown: (e: PointerEvent<HTMLButtonElement>) => {
        if (e.button !== 0 || fromRef.current != null) return;
        e.preventDefault();
        e.stopPropagation();
        fromRef.current = index;
        overRef.current = index;
        originRef.current = { x: e.clientX, y: e.clientY };
        activeRef.current = false;
        pointerIdRef.current = e.pointerId;
        try {
          e.currentTarget.setPointerCapture(e.pointerId);
        } catch {
          /* optional */
        }

        const handle = e.currentTarget;

        function onMovePtr(ev: globalThis.PointerEvent) {
          if (pointerIdRef.current !== ev.pointerId || fromRef.current == null) {
            return;
          }
          const origin = originRef.current;
          if (!activeRef.current && origin) {
            const dx = ev.clientX - origin.x;
            const dy = ev.clientY - origin.y;
            if (dx * dx + dy * dy < DRAG_THRESHOLD_PX * DRAG_THRESHOLD_PX) {
              return;
            }
            activeRef.current = true;
            document.body.classList.add("is-reordering");
            setDragging(fromRef.current);
            setOver(fromRef.current);
          }
          if (!activeRef.current) return;
          const next = rowAt(ev.clientX, ev.clientY);
          if (next == null || next === overRef.current) return;
          overRef.current = next;
          setOver(next);
        }

        function finish(ev: globalThis.PointerEvent) {
          if (pointerIdRef.current !== ev.pointerId) return;
          window.removeEventListener("pointermove", onMovePtr);
          window.removeEventListener("pointerup", finish);
          window.removeEventListener("pointercancel", finish);
          if (handle.hasPointerCapture(ev.pointerId)) {
            handle.releasePointerCapture(ev.pointerId);
          }
          const from = fromRef.current;
          const drop = rowAt(ev.clientX, ev.clientY) ?? overRef.current;
          const to =
            activeRef.current || (drop != null && drop !== from) ? drop : from;
          fromRef.current = null;
          overRef.current = null;
          originRef.current = null;
          activeRef.current = false;
          pointerIdRef.current = null;
          document.body.classList.remove("is-reordering");
          setDragging(null);
          setOver(null);
          if (from != null && to != null && from !== to) {
            void onMoveRef.current(from, to);
          }
        }

        window.addEventListener("pointermove", onMovePtr);
        window.addEventListener("pointerup", finish);
        window.addEventListener("pointercancel", finish);
      },
    };
  }

  return { itemClass, itemProps, handleProps };
}
