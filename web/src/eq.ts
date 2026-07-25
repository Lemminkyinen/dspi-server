/// <reference lib="dom" />

import {
  FilterPacket,
  FilterType,
  getAllEq,
  getChannelPreamp,
  getEqBand,
  getPreamp,
  setAllEq,
  setChannelPreamp,
  setEqBand,
  setPreamp,
} from "./api.ts";
import { parse, stringify } from "@std/toml";

declare const Plotly: {
  newPlot: (
    el: HTMLElement,
    data: unknown[],
    layout?: unknown,
    config?: unknown,
  ) => Promise<void>;
  react: (
    el: HTMLElement,
    data: unknown[],
    layout?: unknown,
    config?: unknown,
  ) => Promise<void>;
};

type EqUiHandle = {
  setSampleRate: (sampleRate: number) => void;
  setGlobalPreamp: (gainDb: number) => void;
  setChannelPreamp: (gainDb: number) => void;
  refresh: () => Promise<void>;
};

const EQ_CHANNEL_IDS = [0, 1];
const EQ_BANDS = Array.from({ length: 10 }, (_, i) => i);

const FILTER_TYPES: ReadonlyArray<{ value: FilterType; label: string }> = [
  { value: "Flat", label: "Flat" },
  { value: "Peak", label: "Peak" },
  { value: "LowShelf", label: "Low shelf" },
  { value: "HighShelf", label: "High shelf" },
  { value: "LowPass", label: "Low-pass" },
  { value: "HighPass", label: "High-pass" },
];

type Coeffs = {
  b0: number;
  b1: number;
  b2: number;
  a1: number;
  a2: number;
};

function clamp(value: number, min: number, max: number) {
  return Math.max(min, Math.min(max, value));
}

function cssVar(name: string) {
  return getComputedStyle(document.documentElement).getPropertyValue(name)
    .trim();
}

function defaultPacket(channel: number, band: number): FilterPacket {
  return {
    channel,
    band,
    filter_type: "Flat",
    reserved: 0,
    freq: 1000,
    q: 0.707,
    gain_db: 0,
  };
}

function logSpace(min: number, max: number, points: number): number[] {
  const start = Math.log10(min);
  const end = Math.log10(max);
  return Array.from({ length: points }, (_, i) => {
    const t = i / (points - 1);
    return 10 ** (start + (end - start) * t);
  });
}

function normalize(
  b0: number,
  b1: number,
  b2: number,
  a0: number,
  a1: number,
  a2: number,
): Coeffs {
  return {
    b0: b0 / a0,
    b1: b1 / a0,
    b2: b2 / a0,
    a1: a1 / a0,
    a2: a2 / a0,
  };
}

function biquadCoeffs(packet: FilterPacket, fs: number): Coeffs | null {
  const type = packet.filter_type;
  const f0 = clamp(packet.freq || 1000, 20, fs / 2 - 1);
  const q = clamp(packet.q || 0.707, 0.1, 20);
  const gain = clamp(packet.gain_db || 0, -24, 24);

  if (type === "Flat") return null;

  const A = 10 ** (gain / 40);
  const w0 = (2 * Math.PI * f0) / fs;
  const cosw0 = Math.cos(w0);
  const sinw0 = Math.sin(w0);
  const alpha = sinw0 / (2 * q);

  if (type === "Peak") {
    return normalize(
      1 + alpha * A,
      -2 * cosw0,
      1 - alpha * A,
      1 + alpha / A,
      -2 * cosw0,
      1 - alpha / A,
    );
  }

  if (type === "LowPass") {
    return normalize(
      (1 - cosw0) / 2,
      1 - cosw0,
      (1 - cosw0) / 2,
      1 + alpha,
      -2 * cosw0,
      1 - alpha,
    );
  }

  if (type === "HighPass") {
    return normalize(
      (1 + cosw0) / 2,
      -(1 + cosw0),
      (1 + cosw0) / 2,
      1 + alpha,
      -2 * cosw0,
      1 - alpha,
    );
  }

  const S = clamp(q, 0.1, 2.0);
  const alphaShelf = (sinw0 / 2) *
    Math.sqrt((A + 1 / A) * (1 / S - 1) + 2);

  if (type === "LowShelf") {
    return normalize(
      A * ((A + 1) - (A - 1) * cosw0 + 2 * Math.sqrt(A) * alphaShelf),
      2 * A * ((A - 1) - (A + 1) * cosw0),
      A * ((A + 1) - (A - 1) * cosw0 - 2 * Math.sqrt(A) * alphaShelf),
      (A + 1) + (A - 1) * cosw0 + 2 * Math.sqrt(A) * alphaShelf,
      -2 * ((A - 1) + (A + 1) * cosw0),
      (A + 1) + (A - 1) * cosw0 - 2 * Math.sqrt(A) * alphaShelf,
    );
  }

  if (type === "HighShelf") {
    return normalize(
      A * ((A + 1) + (A - 1) * cosw0 + 2 * Math.sqrt(A) * alphaShelf),
      -2 * A * ((A - 1) + (A + 1) * cosw0),
      A * ((A + 1) + (A - 1) * cosw0 - 2 * Math.sqrt(A) * alphaShelf),
      (A + 1) - (A - 1) * cosw0 + 2 * Math.sqrt(A) * alphaShelf,
      2 * ((A - 1) - (A + 1) * cosw0),
      (A + 1) - (A - 1) * cosw0 - 2 * Math.sqrt(A) * alphaShelf,
    );
  }

  return null;
}

