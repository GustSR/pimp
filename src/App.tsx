// Janela principal: letra flutuante. Configurações e ajuda abrem em janelas próprias.

import { useCallback, useEffect, useState } from 'react';
import { LyricsDisplay } from './components/LyricsDisplay';
import { ContextMenu } from './components/ContextMenu';
import { useTauriEvents, useKeyboardShortcuts } from './hooks/useTauri';
import { useAppStore, selectError } from './store';
import {
  PRESETS,
  type PresetKey,
  restorePreset,
  listenPresetChanges,
  choosePreset,
} from './services/windowPreset';
import { openSettingsWindow, openHelpWindow } from './services/subWindows';
import './App.css';

function App() {
  const error = useAppStore(selectError);
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null);
  const [preset, setPreset] = useState<PresetKey>('medio');

  // Set up event listeners and keyboard shortcuts
  useTauriEvents();
  useKeyboardShortcuts();

  // Aplica o preset salvo e acompanha mudanças feitas na janela de configurações
  useEffect(() => {
    restorePreset().then(setPreset);
    let unlisten: (() => void) | undefined;
    listenPresetChanges(setPreset).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  }, []);

  const closeMenu = useCallback(() => setMenu(null), []);

  // Ctrl+, (ou Cmd+,) abre as configurações
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === ',') {
        e.preventDefault();
        openSettingsWindow();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  // Clear error after 3 seconds
  useEffect(() => {
    if (error) {
      const timer = setTimeout(() => {
        useAppStore.getState().setError(null);
      }, 3000);
      return () => clearTimeout(timer);
    }
  }, [error]);

  // Arrastar a janela: data-tauri-drag-region no container.
  // Botão direito mostra a cascatinha com as opções.
  return (
    <div
      className="app-container"
      data-tauri-drag-region
      onContextMenu={(e) => {
        e.preventDefault();
        setMenu({ x: e.clientX, y: e.clientY });
      }}
    >
      <LyricsDisplay />

      <button
        className="sp-gear"
        onClick={() => openSettingsWindow()}
        aria-label="Configurações"
        title="Configurações (Ctrl+,)"
      >
        ⚙
      </button>

      {menu && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          onClose={closeMenu}
          items={[
            {
              label: 'Tamanho',
              submenu: (Object.keys(PRESETS) as PresetKey[]).map((key) => ({
                label: PRESETS[key].label,
                checked: preset === key,
                onSelect: () => choosePreset(key),
              })),
            },
            { label: 'Configurações', onSelect: () => openSettingsWindow() },
            { label: 'Sobre e uso', onSelect: () => openHelpWindow() },
          ]}
        />
      )}
    </div>
  );
}

export default App;
