export type FloatResponse = {
  value: number;
};

export type DeviceStatus = {
  connected?: boolean;
  [key: string]: unknown;
};

async function expectOk(res: Response): Promise<Response> {
  if (!res.ok) {
    const text = await res.text();
    throw new Error(
      `${res.status} ${res.statusText}${text ? `: ${text}` : ""}`,
    );
  }
  return res;
}

export async function getStatus(): Promise<DeviceStatus> {
  const res = await expectOk(await fetch("/system/status"));
  return (await res.json()) as DeviceStatus;
}

export async function enterBootloader(): Promise<void> {
  await expectOk(
    await fetch("/system/bootloader", {
      method: "POST",
    }),
  );
}

export async function getMasterVolume(): Promise<FloatResponse> {
  const res = await expectOk(await fetch("/volume/master"));
  return (await res.json()) as FloatResponse;
}

export async function setMasterVolume(value: number): Promise<void> {
  await expectOk(
    await fetch("/volume/master", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ value }),
    }),
  );
}

export async function getPreamp(): Promise<FloatResponse> {
  const res = await expectOk(await fetch("/preamp"));
  return (await res.json()) as FloatResponse;
}

export async function setPreamp(value: number): Promise<void> {
  await expectOk(
    await fetch("/preamp", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ value }),
    }),
  );
}

export async function getChannelPreamp(
  channel: number,
): Promise<FloatResponse> {
  const res = await expectOk(await fetch(`/preamp/${channel}`));
  return (await res.json()) as FloatResponse;
}

export async function setChannelPreamp(
  channel: number,
  value: number,
): Promise<void> {
  await expectOk(
    await fetch(`/preamp/${channel}`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ value }),
    }),
  );
}

export type FilterType =
  | "Peak"
  | "LowShelf"
  | "HighShelf"
  | "LowPass"
  | "HighPass"
  | "Flat";

export type FilterPacket = {
  channel: number;
  band: number;
  filter_type: FilterType;
  reserved: number;
  freq: number;
  q: number;
  gain_db: number;
};

export async function getEqBand(
  channel: number,
  band: number,
  bypassCache: boolean = false,
): Promise<FilterPacket> {
  const url = new URL(`/eq/${channel}/${band}`, window.location.origin);
  if (bypassCache) {
    url.searchParams.append("bypass", "true");
  }
  const res = await expectOk(await fetch(url.toString()));
  return (await res.json()) as FilterPacket;
}

export async function setEqBand(packet: FilterPacket): Promise<void> {
  await expectOk(
    await fetch("/eq", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify(packet),
    }),
  );
}

export async function getAllEq(
  bypassCache: boolean = false,
): Promise<FilterPacket[]> {
  const url = new URL(`/eq/all`, window.location.origin);
  if (bypassCache) {
    url.searchParams.append("bypass", "true");
  }
  const res = await expectOk(await fetch(url.toString()));
  return (await res.json()) as FilterPacket[];
}

export type PresetInfo = {
  slot: number;
  name: string;
  active: boolean;
};

export async function getPresets(): Promise<PresetInfo[]> {
  const res = await expectOk(await fetch("/presets"));
  const data = (await res.json()) as { presets: PresetInfo[] };
  return data.presets;
}

export async function loadPreset(slot: number): Promise<void> {
  await expectOk(
    await fetch(`/presets/load/${slot}`, {
      method: "POST",
    }),
  );
}

export async function savePreset(slot: number): Promise<void> {
  await expectOk(
    await fetch(`/presets/save/${slot}`, {
      method: "POST",
    }),
  );
}

export async function setPresetName(slot: number, name: string): Promise<void> {
  await expectOk(
    await fetch(`/presets/name/${slot}`, {
      method: "PATCH",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ name }),
    }),
  );
}

export async function setAllEq(
  params: FilterPacket[],
  preamps: Record<number, number>,
): Promise<FilterPacket[]> {
  const res = await expectOk(
    await fetch("/eq/all", {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ params, preamps }),
    }),
  );
  return (await res.json()) as FilterPacket[];
}
