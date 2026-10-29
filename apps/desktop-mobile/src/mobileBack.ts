import { useEffect, useRef } from 'react';

const eventName = 'nanfeng:android-back';
const handlers = new Map<symbol, { priority: number; close: () => void; eligible: () => boolean }>();
function dispatch(event: Event) {
  // Only the foremost registered UI owns this request; never broadcast Escape.
  const top = [...handlers.values()].filter(handler=>handler.eligible()).reverse().sort((a, b) => b.priority - a.priority)[0];
  if (!top) return;
  event.preventDefault();
  top.close();
}

export function useMobileBack(enabled: boolean, close: () => void, priority: number, eligible?: () => boolean) {
  const current = useRef(close); current.current = close;
  const eligibility = useRef(eligible); eligibility.current = eligible;
  useEffect(() => {
    if (!enabled) return;
    const token = Symbol('mobile-back');
    if (!handlers.size) window.addEventListener(eventName, dispatch);
    handlers.set(token, { priority, close: () => current.current(), eligible: () => eligibility.current?.() ?? true });
    return () => {
      handlers.delete(token);
      if (!handlers.size) window.removeEventListener(eventName, dispatch);
    };
  }, [enabled, priority]);
}
