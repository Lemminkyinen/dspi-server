/// <reference lib="dom" />

import {
  getChannelPreamp,
  getPreamp,
  getStatus,
  setChannelPreamp,
  setPreamp,
} from "./api.ts";
import { mountEqEditor } from "./eq.ts";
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

const CHANNEL_COUNT = 2;
const CHANNELS = [
  { id: 0, label: "Left" },
  { id: 1, label: "Right" },
];

const channelCards = Array.from(
  document.querySelectorAll<HTMLElement>("[data-channel-card]"),
);
const statusOutput = document.querySelector("#status-output") as HTMLPreElement;
const sampleRateEl = document.querySelector("#sample-rate") as HTMLElement;
const temperatureEl = document.querySelector("#temperature") as HTMLElement;
const deviceStateEl = document.querySelector("#device-state") as HTMLElement;
const connectionPill = document.querySelector(
  "#connection-pill",
) as HTMLElement;

const themeToggle = document.querySelector(
  "#theme-toggle",
) as HTMLButtonElement;
const refreshBtn = document.querySelector("#refresh-btn") as HTMLButtonElement;

const globalRange = document.querySelector(
  "#global-preamp-range",
) as HTMLInputElement;
const globalNumber = document.querySelector(
  "#global-preamp-number",
) as HTMLInputElement;
const globalLabel = document.querySelector(
  "#global-preamp-label",
) as HTMLElement;
const globalMessage = document.querySelector(
  "#global-preamp-message",
) as HTMLElement;
const saveGlobalBtn = document.querySelector(
  "#save-global-preamp",
) as HTMLButtonElement;

const channelGrid = document.querySelector("#channel-grid") as HTMLElement;
const chartEl = document.querySelector("#gain-chart") as HTMLElement;

let currentSampleRate = 48000;
const eqUi = mountEqEditor();

let currentGlobalPreamp = 0;
const CHANNEL_IDS = [0, 1];
let channelValues = new Array<number>(CHANNEL_IDS.length).fill(0);
let chartInitialized = false;

function setTheme(theme: "light" | "dark") {
  document.documentElement.setAttribute("data-theme", theme);
}

function toggleTheme() {
  const current =
    document.documentElement.getAttribute("data-theme") === "light"
      ? "light"
      : "dark";
  setTheme(current === "light" ? "dark" : "light");
  updateChart();
  window.dispatchEvent(new Event("themechange"));
}

function getSampleRateNumber(status: Record<string, unknown>): number {
  const raw = status["sample_rate"] ?? status["sampleRate"] ??
    status["rate_hz"];
  if (typeof raw === "number" && Number.isFinite(raw)) return raw;
  if (typeof raw === "string") {
    const parsed = Number(raw.replace(/[^\d.]/g, ""));
    if (Number.isFinite(parsed)) return parsed;
  }
  return 48000;
}

function setConnectionState(
  text: string,
  tone: "neutral" | "success" | "danger" = "neutral",
) {
  const pill = document.getElementById("connection-pill");
  if (!pill) return;

  const textEl = pill.querySelector<HTMLElement>(".status-text");
  if (textEl) textEl.textContent = text;

  pill.classList.remove("pill-neutral", "pill-success", "pill-danger");

  if (tone === "success") {
    pill.classList.add("pill-success");
  } else if (tone === "danger") {
    pill.classList.add("pill-danger");
  } else {
    pill.classList.add("pill-neutral");
  }
}

function setGlobalUi(value: number) {
  currentGlobalPreamp = value;
  globalRange.value = String(value);
  globalNumber.value = String(value);
  globalLabel.textContent = `${value.toFixed(1)} dB`;
  eqUi.setGlobalPreamp(value);
}

function setGlobalMessage(text: string, isError = false) {
  globalMessage.textContent = text;
  globalMessage.style.color = isError ? "var(--danger)" : "var(--text-muted)";
}

function getStatusField(
  status: Record<string, unknown>,
  keys: string[],
  fallback = "—",
): string {
  for (const key of keys) {
    const value = status[key];
    if (value !== undefined && value !== null) return String(value);
  }
  return fallback;
}

