// Presets de tamanho da janela e da letra. Escolhidos no painel de configurações e salvos no config.json.
import { invoke } from '@tauri-apps/api/core';
import { emit, listen } from '@tauri-apps/api/event';
import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';

export type PresetKey = 'minimo' | 'pequeno' | 'medio' | 'grande';

export const PRESETS: Record<PresetKey, { label: string; width: number; height: number; scale: number }> = {
  minimo: { label: 'Mínimo', width: 420, height: 130, scale: 0.6 },
  pequeno: { label: 'Pequeno', width: 600, height: 180, scale: 0.8 },
  medio: { label: 'Médio', width: 750, height: 220, scale: 1 },
  grande: { label: 'Grande', width: 960, height: 280, scale: 1.3 },
};

const PRESET_EVENT = 'preset-changed';

function isPreset(v: unknown): v is PresetKey {
  return typeof v === 'string' && v in PRESETS;
}

function applyScale(key: PresetKey) {
  document.documentElement.style.setProperty('--lyrics-scale', String(PRESETS[key].scale));
}

async function setWindowSize(width: number, height: number) {
  try {
    await getCurrentWindow().setSize(new LogicalSize(width, height));
  } catch {
    // Fora do Tauri (testes no navegador): nada a fazer
  }
}

/** Janela principal: lê o preset salvo e aplica tamanho e escala. Chamado ao abrir o app. */
export async function restorePreset(): Promise<PresetKey> {
  let key: PresetKey = 'medio';
  try {
    const value = await invoke<string>('get_ui_preset');
    if (isPreset(value)) key = value;
  } catch {
    // Sem backend: usa o padrão
  }
  applyScale(key);
  await setWindowSize(PRESETS[key].width, PRESETS[key].height);
  return key;
}

/** Janela principal: reage quando o preset muda (pela cascata do botão direito). */
export function listenPresetChanges(onChange?: (key: PresetKey) => void): Promise<() => void> {
  return listen<PresetKey>(PRESET_EVENT, (event) => {
    if (!isPreset(event.payload)) return;
    applyScale(event.payload);
    setWindowSize(PRESETS[event.payload].width, PRESETS[event.payload].height);
    onChange?.(event.payload);
  });
}

/** Salva o preset no config.json e avisa as janelas abertas. */
export async function choosePreset(key: PresetKey) {
  await invoke('set_ui_preset', { preset: key });
  try {
    await emit(PRESET_EVENT, key);
  } catch {
    // Fora do Tauri: nada a avisar
  }
}
