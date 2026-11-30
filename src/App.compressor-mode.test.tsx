import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import { AdvancedPanel } from "./App";
import samples from "./wire-samples.json";
import { ADAPTIVE_STRENGTH_DEFAULT } from "./bindings";
import type {
  AdvancedSettings,
  AnalysisResult,
  CompressionPlan,
  GuardrailReadout,
  MasteringSettings,
  Preset,
} from "./bindings";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean })
  .IS_REACT_ACT_ENVIRONMENT = true;

const DEFAULT_ADVANCED: AdvancedSettings = {
  lufs_offset_db: null,
  ceiling_dbtp: null,
  width: null,
  warmth: null,
  presence_air: null,
  compression_mode: "preset",
  compression_density: null,
  compression_low_threshold_db: null,
  compression_low_ratio: null,
  compression_low_attack_ms: null,
  compression_low_release_ms: null,
  compression_mid_threshold_db: null,
  compression_mid_ratio: null,
  compression_mid_attack_ms: null,
  compression_mid_release_ms: null,
  compression_high_threshold_db: null,
  compression_high_ratio: null,
  compression_high_attack_ms: null,
  compression_high_release_ms: null,
  compression_link_stereo: null,
  bit_depth: null,
  target_sample_rate: null,
};

function makeSettings(
  advanced: Partial<AdvancedSettings> = {},
  preset: Preset = { kind: "universal" },
): MasteringSettings {
  return {
    preset,
    intensity: 0.5,
    eq_sub_db: 0,
    eq_low_db: 0,
    eq_low_mid_db: 0,
    eq_mid_db: 0,
    eq_high_mid_db: 0,
    eq_high_db: 0,
    eq_sparkle_db: 0,
    volume_match: false,
    input_gain_db: 0,
    output_gain_db: 0,
    delivery_profile: "streaming-universal",
    advanced: { ...DEFAULT_ADVANCED, ...advanced },
  };
}

async function renderAdvancedPanel(props: {
  analysis?: AnalysisResult;
  settings: MasteringSettings;
  onAdvanced?: (advanced: AdvancedSettings) => void;
  onInputGain?: (db: number) => void;
  onOutputGain?: (db: number) => void;
  onLoudnessTarget?: (targetLufs: number | null) => void;
  onDeliveryProfile?: (profile: MasteringSettings["delivery_profile"]) => void;
  onDeliveryBitDepth?: (bitDepth: number | null) => void;
  onDeliverySampleRate?: (sampleRate: number | null) => void;
  compressionPlan?: CompressionPlan | null;
  adaptiveReadout?: GuardrailReadout | null;
}): Promise<{ container: HTMLDivElement; root: Root }> {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const root = createRoot(container);
  await act(async () => {
    root.render(
      <AdvancedPanel
        analysis={props.analysis}
        settings={props.settings}
        onAdvanced={props.onAdvanced ?? vi.fn()}
        onInputGain={props.onInputGain ?? vi.fn()}
        onOutputGain={props.onOutputGain ?? vi.fn()}
        onLoudnessTarget={props.onLoudnessTarget ?? vi.fn()}
        onDeliveryProfile={props.onDeliveryProfile ?? vi.fn()}
        onDeliveryBitDepth={props.onDeliveryBitDepth ?? vi.fn()}
        onDeliverySampleRate={props.onDeliverySampleRate ?? vi.fn()}
        compressionPlan={props.compressionPlan ?? null}
        adaptiveReadout={props.adaptiveReadout ?? null}
      />,
    );
  });
  return { container, root };
}

