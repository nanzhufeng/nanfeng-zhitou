import { useEffect, useRef } from 'react';

const eventName = 'nanfeng:android-back';
const handlers = new Map<symbol, { priority: number; close: () => void; eligible: () => boolean }>();
function firstEligibleLayer(priority?: number) {
  // Only the foremost registered UI owns this request; never broadcast Escape.
  return [...handlers.values()].filter(handler=>(priority===undefined||handler.priority===priority)&&handler.eligible()).reverse().sort((a, b) => b.priority - a.priority)[0];
}
export function closeMobileBackLayer(priority: number): boolean {
  const top = firstEligibleLayer(priority);
  if (!top) return false;
  top.close();
  return true;
}
function dispatch(event: Event) {
  const top = firstEligibleLayer();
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