function getTemperature(status: Record<string, unknown>): string {
  const raw = status["temperature_c"] ?? status["temperature"] ??
    status["temp_c"] ?? status["temp"];
  if (typeof raw === "number") return `${raw.toFixed(1)} °C`;
  if (typeof raw === "string") return raw;
  return "—";
}

function syncGlobalFromRange() {
  const value = Number(globalRange.value);
  setGlobalUi(value);
}

function syncGlobalFromNumber() {
  const value = Number(globalNumber.value);
  if (!Number.isNaN(value)) setGlobalUi(value);
}
function createChannelCard(channel: number): HTMLElement {
  const card = document.createElement("article");
  card.className = "channel-card";
  card.dataset.channel = String(channel);

  card.innerHTML = `
    <div class="channel-card-head">
      <div>
        <div class="channel-index">Channel ${channel}</div>
      </div>
      <div class="channel-value" data-role="value">0.0 dB</div>
    </div>

    <input
      data-role="range"
      type="range"
      min="-24"
      max="12"
      step="0.5"
      value="0"
      aria-label="Channel ${channel} preamp"
    />

    <div class="channel-actions">
      <label class="field">
        <span>Value</span>
        <input
          data-role="number"
          type="number"
          min="-24"
          max="12"
          step="0.5"
          value="0"
        />
      </label>

      <button data-role="save" class="btn btn-secondary" type="button">
        Save channel
      </button>
    </div>

    <p data-role="message" class="channel-message"></p>
  `;

  const range = card.querySelector('[data-role="range"]') as HTMLInputElement;
  const number = card.querySelector('[data-role="number"]') as HTMLInputElement;
  const valueEl = card.querySelector('[data-role="value"]') as HTMLElement;
  const message = card.querySelector('[data-role="message"]') as HTMLElement;
  const save = card.querySelector('[data-role="save"]') as HTMLButtonElement;

  function setValue(v: number) {
    channelValues[channel - 1] = v;
    range.value = String(v);
    number.value = String(v);
    valueEl.textContent = `${v.toFixed(1)} dB`;

    if (channel === 1) {
      eqUi.setChannelPreamp(v);
    }

    void updateChart();
  }

  range.addEventListener("input", () => {
    setValue(Number(range.value));
  });

  number.addEventListener("input", () => {
    const v = Number(number.value);
    if (!Number.isNaN(v)) setValue(v);
  });

  save.addEventListener("click", async () => {
    try {
      const v = Number(number.value);
      await setChannelPreamp(channel, v);
      setValue(v);
      message.textContent = `Saved ${v.toFixed(1)} dB`;
      message.style.color = "var(--text-muted)";
      setConnectionState("Connected", "success");
    } catch (err) {
      const text = err instanceof Error ? err.message : String(err);
      message.textContent = `Save failed: ${text}`;
      message.style.color = "var(--danger)";
      setConnectionState("Request failed", "danger");
    }
  });

  return card;
}
function mountChannelCards() {
  channelGrid.innerHTML = "";
  for (const channel of CHANNEL_IDS) {
    channelGrid.appendChild(createChannelCard(channel));
  }
}
function updateChannelCard(index: number, value: number) {
  const card = channelCards[index];
  if (!card) return;

  const ch = CHANNELS[index];
  const labelEl = card.querySelector<HTMLElement>(".channel-label");
  const valueEl = card.querySelector<HTMLElement>(".channel-value");
  const sliderEl = card.querySelector<HTMLInputElement>("input[type='range']");

  if (labelEl) labelEl.textContent = ch.label;
  if (valueEl) valueEl.textContent = `${value} dB`;
  if (sliderEl) sliderEl.value = String(value);

  channelValues[index] = value;
}
function chartTheme() {
  const dark = document.documentElement.getAttribute("data-theme") !== "light";
  return {
    paper: dark ? "#181b18" : "#fcfbf8",
    plot: dark ? "#202421" : "#f0ece4",
    grid: dark ? "#333833" : "#d7d1c6",
    text: dark ? "#e9e6df" : "#1f1c16",
    accent: dark ? "#6bb5b7" : "#0f6c70",
    bar: dark ? "#8dd3d4" : "#3a8d90",
    bar2: dark ? "#5d8f90" : "#98bdbc",
  };
}