function biquadMagnitudeDb(
  packet: FilterPacket,
  f: number,
  fs: number,
): number {
  const coeffs = biquadCoeffs(packet, fs);
  if (!coeffs) return 0;

  const w = (2 * Math.PI * f) / fs;
  const cw = Math.cos(w);
  const sw = Math.sin(w);
  const c2w = Math.cos(2 * w);
  const s2w = Math.sin(2 * w);

  const nr = coeffs.b0 + coeffs.b1 * cw + coeffs.b2 * c2w;
  const ni = -(coeffs.b1 * sw + coeffs.b2 * s2w);

  const dr = 1 + coeffs.a1 * cw + coeffs.a2 * c2w;
  const di = -(coeffs.a1 * sw + coeffs.a2 * s2w);

  const num = nr * nr + ni * ni;
  const den = dr * dr + di * di;
  const mag = Math.sqrt(num / den);

  return 20 * Math.log10(Math.max(mag, 1e-9));
}

export function mountEqEditor(
  onPreampChange?: (channel: number, value: number) => void,
): EqUiHandle {
  const channelSelect = document.querySelector(
    "#eq-channel",
  ) as HTMLSelectElement;
  const statusEl = document.querySelector("#eq-status") as HTMLElement;
  const messageEl = document.querySelector("#eq-message") as HTMLElement;
  const rowsEl = document.querySelector("#eq-rows") as HTMLElement;
  const chartEl = document.querySelector("#eq-chart") as HTMLElement;

  let currentChannel = EQ_CHANNEL_IDS[0];
  let sampleRate = 48000;
  let globalPreamp = 0;
  let channelPreamp = 0;
  let bypassCache = false;
  const allPackets: Record<number, FilterPacket[]> = {};
  const activeBands: Record<number, Set<number>> = {};

  const preampRow = document.querySelector("#eq-preamp-row") as HTMLElement;
  let preampNumber: HTMLInputElement;
  let chartReady = false;

  function setStatus(
    text: string,
    state: "neutral" | "success" | "danger" = "neutral",
  ) {
    statusEl.textContent = text;
    statusEl.className = "pill";
    if (state === "success") statusEl.classList.add("pill-success");
    if (state === "danger") statusEl.classList.add("pill-danger");
  }

  function setMessage(text: string, isError = false) {
    messageEl.textContent = text;
    messageEl.style.color = isError ? "var(--danger)" : "var(--text-muted)";
  }

  function createTypeOptions(selected: FilterType) {
    return FILTER_TYPES.map((type) => {
      const isSelected = type.value === selected ? "selected" : "";
      return `<option value="${type.value}" ${isSelected}>${type.label}</option>`;
    }).join("");
  }

  function readRow(row: HTMLElement): FilterPacket {
    const band = Number(row.dataset.band);
    const freq = Number(
      (row.querySelector('[data-role="freq"]') as HTMLInputElement).value,
    );
    const q = Number(
      (row.querySelector('[data-role="q"]') as HTMLInputElement).value,
    );
    const gain_db = Number(
      (row.querySelector('[data-role="gain"]') as HTMLInputElement).value,
    );
    const filter_type =
      (row.querySelector('[data-role="type"]') as HTMLSelectElement)
        .value as FilterType;

    return {
      channel: currentChannel,
      band,
      filter_type,
      reserved: 0,
      freq,
      q,
      gain_db,
    };
  }

  function updatePacketFromRow(row: HTMLElement) {
    const packet = readRow(row);
    const bandIndex = packet.band;

    if (!allPackets[currentChannel]) {
      allPackets[currentChannel] = EQ_BANDS.map((_, i) => defaultPacket(currentChannel, i));
    }

    const oldPacket = allPackets[currentChannel][bandIndex];
    allPackets[currentChannel][bandIndex] = packet;

    if (!activeBands[currentChannel]) {
      activeBands[currentChannel] = new Set();
    }

    const typeChanged = oldPacket.filter_type !== packet.filter_type;
    if (typeChanged) {
      if (packet.filter_type !== "Flat") {
        activeBands[currentChannel].add(bandIndex);
      } else {
        activeBands[currentChannel].delete(bandIndex);
      }
      renderRows();
    }

    void renderChart();
  }

  function renderRows() {
    rowsEl.innerHTML = "";

    const packets = allPackets[currentChannel] || EQ_BANDS.map((_, i) => defaultPacket(currentChannel, i));
    const active = activeBands[currentChannel] || new Set();

    packets.forEach((packet, bandIndex) => {
      if (!active.has(bandIndex)) return;

      const row = document.createElement("div");
      row.className = "eq-table-row";
      row.dataset.band = String(bandIndex);

      row.innerHTML = `
        <div class="eq-band-name">Band ${bandIndex + 1}</div>
        <div class="eq-cell">
          <input data-role="freq" type="number" min="20" max="22000" step="1" value="${packet.freq}" />
        </div>
        <div class="eq-cell">
          <select data-role="type" class="eq-type-select">${
        createTypeOptions(packet.filter_type)
      }</select>
        </div>
        <div class="eq-cell">
          <input data-role="gain" type="number" min="-24" max="24" step="0.1" value="${packet.gain_db}" />
        </div>
        <div class="eq-cell">
          <input data-role="q" type="number" min="0.1" max="20" step="0.01" value="${packet.q}" />
        </div>
        <div class="eq-cell">
          <button class="btn-delete-band" title="Delete Band" aria-label="Delete Band">✕</button>
        </div>
      `;

      const freqEl = row.querySelector(
        '[data-role="freq"]',
      ) as HTMLInputElement;
      const typeEl = row.querySelector(
        '[data-role="type"]',
      ) as HTMLSelectElement;
      const gainEl = row.querySelector(
        '[data-role="gain"]',
      ) as HTMLInputElement;
      const qEl = row.querySelector('[data-role="q"]') as HTMLInputElement;
      [freqEl, typeEl, gainEl, qEl].forEach((el) => {
        el.addEventListener("input", () => updatePacketFromRow(row));
      });

      const deleteBtn = row.querySelector(".btn-delete-band") as HTMLButtonElement;
      deleteBtn.addEventListener("click", async () => {
        active.delete(bandIndex);
        
        if (!allPackets[currentChannel]) {
          allPackets[currentChannel] = EQ_BANDS.map((_, i) => defaultPacket(currentChannel, i));
        }
        const packet = defaultPacket(currentChannel, bandIndex);
        allPackets[currentChannel][bandIndex] = packet;
        
        try {
          await setEqBand(packet);
        } catch (err) {
          console.error("Failed to reset band to flat", err);
        }
        
        renderRows();
        void renderChart();
      });

      rowsEl.appendChild(row);
    });
  }

  async function renderChart() {
    const freqs = logSpace(20, Math.min(sampleRate / 2, 22000), 320);

    const packets = allPackets[currentChannel] || EQ_BANDS.map((_, i) => defaultPacket(currentChannel, i));
    const eqOnly = freqs.map((f) =>
      packets.reduce(
        (acc, packet) => acc + biquadMagnitudeDb(packet, f, sampleRate),
        0,
      )
    );

    const withPreamp = eqOnly.map((v) => v + globalPreamp + channelPreamp);

    const dark =
      document.documentElement.getAttribute("data-theme") !== "light";

    const data = [
      {
        type: "scatter",
        mode: "lines",
        name: "EQ",
        x: freqs,
        y: eqOnly,
        line: {
          color: dark ? "#8dcfd0" : cssVar("--primary"),
          width: 2.5,
        },
        hovertemplate: "%{x:.0f} Hz · %{y:.2f} dB<extra>EQ</extra>",
      },
      {
        type: "scatter",
        mode: "lines",
        name: "EQ + Preamps",
        x: freqs,
        y: withPreamp,
        line: {
          color: dark ? "#f2c078" : "#b06c11",
          width: 3,
        },
        hovertemplate: "%{x:.0f} Hz · %{y:.2f} dB<extra>Total</extra>",
      },
    ];

    const layout = {
      margin: { l: 52, r: 18, t: 16, b: 44 },
      paper_bgcolor: cssVar("--surface"),
      plot_bgcolor: cssVar("--surface-2"),
      font: {
        color: cssVar("--text"),
        family: "Inter, sans-serif",
      },
      legend: {
        orientation: "h",
        y: 1.08,
        x: 0,
      },
      xaxis: {
        type: "log",
        title: "Frequency (Hz)",
        gridcolor: cssVar("--border"),
        tickvals: [20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000],
      },
      yaxis: {
        title: "Magnitude (dB)",
        gridcolor: cssVar("--border"),
        zerolinecolor: cssVar("--border"),
        range: [-24, 24],
      },
    };

    const config = {
      responsive: true,
      displayModeBar: false,
    };

    if (!chartReady) {
      await Plotly.newPlot(chartEl, data, layout, config);
      chartReady = true;
    } else {
      await Plotly.react(chartEl, data, layout, config);
    }
  }

  async function loadBand(
    channel: number,
    band: number,
  ): Promise<FilterPacket> {
    try {
      const loaded = await getEqBand(channel, band, bypassCache);
      return {
        ...loaded,
        channel,
        band,
      };
    } catch {
      return defaultPacket(channel, band);
    }
  }

  async function loadAllChannels() {
    setStatus("Loading EQ…");
    setMessage("Loading all channels…");

    try {
      const allPacketsList = await getAllEq(bypassCache);
      
      // Initialize structures
      EQ_CHANNEL_IDS.forEach(channel => {
        allPackets[channel] = [];
        activeBands[channel] = new Set();
      });

      // Group packets by channel
      allPacketsList.forEach(packet => {
        if (allPackets[packet.channel]) {
          allPackets[packet.channel].push(packet);
          if (packet.filter_type !== "Flat") {
            activeBands[packet.channel].add(packet.band);
          }
        }
      });
      
      // Sort by band to maintain order
      EQ_CHANNEL_IDS.forEach(channel => {
        allPackets[channel]?.sort((a, b) => a.band - b.band);
      });

    } catch (err) {
      console.error("Failed to load all EQ settings", err);
      setStatus("Load failed", "danger");
      setMessage("Could not load EQ settings", true);
      return;
    }

    try {
      const res = await getChannelPreamp(currentChannel);
      channelPreamp = res.value;
      initPreampRow();
      updatePreampUi(res.value);
    } catch (err) {
      console.error("Failed to load preamp", err);
      channelPreamp = 0;
      initPreampRow();
      updatePreampUi(0);
    }

    renderRows();
    await renderChart();

    setStatus("EQ ready", "success");
    setMessage(`Loaded all channels.`);
  }

  EQ_CHANNEL_IDS.forEach((channel) => {
    const option = document.createElement("option");
    option.value = String(channel);
    option.textContent = `Channel ${channel}`;
    channelSelect.appendChild(option);
  });

  channelSelect.value = String(currentChannel);

  channelSelect.addEventListener("change", async () => {
    currentChannel = Number(channelSelect.value);
    await loadAllChannels();
    renderRows();
    await renderChart();
  });

  const bypassBtn = document.querySelector("#eq-bypass-cache-btn") as HTMLButtonElement;
  bypassBtn.addEventListener("click", () => {
    bypassCache = !bypassCache;
    bypassBtn.textContent = `Bypass Cache: ${bypassCache ? "On" : "Off"}`;
    void loadAllChannels();
  });

  function updatePreampUi(v: number) {
    channelPreamp = v;
    if (preampNumber) preampNumber.value = String(v);
    const range = preampRow.querySelector(
      "#eq-preamp-range",
    ) as HTMLInputElement;
    if (range) range.value = String(v);
    void renderChart();
    onPreampChange?.(currentChannel, v);
  }

  function initPreampRow() {
    preampRow.innerHTML = `
      <div class="eq-band-name">Preamp</div>
      <div class="eq-cell" style="visibility: hidden">Empty</div>
      <div class="eq-cell" style="visibility: hidden">Empty</div>
      <div class="eq-cell">
        <input id="eq-preamp-number" type="number" min="-24" max="12" step="0.5" value="${channelPreamp}" />
      </div>
    `;

    preampNumber = preampRow.querySelector(
      "#eq-preamp-number",
    ) as HTMLInputElement;
    preampNumber.addEventListener("input", () => {
      const v = Number(preampNumber.value);
      if (!Number.isNaN(v)) {
        updatePreampUi(v);
      }
    });
  }

  initPreampRow();

  const saveAllBtn = document.querySelector("#eq-save-all-btn") as HTMLButtonElement;
  saveAllBtn.addEventListener("click", async () => {
    try {
      setStatus("Saving all...");
      setMessage("Saving all bands and preamp...");

      const active = activeBands[currentChannel] || new Set();
      const packetsToSave = (allPackets[currentChannel] || [])
        .filter((_, i) => active.has(i));

      const preamps = { [currentChannel]: channelPreamp };

      const updatedPackets = await setAllEq(packetsToSave, preamps);
      
      // Sync local state with the returned updated packets
      // since setAllEq returns the full state
      const updatedChannelPackets = updatedPackets.filter(p => p.channel === currentChannel);
      if (updatedChannelPackets.length > 0) {
        allPackets[currentChannel] = updatedChannelPackets;
      }

      setStatus("All saved", "success");
      setMessage(`Saved all bands and preamp for channel ${currentChannel}.`);
    } catch (err) {
      const text = err instanceof Error ? err.message : String(err);
      setStatus("Save failed", "danger");
      setMessage(text, true);
    }
  });

  const addBandBtn = document.querySelector("#eq-add-band-btn") as HTMLButtonElement;
  addBandBtn.addEventListener("click", () => {
    if (!activeBands[currentChannel]) {
      activeBands[currentChannel] = new Set();
    }

    const nextBand = EQ_BANDS.find((b) => !activeBands[currentChannel].has(b));
    if (nextBand === undefined) {
      setMessage("Maximum number of bands reached", true);
      return;
    }

    const packet = defaultPacket(currentChannel, nextBand);
    if (!allPackets[currentChannel]) {
      allPackets[currentChannel] = EQ_BANDS.map((_, i) => defaultPacket(currentChannel, i));
    }
    allPackets[currentChannel][nextBand] = packet;
    activeBands[currentChannel].add(nextBand);

    renderRows();
    void renderChart();
  });

  globalThis.addEventListener("themechange", () => {
    void renderChart();
  });

  renderRows();
  void renderChart();

  return {
    setSampleRate(nextSampleRate: number) {
      if (Number.isFinite(nextSampleRate) && nextSampleRate > 1000) {
        sampleRate = nextSampleRate;
        void renderChart();
      }
    },
    setGlobalPreamp(gainDb: number) {
      if (Number.isFinite(gainDb)) {
        globalPreamp = gainDb;
        void renderChart();
      }
    },
    setChannelPreamp(gainDb: number) {
      if (Number.isFinite(gainDb)) {
        channelPreamp = gainDb;
        void renderChart();
      }
    },
    async refresh() {
      await loadAllChannels();
    },
  };
}

