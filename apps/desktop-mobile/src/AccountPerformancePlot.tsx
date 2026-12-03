import {startTransition, useEffect, useLayoutEffect, useRef, useState, type PointerEvent, type ReactNode} from 'react';
import type {AccountPerformance} from './accountAnalysis';

type Gesture = {
  node: HTMLDivElement;
  id: number;
  x: number;
  y: number;
  scale: number;
  left: number;
  tracking: boolean;
  hold?: ReturnType<typeof setTimeout>;
};

type Props = {
  dates: number[];
  start: number;
  end: number;
  metric: string;
  cursorDate?: number | null;
  onCursorDate: (at: number | null) => void;
  performance?: AccountPerformance;
  method: string;
  index?: string;
  x: (at: number) => number;
  pointY: (at: number) => number | undefined;
  indexPointY: ReadonlyMap<number, number>;
  reading: (at: number) => ReactNode;
  onlyPoint?: number;
  children: ReactNode;
};

export function nearestChartDate(dates: readonly number[], at: number) {
  let first = 0, last = dates.length - 1;
  while (first < last) {
    const middle = (first + last) >>> 1;
    if (dates[middle] < at) first = middle + 1;
    else last = middle;
  }
  return first > 0 && at - dates[first - 1] <= dates[first] - at ? first - 1 : first;
}

const date = (at: number) => new Date(at).toISOString().slice(0, 10);
const chartWidth = 600;
const chartHeight = 246;
const viewBox = `0 0 ${chartWidth} ${chartHeight}`;
const chartUnit = (value: number) => `${value / chartWidth * 100}cqw`;

