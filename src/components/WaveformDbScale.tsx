import { useEffect, useRef, useState } from "react";
import { dbScaleTicks, MAIN_WAVEFORM_FILL } from "../lib/waveform-geometry";

/// The dB labels beside the main waveform (beta-fix S11).
///
/// The waveform is linear in amplitude and centred on silence, so -6 dB (half
/// amplitude) belongs halfway between the centre line and full scale, not a
/// quarter of the way. The scale used to space 0, -6, -12, -18, -24 evenly
/// down the column twice, which put every label in the wrong place and a "-24"
/// on the silent centre line. Each label now sits where a peak of that level
/// reaches, using the bars' own transform (fill factor included), mirrored
/// below the centre; labels that would collide at the current height are
/// left out.
export function WaveformDbScale({ fill = MAIN_WAVEFORM_FILL }: { fill?: number }) {
  const ref = useRef<HTMLDivElement | null>(null);
  const [size, setSize] = useState({ height: 0, label: 10 });
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () => {
      const label = el.querySelector(".wf-db-tick")?.getBoundingClientRect().height;
      setSize({
        height: el.getBoundingClientRect().height,
        label: label && label > 0 ? label : 10,
      });
    };
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  const ticks = dbScaleTicks(size.height, size.label, fill);
  return (
    <div className="wf-db-scale" aria-hidden ref={ref}>
      {ticks.map((tick) => (
        <span
          key={`${tick.half}-${tick.db}`}
          className={`wf-db-tick${tick.db === 0 ? " wf-db-tick-full" : ""}`}
          style={{ top: `${(tick.top * 100).toFixed(3)}%` }}
        >
          {tick.db}
        </span>
      ))}
    </div>
  );
}