export type EqSettings = {
  global_preamp: number;
  channels: {
    id: number;
    preamp: number;
    bands: Record<number, {
      type: FilterType;
      freq: number;
      gain: number;
      q: number;
    }>;
  }[];
};

export async function exportCurrentSettings(): Promise<EqSettings> {
  const global = await getPreamp();

  const channels: EqSettings["channels"] = await Promise.all(
    EQ_CHANNEL_IDS.map(async (id) => {
      const preamp = await getChannelPreamp(id);
      const bands: EqSettings["channels"][0]["bands"] = {};
      await Promise.all(
        EQ_BANDS.map(async (band) => {
          const packet = await getEqBand(id, band);
          bands[band] = {
            type: packet.filter_type,
            freq: packet.freq,
            gain: packet.gain_db,
            q: packet.q,
          };
        }),
      );
      return { id, preamp: preamp.value, bands };
    }),
  );

  return { global_preamp: global.value, channels };
}

export async function importSettings(settings: EqSettings): Promise<void> {
  await setPreamp(settings.global_preamp);

  await Promise.all(
    settings.channels.map(async (ch) => {
      await setChannelPreamp(ch.id, ch.preamp);
      await Promise.all(
        Object.entries(ch.bands).map(async ([bandIndex, b]) => {
          await setEqBand({
            channel: ch.id,
            band: Number(bandIndex),
            filter_type: b.type,
            reserved: 0,
            freq: b.freq,
            q: b.q,
            gain_db: b.gain,
          });
        }),
      );
    }),
  );
}

export function serializeSettings(settings: EqSettings): string {
  return stringify(settings);
}

export function deserializeSettings(tomlString: string): EqSettings {
  return parse(tomlString) as EqSettings;
}