function adaptiveCompressionPlan(): CompressionPlan {
  return {
    active: true,
    low: {
      threshold_db: -10.5,
      ratio: 1.3,
      density_mult: 0.8,
      threshold_lift_db: 2,
      ratio_mult: 0.9,
      adaptive: true,
    },
    mid: {
      threshold_db: -11,
      ratio: 1.35,
      density_mult: 0.84,
      threshold_lift_db: 1.6,
      ratio_mult: 0.92,
      adaptive: true,
    },
    high: {
      threshold_db: -9.5,
      ratio: 1.25,
      density_mult: 0.75,
      threshold_lift_db: 2.4,
      ratio_mult: 0.88,
      adaptive: true,
    },
    reasons: [
      {
        code: "low_band_dense",
        message: "Low band is already dense - easing compression there.",
      },
    ],
    guidance: "Low band is already dense - easing compression there.",
    digest:
      "compression eased low 20% / mid 16% / high 25%; stand-down 0.00; density confidence 1.00",
  };
}

function compressionInputs(container: Element): HTMLInputElement[] {
  return Array.from(
    container.querySelectorAll(".per-band-active-body input"),
  ).filter((input): input is HTMLInputElement => input instanceof HTMLInputElement);
}

function buttonNamed(container: Element, name: string): HTMLButtonElement {
  const button = Array.from(container.querySelectorAll("button")).find(
    (candidate) => candidate.textContent?.trim() === name,
  );
  if (!(button instanceof HTMLButtonElement)) {
    throw new Error(`${name} button not found`);
  }
  return button;
}

function makeAnalysis(dynamicRangeLu: number): AnalysisResult {
  const settings = makeSettings();
  return {
    track_id: "track-1",
    lufs_integrated: -14,
    lufs_short_term_max: -12,
    true_peak_dbtp: -1.2,
    dynamic_range_lu: dynamicRangeLu,
    spectral_balance: { low: 0.33, mid: 0.34, high: 0.33 },
    transient_density: 0.5,
    stereo_width: 0.5,
    recommended_universal: settings,
    measured_at_iso: "2026-05-26T00:00:00Z",
    inferred_role: null,
    role_confidence: null,
    inferred_character: null,
    character_confidence: null,
    spectral_balance_6band: null,
    transient_flux: null,
    stereo_correlation: null,
    dynamic_range_p95_p10_db: null,
    lufs_short_term_max_3s: null,
    energy_density_score: null,
  };
}

afterEach(() => {
  document.body.innerHTML = "";
});

// The JSON import types enum fields (such as smart_match.state) as plain
// strings; the sample is the real Rust shape, so view it as the binding type.
const SAMPLE_READOUT = samples.guardrail_readout as unknown as GuardrailReadout;

