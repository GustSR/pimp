// Janelas secundárias: configurações e ajuda. Ficam fora da janela principal, para não serem cortadas.
import { WebviewWindow } from '@tauri-apps/api/webviewWindow';

interface SubWindowSpec {
  label: 'settings' | 'help';
  title: string;
  width: number;
  height: number;
}

const SETTINGS: SubWindowSpec = { label: 'settings', title: 'LetrasPIP · Configurações', width: 560, height: 380 };
const HELP: SubWindowSpec = { label: 'help', title: 'LetrasPIP · Sobre e uso', width: 380, height: 430 };

/** Abre a janela; se já estiver aberta, só traz para frente. */
async function openSubWindow(spec: SubWindowSpec) {
  try {
    const existing = await WebviewWindow.getByLabel(spec.label);
    if (existing) {
      await existing.show();
      await existing.setFocus();
      return;
    }
    new WebviewWindow(spec.label, {
      url: `index.html?view=${spec.label}`,
      title: spec.title,
      width: spec.width,
      height: spec.height,
      center: true,
      resizable: true,
      alwaysOnTop: true,
      transparent: false,
      decorations: true,
    });
  } catch {
    // Fora do Tauri (testes no navegador): nada a fazer
  }
}

export const openSettingsWindow = () => openSubWindow(SETTINGS);
export const openHelpWindow = () => openSubWindow(HELP);
