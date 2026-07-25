/// <reference lib="dom" />

import {
  enterBootloader,
  getChannelPreamp,
  getMasterVolume,
  getPreamp,
  getStatus,
  setMasterVolume,
  setPreamp,
  getPresets,
  loadPreset,
  savePreset,
  setPresetName,
} from "./api.ts";
import {
  deserializeSettings,
  exportCurrentSettings,
  importSettings,
  mountEqEditor,
  serializeSettings,
} from "./eq.ts";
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

const statusOutput = document.querySelector("#status-output") as HTMLPreElement;
const sampleRateEl = document.querySelector("#sample-rate") as HTMLElement;
const temperatureEl = document.querySelector("#temperature") as HTMLElement;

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

const masterRange = document.querySelector(
  "#master-volume-range",
) as HTMLInputElement;
const masterNumber = document.querySelector(
  "#master-volume-number",
) as HTMLInputElement;
const masterLabel = document.querySelector(
  "#master-volume-label",
) as HTMLElement;
const masterMessage = document.querySelector(
  "#master-volume-message",
) as HTMLElement;
const saveMasterBtn = document.querySelector(
  "#save-master-volume",
) as HTMLButtonElement;

const chartEl = document.querySelector("#gain-chart") as HTMLElement;

const bootloaderBtn = document.querySelector(
  "#enter-bootloader-btn",
) as HTMLButtonElement;

const presetSelect = document.querySelector("#preset-select") as HTMLSelectElement;
const presetAddBtn = document.querySelector("#preset-add-btn") as HTMLButtonElement;
const bootloaderMessage = document.querySelector(
  "#bootloader-message",
) as HTMLElement;

let currentSampleRate = 48000;
const eqUi = mountEqEditor((channel, value) => {
  if (channel >= 0 && channel < channelValues.length) {
    channelValues[channel] = value;
    void updateChart();
  }
});

let currentGlobalPreamp = 0;
const CHANNEL_IDS = [0, 1];
const channelValues = new Array<number>(CHANNEL_IDS.length).fill(0);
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
  globalThis.dispatchEvent(new Event("themechange"));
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
  void updateChart();
}

function setGlobalMessage(text: string, isError = false) {
  globalMessage.textContent = text;
  globalMessage.style.color = isError ? "var(--danger)" : "var(--text-muted)";
}

function setMasterVolumeUi(value: number) {
  masterRange.value = String(value);
  masterNumber.value = String(value);
  masterLabel.textContent = `${value.toFixed(1)} dB`;
}

function setMasterMessage(text: string, isError = false) {
  masterMessage.textContent = text;
  masterMessage.style.color = isError ? "var(--danger)" : "var(--text-muted)";
}

