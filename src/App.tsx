// Janela principal: letra flutuante. Configurações e ajuda abrem em janelas próprias.

import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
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
  const [translation, setTranslation] = useState({ enabled: false, configured: false });
  const setShowTranslation = useAppStore((s) => s.setShowTranslation);

  // Estado da tradução: liga/desliga e se a IA está configurada
  const refreshTranslation = useCallback(() => {
    Promise.resolve()
      .then(() => invoke<{ enabled: boolean; configured: boolean }>('get_translation_config'))
      .then((cfg) => {
        if (!cfg) return;
        setTranslation({ enabled: cfg.enabled, configured: cfg.configured });
        setShowTranslation(cfg.enabled && cfg.configured);
      })
      .catch(() => undefined);
  }, [setShowTranslation]);

  useEffect(() => {
    refreshTranslation();
  }, [refreshTranslation]);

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

  // Status da tradução vindo do back (traduzindo, falhou com motivo, pronto)
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    Promise.resolve()
      .then(() =>
        listen<{ track_id: string; status: 'translating' | 'failed' | 'done'; message: string | null }>(
          'translation_status',
          (event) => {
            const { status, message } = event.payload;
            useAppStore.getState().setTranslationStatus(
              status === 'done' ? null : { status, message },
            );
          },
        ),
      )
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => undefined);
    return () => unlisten?.();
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
        refreshTranslation();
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
            {
              label: 'Mostrar tradução',
              checked: translation.enabled,
              // Sem IA configurada, a opção não pode ser usada
              disabled: !translation.configured,
              onSelect: () => {
                const next = !translation.enabled;
                invoke('set_translation_enabled', { enabled: next })
                  .then(() => refreshTranslation())
                  .catch(() => refreshTranslation());
              },
            },
            { label: 'Configurações', divider: true, onSelect: () => openSettingsWindow() },
            { label: 'Sobre e uso', onSelect: () => openHelpWindow() },
          ]}
        />
      )}
    </div>
  );
}

export default App;