async function updateChart() {
  const t = chartTheme();
  const labels = [
    "Global",
    ...Array.from({ length: CHANNEL_COUNT }, (_, i) => `Ch ${i + 1}`),
  ];
  const values = [currentGlobalPreamp, ...channelValues];

  const data = [
    {
      type: "bar",
      x: labels,
      y: values,
      marker: {
        color: values.map((_, i) => (i === 0 ? t.accent : t.bar2)),
        line: { color: t.bar, width: 1.2 },
      },
      hovertemplate: "%{x}: %{y:.1f} dB<extra></extra>",
      borderRadius: 10,
    },
  ];

  const layout = {
    margin: { l: 42, r: 12, t: 12, b: 42 },
    paper_bgcolor: t.paper,
    plot_bgcolor: t.plot,
    font: { color: t.text, family: "Inter, sans-serif" },
    xaxis: {
      tickfont: { size: 12 },
    },
    yaxis: {
      title: "dB",
      gridcolor: t.grid,
      zerolinecolor: t.grid,
      range: [-24, 12],
    },
  };

  const config = {
    responsive: true,
    displayModeBar: false,
  };

  if (!chartInitialized) {
    await Plotly.newPlot(chartEl, data, layout, config);
    chartInitialized = true;
  } else {
    await Plotly.react(chartEl, data, layout, config);
  }
}

async function loadStatus() {
  const status = await getStatus();

  if (statusOutput) {
    statusOutput.textContent = JSON.stringify(status, null, 2);
  }

  currentSampleRate = getSampleRateNumber(status);
  eqUi.setSampleRate(currentSampleRate);

  sampleRateEl.textContent = currentSampleRate >= 1000
    ? `${
      (currentSampleRate / 1000).toFixed(currentSampleRate % 1000 === 0 ? 0 : 1)
    } kHz`
    : `${currentSampleRate} Hz`;

  temperatureEl.textContent = getTemperature(status);
}

async function loadGlobalPreamp() {
  const res = await getPreamp();
  setGlobalUi(res.value);
}

async function loadChannelPreamps() {
  const results = await Promise.all(
    CHANNELS.map((ch) => getChannelPreamp(ch.id)),
  );

  results.forEach((res, index) => {
    updateChannelCard(index, res.value);
  });

  eqUi.setChannelPreamp(results[0]?.value ?? 0);
}

async function refreshAll() {
  setConnectionState("Refreshing…");
  setGlobalMessage("Loading…");

  try {
    await loadStatus();
    await loadGlobalPreamp();
    await loadChannelPreamps();
    await eqUi.refresh();
    await updateChart();

    setConnectionState("Connected", "success");
    setGlobalMessage("Values updated.");
  } catch (err) {
    const text = err instanceof Error ? err.message : String(err);
    setConnectionState("Connection error", "danger");
    setGlobalMessage(`Load failed: ${text}`, true);

    if (statusOutput) {
      statusOutput.textContent = `Load failed: ${text}`;
    }
  }
}

saveGlobalBtn.addEventListener("click", async () => {
  try {
    const value = Number(globalNumber.value);
    await setPreamp(value);
    setGlobalUi(value);
    await updateChart();
    setConnectionState("Connected", "success");
    setGlobalMessage(`Saved global preamp: ${value.toFixed(1)} dB`);
  } catch (err) {
    const text = err instanceof Error ? err.message : String(err);
    setConnectionState("Request failed", "danger");
    setGlobalMessage(`Save failed: ${text}`, true);
  }
});

globalRange.addEventListener("input", syncGlobalFromRange);
globalNumber.addEventListener("input", syncGlobalFromNumber);
refreshBtn.addEventListener("click", refreshAll);
themeToggle.addEventListener("click", toggleTheme);

mountChannelCards();
setTheme("dark");
refreshAll();