describe("AdvancedPanel compressor mode", () => {
  it("shows guarded backend bands and timings without changing Manual seed values", async () => {
    const onAdvanced = vi.fn();
    const band = { threshold_db: -7.2, ratio: 1.1, attack_ms: 18.25, release_ms: 241.2, makeup_db: 0.4 };
    const readout: GuardrailReadout = { ...SAMPLE_READOUT,
      compression: { active: true, low: band, mid: { ...band, threshold_db: -8.4 }, high: { ...band, threshold_db: -6.1 } } };
    const { container, root } = await renderAdvancedPanel({
      settings: makeSettings(), adaptiveReadout: readout, onAdvanced,
    });
    expect(container.querySelector(".compressor-preset-summary")?.textContent).toContain("Resolved compression after Adapt");
    expect(Array.from(container.querySelectorAll(".gr-meter-value"), node => node.textContent))
      .toEqual(["-7.2 dB · 1.1:1", "-8.4 dB · 1.1:1", "-6.1 dB · 1.1:1"]);
    expect(container.querySelector(".gr-meter")?.getAttribute("title"))
      .toContain("attack 18.3 ms, release 241.2 ms, makeup 0.4 dB");
    expect(container.querySelector<HTMLInputElement>('input[type="range"][aria-label="Preset density"]')?.value).toBe("0.5");
    expect(onAdvanced).not.toHaveBeenCalled();
    await act(async () => buttonNamed(container, "Manual").click());
    expect(onAdvanced).toHaveBeenCalledWith(expect.objectContaining({
      compression_mode: "manual", compression_low_threshold_db: -12.5,
      compression_low_ratio: 1.45, compression_low_attack_ms: 15, compression_low_release_ms: 250,
    }));
    await act(async () => root.unmount());
  });

  it("labels missing resolved values as pre-Adapt and respects resolved bypass", async () => {
    const missing = await renderAdvancedPanel({ settings: makeSettings() });
    expect(missing.container.querySelector(".compressor-preset-summary")?.textContent).toContain("before Adapt");
    expect(missing.container.querySelector(".gr-meter")?.getAttribute("title")).toContain("resolved values unavailable");
    await act(async () => missing.root.unmount());
    const readout: GuardrailReadout = { ...SAMPLE_READOUT,
      compression: { ...samples.guardrail_readout.compression, active: false } };
    const inactive = await renderAdvancedPanel({ settings: makeSettings(), adaptiveReadout: readout });
    expect(inactive.container.querySelector(".compressor-preset-summary")?.textContent).toBe("Resolved compression: inactive.");
    expect(Array.from(inactive.container.querySelectorAll(".gr-meter-value"), node => node.textContent)).toEqual(["inactive", "inactive", "inactive"]);
    await act(async () => inactive.root.unmount());
  });

  it("does not show a reset button on delivery profile", async () => {
    const { container, root } = await renderAdvancedPanel({
      settings: makeSettings(),
    });

    expect(
      container.querySelector('button[aria-label="Reset delivery profile"]'),
    ).toBeNull();

    await act(async () => {
      root.unmount();
    });
  });

  it("does not show a reset button on delivery format", async () => {
    const { container, root } = await renderAdvancedPanel({
      settings: makeSettings(),
    });

    expect(
      container.querySelector('button[aria-label="Reset delivery format"]'),
    ).toBeNull();

    await act(async () => {
      root.unmount();
    });
  });

  it("resets the advanced controls section without touching compressor mode", async () => {
    const onAdvanced = vi.fn();
    const onInputGain = vi.fn();
    const onOutputGain = vi.fn();
    const settings = {
      ...makeSettings({
        lufs_offset_db: -20,
        ceiling_dbtp: -0.5,
        width: 0.95,
        warmth: 0.55,
        presence_air: 0.65,
        compression_density: 0.7,
        compression_mode: "manual",
        // Advanced layout plan L7: auto gain staging moved to the Loudness
        // Target block, so this card's reset leaves it as it is.
        auto_gain_staging: { enabled: true, priority: "reach_target" },
      }),
      input_gain_db: 2,
      output_gain_db: -6.5,
      delivery_profile: "custom" as const,
    };
    const { container, root } = await renderAdvancedPanel({
      settings,
      onAdvanced,
      onInputGain,
      onOutputGain,
    });

    await act(async () => {
      const button = container.querySelector(
        'button[aria-label="Reset advanced controls"]',
      );
      if (!(button instanceof HTMLButtonElement)) {
        throw new Error("Reset advanced controls button not found");
      }
      button.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(onInputGain).toHaveBeenCalledWith(0);
    expect(onOutputGain).toHaveBeenCalledWith(0);
    expect(onAdvanced).toHaveBeenCalledWith({
      ...settings.advanced,
      lufs_offset_db: null,
      ceiling_dbtp: null,
      width: null,
      warmth: null,
      presence_air: null,
      compression_density: null,
      // Reset now restores Adapt Strength to its explicit default too.
      adaptive_strength: ADAPTIVE_STRENGTH_DEFAULT,
    });
    // L7: the switch is untouched (it is no longer in this card).
    expect(onAdvanced.mock.calls[0][0].auto_gain_staging).toEqual({
      enabled: true,
      priority: "reach_target",
    });
    await act(async () => {
      root.unmount();
    });
  });

  it("resets the per-band compressor values without changing the selected mode", async () => {
    const onAdvanced = vi.fn();
    const settings = makeSettings({
      compression_mode: "manual",
      compression_density: 0.8,
      compression_link_stereo: false,
      compression_low_threshold_db: -18,
      compression_low_ratio: 3,
      compression_low_attack_ms: 15,
      compression_low_release_ms: 250,
      compression_mid_threshold_db: -20,
      compression_mid_ratio: 2,
      compression_mid_attack_ms: 20,
      compression_mid_release_ms: 300,
      compression_high_threshold_db: -22,
      compression_high_ratio: 1.8,
      compression_high_attack_ms: 5,
      compression_high_release_ms: 120,
    });
    const { container, root } = await renderAdvancedPanel({
      settings,
      onAdvanced,
    });

    await act(async () => {
      const button = container.querySelector(
        'button[aria-label="Reset per-band compressor"]',
      );
      if (!(button instanceof HTMLButtonElement)) {
        throw new Error("Reset per-band compressor button not found");
      }
      button.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });

    expect(onAdvanced).toHaveBeenCalledWith({
      ...settings.advanced,
      compression_mode: "manual",
      compression_density: null,
      compression_link_stereo: null,
      compression_low_threshold_db: -12.5,
      compression_low_ratio: 1.45,
      compression_low_attack_ms: 15,
      compression_low_release_ms: 250,
      compression_mid_threshold_db: -12.5,
      compression_mid_ratio: 1.45,
      compression_mid_attack_ms: 15,
      compression_mid_release_ms: 250,
      compression_high_threshold_db: -12.5,
      compression_high_ratio: 1.45,
      compression_high_attack_ms: 15,
      compression_high_release_ms: 250,
    });
    await act(async () => {
      root.unmount();
    });
  });

  it("keeps per-band compressor controls inactive until Manual is selected", async () => {
    const preset = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "preset" }),
    });
    expect(preset.container.textContent).toContain(
      "Preset values from Universal.",
    );
    expect(preset.container.textContent).toContain(
      "Preset compression before Adapt · -12.5 dB · 1.4:1 · 15 ms · 250 ms",
    );
    expect(preset.container.textContent).not.toContain("LOWMIDHIGH");
    expect(compressionInputs(preset.container).every((input) => input.disabled)).toBe(
      true,
    );
    await act(async () => {
      preset.root.unmount();
    });

    const manual = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "manual" }),
    });
    expect(manual.container.textContent).toContain(
      "Manual values replace preset compression.",
    );
    expect(compressionInputs(manual.container).some((input) => input.disabled)).toBe(
      false,
    );
    await act(async () => {
      manual.root.unmount();
    });

    const off = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "off" }),
    });
    expect(off.container.textContent).toContain("Creative compressor bypassed");
    expect(off.container.textContent).toContain("Off");
    expect(compressionInputs(off.container).every((input) => input.disabled)).toBe(
      true,
    );
    await act(async () => {
      off.root.unmount();
    });
  });

  it("uses compact compressor knobs in Manual mode", async () => {
    const onAdvanced = vi.fn();
    const { container, root } = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "manual" }),
      onAdvanced,
    });

    expect(container.querySelector(".compressor-knob-grid")).not.toBeNull();
    expect(container.textContent).toContain("Threshold");
    expect(container.textContent).toContain("Ratio");
    expect(container.textContent).toContain("Attack");
    expect(container.textContent).toContain("Release");
    expect(container.querySelectorAll(".compressor-knob-grid .knob")).toHaveLength(4);
    expect(container.querySelector(".compression-band-column")).toBeNull();

    const threshold = container.querySelector('input[aria-label="Threshold"]');
    expect(threshold).toBeInstanceOf(HTMLInputElement);
    expect((threshold as HTMLInputElement).value).toBe("-12.5");
    await act(async () => {
      root.unmount();
    });
  });

  it("shows preset compressor readouts instead of stale manual values", async () => {
    const universal = await renderAdvancedPanel({
      settings: makeSettings({
        compression_mode: "preset",
        compression_low_threshold_db: -22,
        compression_low_ratio: 2.6,
        compression_low_attack_ms: 25,
        compression_low_release_ms: 280,
      }),
    });
    expect(universal.container.textContent).toContain(
      "Preset values from Universal.",
    );
    expect(universal.container.textContent).toContain(
      "Preset compression before Adapt · -12.5 dB · 1.4:1 · 15 ms · 250 ms",
    );
    expect(universal.container.textContent).not.toContain("-22.0 dB");
    expect(universal.container.textContent).not.toContain("2.6:1");
    await act(async () => {
      universal.root.unmount();
    });

    const tape = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "preset" }, { kind: "tape" }),
    });
    expect(tape.container.textContent).toContain("Preset values from Tape.");
    expect(tape.container.textContent).toContain(
      "Preset compression before Adapt · -16.0 dB · 1.6:1 · 30 ms · 400 ms",
    );
    await act(async () => {
      tape.root.unmount();
    });
  });

  it("parks Density Auto at the requested preset default independently of Adapt", async () => {
    for (const kind of ["universal", "tape", "custom"] as const) {
      for (const strength of [0, 0.5, 1]) {
        const settings = makeSettings(
          { adaptive_strength: strength },
          kind === "custom" ? { kind, id: "density-auto-test" } : { kind },
        );
        const onAdvanced = vi.fn();
        const { container, root } = await renderAdvancedPanel({ settings, onAdvanced });
        const slider = container.querySelector<HTMLInputElement>('input[type="range"][aria-label="Preset density"]')!;
        expect(slider.value).toBe(kind === "custom" ? "0" : "0.5");
        expect(settings.advanced.compression_density).toBeNull();
        expect(onAdvanced).not.toHaveBeenCalled();
        expect(container.querySelector(".compressor-density-field")?.textContent).toContain(
          kind === "custom" ? "0.00" : "0.50",
        );
        await act(async () => { root.unmount(); });
      }
    }
  });

  it("preserves explicit Density, and resetting requests null without materializing Auto", async () => {
    for (const density of [0, 0.8]) {
      const settings = makeSettings({ compression_density: density });
      const onAdvanced = vi.fn();
      const { container, root } = await renderAdvancedPanel({ settings, onAdvanced });
      const slider = container.querySelector<HTMLInputElement>('input[type="range"][aria-label="Preset density"]')!;
      expect(slider.value).toBe(String(density));
      await act(async () => { slider.dispatchEvent(new MouseEvent("dblclick", { bubbles: true })); });
      expect(onAdvanced).toHaveBeenCalledWith({ ...settings.advanced, compression_density: null });
      expect(settings.advanced.compression_density).toBe(density);
      await act(async () => { root.unmount(); });
    }
  });

  it("labels density-zero preset compression as inactive instead of showing identity values", async () => {
    const { container, root } = await renderAdvancedPanel({
      settings: makeSettings({
        compression_mode: "preset",
        compression_density: 0,
      }),
    });

    expect(container.textContent).toContain(
      "Preset compression inactive · Density 0.00",
    );
    expect(container.textContent).not.toContain("0.0 dB · 1.0:1");

    await act(async () => {
      root.unmount();
    });
  });

  it("materializes preset compressor values when the user chooses Manual", async () => {
    const onAdvanced = vi.fn();
    const { container, root } = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "preset" }),
      onAdvanced,
    });

    await act(async () => {
      buttonNamed(container, "Manual").dispatchEvent(
        new MouseEvent("click", { bubbles: true }),
      );
    });

    expect(onAdvanced).toHaveBeenCalledWith(
      expect.objectContaining({
        compression_mode: "manual",
        compression_low_threshold_db: -12.5,
        compression_low_ratio: 1.45,
        compression_low_attack_ms: 15,
        compression_low_release_ms: 250,
        compression_mid_threshold_db: -12.5,
        compression_mid_ratio: 1.45,
        compression_mid_attack_ms: 15,
        compression_mid_release_ms: 250,
        compression_high_threshold_db: -12.5,
        compression_high_ratio: 1.45,
        compression_high_attack_ms: 15,
        compression_high_release_ms: 250,
      }),
    );

    await act(async () => {
      root.unmount();
    });
  });

  it("Compressor Off mutates only compression_mode, leaving limiter/ceiling/LUFS/format intact", async () => {
    // Non-negotiable (PRODUCT.md): the Off tab bypasses *creative* compression
    // only. It must not touch the limiter, ceiling protection, LUFS landing, or
    // the delivery format — those live in other `advanced` fields. Seed every
    // such field with a non-default value and prove switching to Off flips
    // exactly one key.
    const seededAdvanced: Partial<AdvancedSettings> = {
      ceiling_dbtp: -2, // ceiling protection
      lufs_offset_db: -13, // LUFS landing
      bit_depth: 24, // delivery format
      target_sample_rate: 96_000, // delivery format
      compression_low_threshold_db: -18, // a manual band override
      compression_low_ratio: 2.0,
      compression_mode: "preset",
    };
    const onAdvanced = vi.fn();
    const { container, root } = await renderAdvancedPanel({
      settings: makeSettings(seededAdvanced),
      onAdvanced,
    });

    await act(async () => {
      buttonNamed(container, "Off").dispatchEvent(
        new MouseEvent("click", { bubbles: true }),
      );
    });

    expect(onAdvanced).toHaveBeenCalledTimes(1);
    expect(onAdvanced).toHaveBeenCalledWith({
      ...DEFAULT_ADVANCED,
      ...seededAdvanced,
      compression_mode: "off",
    });

    await act(async () => {
      root.unmount();
    });
  });

  it("uses preset fallback labels and source guidance instead of Auto copy", async () => {
    const manual = await renderAdvancedPanel({
      analysis: makeAnalysis(4.8),
      settings: makeSettings({ compression_mode: "manual" }),
    });

    expect(manual.container.textContent).toContain("-12.5 dB");
    expect(manual.container.textContent).not.toContain("Auto · -12.5 dB");

    await act(async () => {
      manual.root.unmount();
    });

    const preset = await renderAdvancedPanel({
      analysis: makeAnalysis(4.8),
      settings: makeSettings({ compression_mode: "preset" }),
    });
    expect(preset.container.textContent).toContain("Source loudness range (LRA) is low");

    await act(async () => {
      preset.root.unmount();
    });
  });

  it("renders backend-resolved Adaptive tags, guidance, and values only in Preset mode", async () => {
    const plan = adaptiveCompressionPlan();
    const preset = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "preset" }),
      compressionPlan: plan,
    });

    expect(preset.container.querySelectorAll(".compressor-adaptive-tag")).toHaveLength(3);
    expect(preset.container.textContent).toContain(
      "Low band is already dense - easing compression there.",
    );
    expect(preset.container.textContent).toContain("Low -10.5 dB · 1.3:1");
    expect(preset.container.textContent).toContain("Mid -11.0 dB · 1.4:1");
    expect(preset.container.textContent).toContain("High -9.5 dB · 1.3:1");

    await act(async () => {
      preset.root.unmount();
    });

    const manual = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "manual" }),
      compressionPlan: plan,
    });
    expect(manual.container.querySelector(".compressor-adaptive-tag")).toBeNull();
    expect(manual.container.textContent).not.toContain("Low band is already dense");
    await act(async () => {
      manual.root.unmount();
    });

    const off = await renderAdvancedPanel({
      settings: makeSettings({ compression_mode: "off" }),
      compressionPlan: plan,
    });
    expect(off.container.querySelector(".compressor-adaptive-tag")).toBeNull();
    expect(off.container.textContent).not.toContain("Low band is already dense");
    await act(async () => {
      off.root.unmount();
    });
  });
});