export function AccountPerformancePlot({dates, start, end, metric, cursorDate, onCursorDate, performance, method, index, x, pointY, indexPointY, reading, onlyPoint, children}: Props) {
  const plot = useRef<HTMLDivElement>(null);
  const svg = useRef<SVGSVGElement>(null);
  const scrubber = useRef<HTMLInputElement>(null);
  const gesture = useRef<Gesture | null>(null);
  const scrubbing = useRef<{node: HTMLInputElement; id: number} | null>(null);
  const pending = useRef<number | null>(null);
  const frame = useRef<number | null>(null);
  const [preview, setPreview] = useState<number | null>();
  const previousPreview = useRef<number | null | undefined>(undefined);
  const readAt = preview === undefined ? cursorDate : preview;
  const cursor = readAt == null ? dates.length - 1 : nearestChartDate(dates, readAt);
  const selected = readAt == null ? undefined : dates[cursor];
  const marker = selected ?? onlyPoint;
  const markerY = marker == null ? undefined : pointY(marker);
  const indexMarkerY = selected == null ? undefined : indexPointY.get(selected);
  const updatePreview = (at: number | null | undefined) => {
    if (at !== previousPreview.current) {
      previousPreview.current = at;
      setPreview(at);
    }
  };

  function stop() {
    const current = gesture.current;
    const slider = scrubbing.current;
    gesture.current = null;
    scrubbing.current = null;
    clearTimeout(current?.hold);
    if (frame.current != null) window.cancelAnimationFrame(frame.current);
    frame.current = null;
    pending.current = null;
    if (current?.node.hasPointerCapture?.(current.id)) current.node.releasePointerCapture(current.id);
    if (slider?.node.hasPointerCapture?.(slider.id)) slider.node.releasePointerCapture(slider.id);
  }

  function queuePreview(at: number | undefined) {
    if (at == null) return;
    pending.current = at;
    if (frame.current != null) return;
    frame.current = window.requestAnimationFrame(() => {
      frame.current = null;
      if (pending.current != null) updatePreview(pending.current);
    });
  }

  function commit(at: number | null) {
    updatePreview(at);
    startTransition(() => onCursorDate(at));
  }

  function restoreThumb() {
    if (!scrubber.current) return;
    const index = cursorDate == null ? dates.length - 1 : nearestChartDate(dates, cursorDate);
    scrubber.current.value = String(Math.max(0, index));
  }

  useLayoutEffect(() => {
    updatePreview(undefined);
    restoreThumb();
    return stop;
  }, [performance?.account, performance?.points[0]?.source, performance?.points.at(-1)?.source,
    performance?.reported_daily?.mwr_sha256, method, metric, index, start, end]);

  useLayoutEffect(() => {
    if (!gesture.current && !scrubbing.current && previousPreview.current === (cursorDate ?? null)) updatePreview(undefined);
  }, [cursorDate]);

  useLayoutEffect(() => {
    // Let the native range own the moving thumb until its pointer is released.
    if (scrubber.current && !scrubbing.current) scrubber.current.value = String(Math.max(0, cursor));
  }, [cursor, dates.length]);

  useEffect(() => {
    if (readAt == null) return;
    const dismiss = (event: MouseEvent) => {
      if (plot.current && !event.composedPath().includes(plot.current)) {
        stop();
        commit(null);
      }
    };
    document.addEventListener('click', dismiss, true);
    return () => document.removeEventListener('click', dismiss, true);
  }, [readAt != null, onCursorDate]);

  function atX(clientX: number, current: Gesture) {
    const at = start + ((clientX - current.left) / current.scale - 62) / 516 * (end - start);
    return dates[nearestChartDate(dates, at)];
  }

  function begin(event: PointerEvent<HTMLDivElement>) {
    if (!event.isPrimary || event.button !== 0 || gesture.current || scrubbing.current || !dates.length) return;
    const node = event.currentTarget;
    const bounds = svg.current?.getBoundingClientRect();
    if (!bounds) return;
    const scale = Math.min(bounds.width / chartWidth, bounds.height / chartHeight);
    if (!scale) return;
    const current: Gesture = {
      node, id: event.pointerId, x: event.clientX, y: event.clientY,
      left: bounds.left + (bounds.width - chartWidth * scale) / 2,
      scale, tracking: event.pointerType !== 'touch',
    };
    gesture.current = current;
    const activate = () => {
      current.tracking = true;
      node.setPointerCapture?.(current.id);
      updatePreview(atX(current.x, current));
    };
    if (current.tracking) activate();
    else current.hold = setTimeout(activate, 320);
  }

  function move(event: PointerEvent<HTMLDivElement>) {
    const current = gesture.current;
    if (current?.id !== event.pointerId) return;
    if (!current.tracking) {
      const horizontal = Math.abs(event.clientX - current.x);
      const vertical = Math.abs(event.clientY - current.y);
      if (vertical >= 8 && vertical >= horizontal) { stop(); return; }
      if (horizontal < 6 || horizontal <= vertical) return;
      clearTimeout(current.hold);
      current.tracking = true;
      current.node.setPointerCapture?.(current.id);
    }
    queuePreview(atX(event.clientX, current));
  }

  function endGesture(event: PointerEvent<HTMLDivElement>) {
    const current = gesture.current;
    if (current?.id !== event.pointerId) return;
    const horizontal = Math.abs(event.clientX - current.x);
    const vertical = Math.abs(event.clientY - current.y);
    const at = current.tracking || Math.max(horizontal, vertical) < 8
      ? atX(event.clientX, current) : null;
    stop();
    if (at != null) commit(at);
  }

  function cancelGesture(event: PointerEvent<HTMLDivElement>) {
    if (gesture.current?.id !== event.pointerId) return;
    stop();
    updatePreview(undefined);
  }

  function beginScrubbing(event: PointerEvent<HTMLInputElement>) {
    if (!event.isPrimary || event.button !== 0 || gesture.current || scrubbing.current || !dates.length) return;
    scrubbing.current = {node: event.currentTarget, id: event.pointerId};
    event.currentTarget.setPointerCapture?.(event.pointerId);
  }

  function endScrubbing(event: PointerEvent<HTMLInputElement>) {
    if (scrubbing.current?.id !== event.pointerId) return;
    const at = dates[Number(event.currentTarget.value)];
    stop();
    if (at != null) commit(at);
  }

  function cancelScrubbing(event: PointerEvent<HTMLInputElement>) {
    if (scrubbing.current?.id !== event.pointerId) return;
    stop();
    updatePreview(undefined);
    restoreThumb();
  }

  return <div className="analysis-plot-wrap" ref={plot}>
    {selected != null && reading(selected)}
    <div className="analysis-chart-hit-area" onPointerDown={begin} onPointerMove={move} onPointerUp={endGesture}
      onPointerCancel={cancelGesture} onLostPointerCapture={event=>{
        // The implicit touch capture on an SVG child ends when the hit area takes over.
        if(event.target===event.currentTarget)cancelGesture(event);
      }}>
     <div className="analysis-chart-stage">
      <svg ref={svg} className="analysis-return-chart" viewBox={viewBox} role="img" aria-label={metric+'历史曲线'}>
        {children}
      </svg>
      {(selected != null || markerY != null) && <div className="analysis-cursor-layer" aria-hidden="true">
        <div className="analysis-cursor-coordinates">
          {selected != null && <span className="analysis-chart-cursor" style={{transform:`translate3d(${chartUnit(x(selected))}, 0, 0)`}}/>}
          {marker != null && markerY != null && <span className="analysis-chart-point" style={{transform:`translate3d(${chartUnit(x(marker))}, ${chartUnit(markerY)}, 0)`}}/>}
          {selected != null && indexMarkerY != null && <span className="analysis-chart-index-point" style={{transform:`translate3d(${chartUnit(x(selected))}, ${chartUnit(indexMarkerY)}, 0)`}}/>}
        </div>
      </div>}
     </div>
     <div className="analysis-chart-axis"><span>{date(start)}</span><span>{date(end)}</span></div>
    </div>
    <input ref={scrubber} className="analysis-chart-scrubber" aria-label="收益曲线日期" type="range" min="0"
      max={Math.max(0, dates.length - 1)} defaultValue={Math.max(0, cursor)}
      onPointerDown={beginScrubbing} onPointerUp={endScrubbing}
      onPointerCancel={cancelScrubbing} onLostPointerCapture={cancelScrubbing}
      onInput={event => {
        const at = dates[Number(event.currentTarget.value)];
        if (scrubbing.current) queuePreview(at);
        else if (at != null) commit(at);
      }}/>
  </div>;
}