function setBootloaderMessage(text: string, isError = false) {
  bootloaderMessage.textContent = text;
  bootloaderMessage.style.color = isError
    ? "var(--danger)"
    : "var(--text-muted)";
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

function syncMasterFromRange() {
  setMasterVolumeUi(Number(masterRange.value));
}

function syncMasterFromNumber() {
  const value = Number(masterNumber.value);
  if (!Number.isNaN(value)) setMasterVolumeUi(value);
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

// null = unknown (e.g. server unreachable)
let deviceConnected: boolean | null = null;

async function loadStatus(): Promise<boolean> {
  const status = await getStatus();
  const connected = status.connected !== false;
  deviceConnected = connected;

  if (statusOutput) {
    statusOutput.textContent = JSON.stringify(status, null, 2);
  }

  if (!connected) {
    setConnectionState("Device disconnected", "danger");
    sampleRateEl.textContent = "—";
    temperatureEl.textContent = "—";
    return false;
  }

  setConnectionState("Connected", "success");

  currentSampleRate = getSampleRateNumber(status);
  eqUi.setSampleRate(currentSampleRate);

  sampleRateEl.textContent = currentSampleRate >= 1000
    ? `${
      (currentSampleRate / 1000).toFixed(currentSampleRate % 1000 === 0 ? 0 : 1)
    } kHz`
    : `${currentSampleRate} Hz`;

  temperatureEl.textContent = getTemperature(status);
  return true;
}

async function updatePresetList() {
  try {
    const presets = await getPresets();
    presetSelect.innerHTML = '<option value="-1">-- Select Preset --</option>';
    
    presets.forEach(p => {
      const opt = document.createElement("option");
      opt.value = String(p.slot);
      opt.textContent = `${p.slot}: ${p.name}`;
      if (p.active) opt.selected = true;
      presetSelect.appendChild(opt);
    });
  } catch (err) {
    console.error("Failed to load presets", err);
  }
}

async function handlePresetLoad() {
  const slot = parseInt(presetSelect.value);
  if (slot === -1) return;

  try {
    await loadPreset(slot);
    await refreshAll();
    await updatePresetList();
  } catch (err) {
    alert(`Failed to load preset: ${err instanceof Error ? err.message : String(err)}`);
  }
}

async function handlePresetSave() {
  const slot = parseInt(presetSelect.value);
  if (slot === -1) {
    alert("Please select a preset slot first");
    return;
  }

  const name = prompt("Enter preset name:");
  if (name === null) return;
  if (name === "") {
    alert("Name cannot be empty");
    return;
  }

  try {
    await setPresetName(slot, name);
    await savePreset(slot);
    await updatePresetList();
    alert("Preset saved successfully!");
  } catch (err) {
    alert(`Failed to save preset: ${err instanceof Error ? err.message : String(err)}`);
  }
}

async function loadGlobalPreamp() {
  const res = await getPreamp();
  setGlobalUi(res.value);
}

async function loadMasterVolume() {
  const res = await getMasterVolume();
  setMasterVolumeUi(res.value);
}

async function loadChannelPreamps() {
  const results = await Promise.all(
    CHANNELS.map((ch) => getChannelPreamp(ch.id)),
  );

  results.forEach((res, index) => {
    channelValues[index] = res.value;
  });

  eqUi.setChannelPreamp(results[0]?.value ?? 0);
}

async function refreshAll() {
  setConnectionState("Refreshing…");
  setGlobalMessage("Loading…");

  try {
    const connected = await loadStatus();
    if (!connected) {
      setGlobalMessage(
        "Device disconnected — waiting for it to be plugged back in.",
        true,
      );
      await updateChart();
      return;
    }

    await loadMasterVolume();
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

    try {
      await updateChart();
    } catch {
      // Plotly may be unavailable; leave the chart empty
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

saveMasterBtn.addEventListener("click", async () => {
  try {
    const value = Number(masterNumber.value);
    await setMasterVolume(value);
    setMasterVolumeUi(value);
    setConnectionState("Connected", "success");
    setMasterMessage(`Saved master volume: ${value.toFixed(1)} dB`);
  } catch (err) {
    const text = err instanceof Error ? err.message : String(err);
    setConnectionState("Request failed", "danger");
    setMasterMessage(`Save failed: ${text}`, true);
  }
});

bootloaderBtn.addEventListener("click", async () => {
  const confirmed = confirm(
    "Reboot the device into its UF2 bootloader?\n\n" +
      "It will disconnect and stop passing audio until new firmware is " +
      "flashed and it's rebooted normally.",
  );
  if (!confirmed) return;

  bootloaderBtn.disabled = true;
  setBootloaderMessage("Rebooting into bootloader…");

  try {
    await enterBootloader();
    setBootloaderMessage("Device is rebooting into the bootloader.");
    setConnectionState("Device disconnected", "danger");
  } catch (err) {
    const text = err instanceof Error ? err.message : String(err);
    setBootloaderMessage(`Failed to enter bootloader: ${text}`, true);
  } finally {
    bootloaderBtn.disabled = false;
  }
});

globalRange.addEventListener("input", syncGlobalFromRange);
globalNumber.addEventListener("input", syncGlobalFromNumber);
masterRange.addEventListener("input", syncMasterFromRange);
masterNumber.addEventListener("input", syncMasterFromNumber);
refreshBtn.addEventListener("click", refreshAll);
themeToggle.addEventListener("click", toggleTheme);

presetSelect.addEventListener("change", handlePresetLoad);
presetAddBtn.addEventListener("click", handlePresetSave);

const exportBtn = document.querySelector("#eq-export-btn") as HTMLButtonElement;
const importBtn = document.querySelector("#eq-import-btn") as HTMLButtonElement;
const importFile = document.querySelector(
  "#eq-import-file",
) as HTMLInputElement;

importBtn?.addEventListener("click", () => {
  importFile?.click();
});

exportBtn?.addEventListener("click", async () => {
  try {
    const settings = await exportCurrentSettings();
    const toml = serializeSettings(settings);
    const blob = new Blob([toml], { type: "text/toml" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `dspi-eq-preset-${
      new Date().toISOString().split("T")[0]
    }.toml`;
    a.click();
    URL.revokeObjectURL(url);
  } catch (err) {
    console.error("Export failed", err);
    alert("Failed to export settings");
  }
});

importFile?.addEventListener("change", async (e) => {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;

  try {
    const text = await file.text();
    const settings = deserializeSettings(text);
    await importSettings(settings);
    await refreshAll();
    alert("Preset imported successfully!");
  } catch (err) {
    console.error("Import failed", err);
    alert(
      "Failed to import settings: " +
        (err instanceof Error ? err.message : String(err)),
    );
  }
});

setTheme("dark");
refreshAll();
await updatePresetList();

// Auto-update status (temperature, connection state, etc.) every 5 seconds
setInterval(async () => {
  const wasConnected = deviceConnected;
  try {
    const connected = await loadStatus();
    if (connected && wasConnected === false) {
      // Device was just plugged back in — reload all values
      await refreshAll();
    }
  } catch (err) {
    deviceConnected = null;
    setConnectionState("Server unreachable", "danger");
    console.error("Background status update failed:", err);
  }
}, 5000);
