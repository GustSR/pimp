// Janela "Sobre e uso": lista os atalhos e o que cada um faz.
import { useEffect } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { USAGE_ITEMS } from '../components/helpContent';
import '../components/SettingsPanel.css';

export function HelpWindow() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') getCurrentWindow().close().catch(() => undefined);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  return (
    <div className="sp-overlay surface">
      <div className="sp-card">
        <h2 className="sp-title">Sobre e uso</h2>
        <p className="sp-status">Atalhos e comandos do LetrasPIP</p>
        <div className="help-list">
          {USAGE_ITEMS.map((row) => (
            <div key={row.key} className="cm-info">
              <kbd>{row.key}</kbd>
              <span>{row.text}</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
